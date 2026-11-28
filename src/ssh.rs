use crate::{model::*, store};
use anyhow::{Context, Result, bail};
use russh::{
    ChannelMsg, Disconnect, client,
    keys::{PrivateKeyWithHashAlg, decode_secret_key},
};
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::{
    sync::mpsc,
    sync::watch,
    task::JoinSet,
    time::{interval, sleep, timeout},
};

pub enum Command {
    Open {
        id: u64,
        container: Option<String>,
        cols: u16,
        rows: u16,
    },
    Input(u64, Vec<u8>),
    Resize(u64, u16, u16),
    Close(u64),
    Docker,
    /// Whether the Docker view is showing; hidden views skip `docker stats`.
    DockerVisible(bool),
    Inspect(String),
    Action(String, String),
    Logs {
        request: u64,
        container: String,
        options: LogsOptions,
    },
    Disconnect,
}
pub enum Event {
    Connected,
    HostDetails(Result<Box<HostDetails>, String>),
    SshDetails(SshDetails),
    Error(String),
    Disconnected(String),
    Data(u64, Vec<u8>),
    ShellClosed(u64, String),
    Metrics(Result<Metrics, String>),
    Docker(Result<Vec<Container>, String>),
    Inspect(String, Result<serde_json::Value, String>),
    Action(String, Result<String, String>),
    Logs(u64, Result<String, String>),
}
#[derive(Clone)]
struct Events {
    tx: mpsc::Sender<Event>,
    context: eframe::egui::Context,
}
impl Events {
    async fn send(&self, event: Event) {
        if self.tx.send(event).await.is_ok() {
            self.context.request_repaint();
        }
    }
}
pub struct Backend {
    pub tx: mpsc::UnboundedSender<Command>,
    pub rx: mpsc::Receiver<Event>,
    task: tokio::task::JoinHandle<()>,
}
impl Backend {
    pub fn connect(
        runtime: &tokio::runtime::Runtime,
        connect: Connect,
        context: eframe::egui::Context,
    ) -> Self {
        let (tx, commands) = mpsc::unbounded_channel();
        let (event_tx, rx) = mpsc::channel(1024);
        let events = Events {
            tx: event_tx,
            context,
        };
        let task = runtime.spawn(async move {
            match timeout(
                Duration::from_secs(15),
                authenticate(connect, Some(events.clone())),
            )
            .await
            {
                Ok(Ok(session)) => run(session, commands, events).await,
                Ok(Err(err)) => events.send(Event::Error(format!("{err:#}"))).await,
                Err(_) => {
                    events
                        .send(Event::Error("Connection timed out after 15 seconds".into()))
                        .await
                }
            }
        });
        Self { tx, rx, task }
    }
    #[cfg(test)]
    pub(crate) fn fixture(
        runtime: &tokio::runtime::Runtime,
    ) -> (Self, mpsc::UnboundedReceiver<Command>, mpsc::Sender<Event>) {
        let (tx, commands) = mpsc::unbounded_channel();
        let (events, rx) = mpsc::channel(32);
        let task = runtime.spawn(std::future::pending());
        (Self { tx, rx, task }, commands, events)
    }
    pub fn send(&self, command: Command) {
        let _ = self.tx.send(command);
    }
}
impl Drop for Backend {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Disconnect);
        // Abort pending authentication immediately. Dropping the supervisor also
        // drops its JoinSet, which aborts every shell/poll task and releases SSH handles.
        self.task.abort();
    }
}

struct HostVerifier {
    host: String,
    path: std::path::PathBuf,
    events: Option<Events>,
    details: SshDetails,
}
impl client::Handler for HostVerifier {
    type Error = anyhow::Error;
    async fn check_server_key(
        &mut self,
        key: &russh::keys::PublicKeyOrCertificate,
    ) -> Result<bool> {
        let fingerprint = key
            .public_key()
            .fingerprint(russh::keys::HashAlg::Sha256)
            .to_string();
        store::verify_host(&self.path, &self.host, &fingerprint)?;
        self.details.fingerprint = fingerprint;
        self.publish_details();
        Ok(true)
    }
    async fn kex_done(
        &mut self,
        _: Option<&[u8]>,
        names: &russh::Names,
        _: &mut client::Session,
    ) -> Result<()> {
        self.details.cipher = names.cipher.as_ref().to_string();
        self.publish_details();
        Ok(())
    }
}
impl HostVerifier {
    fn publish_details(&self) {
        if let Some(events) = &self.events {
            let _ = events.tx.try_send(Event::SshDetails(self.details.clone()));
            events.context.request_repaint();
        }
    }
}
type Session = client::Handle<HostVerifier>;

async fn authenticate(connect: Connect, events: Option<Events>) -> Result<Session> {
    authenticate_inner(connect, store::data_dir().join("known_hosts.json"), events).await
}

#[cfg(test)]
async fn authenticate_with_store(connect: Connect, path: std::path::PathBuf) -> Result<Session> {
    authenticate_inner(connect, path, None).await
}
async fn authenticate_inner(
    connect: Connect,
    path: std::path::PathBuf,
    events: Option<Events>,
) -> Result<Session> {
    let config = Arc::new(client::Config {
        keepalive_interval: Some(Duration::from_secs(10)),
        keepalive_max: 3,
        ..Default::default()
    });
    let verifier = HostVerifier {
        host: format!("[{}]:{}", connect.host, connect.port),
        path,
        events,
        details: SshDetails::default(),
    };
    let mut session = client::connect(config, (connect.host.as_str(), connect.port), verifier)
        .await
        .context("SSH connection failed")?;
    let credentials = &connect.credentials;
    let auth = if !credentials.private_key.is_empty() {
        let key = decode_secret_key(
            &credentials.private_key,
            (!credentials.passphrase.is_empty()).then_some(credentials.passphrase.as_str()),
        )
        .context("Invalid private key or passphrase")?;
        let hash = session.best_supported_rsa_hash().await?.flatten();
        session
            .authenticate_publickey(
                connect.username,
                PrivateKeyWithHashAlg::new(Arc::new(key), hash),
            )
            .await?
    } else {
        session
            .authenticate_password(connect.username, credentials.password.clone())
            .await?
    };
    if !auth.success() {
        bail!("Authentication failed. Check the username and credentials.");
    }
    Ok(session)
}

#[derive(Debug)]
struct ExecResult {
    out: String,
    stderr: String,
    code: u32,
}
async fn exec(session: &Session, command: &str, seconds: u64) -> Result<ExecResult> {
    exec_limited(session, command, seconds, 32 * 1024 * 1024).await
}
async fn exec_limited(
    session: &Session,
    command: &str,
    seconds: u64,
    limit: usize,
) -> Result<ExecResult> {
    let mut channel = timeout(Duration::from_secs(8), session.channel_open_session())
        .await
        .context("SSH channel timed out")??;
    let result = timeout(Duration::from_secs(seconds), async {
        channel.exec(true, command).await?;
        channel.eof().await?;
        let (mut out, mut stderr) = (Vec::new(), Vec::new());
        let mut code = None;
        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { data } => out.extend_from_slice(&data),
                ChannelMsg::ExtendedData { data, .. } => stderr.extend_from_slice(&data),
                ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
                ChannelMsg::Failure => bail!("Server rejected command"),
                _ => {}
            }
            if out.len() + stderr.len() > limit {
                bail!("Command output exceeds {} KiB", limit / 1024);
            }
        }
        Ok(ExecResult {
            out: String::from_utf8_lossy(&out).into(),
            stderr: String::from_utf8_lossy(&stderr).into(),
            code: code.unwrap_or(255),
        })
    })
    .await;
    let _ = channel.close().await;
    result.context("Remote command timed out")?
}

async fn metrics(session: &Session) -> Result<Metrics> {
    parse_metrics_sample(&exec(session, &metrics_sample_command(), 8).await?.out)
}
/// Lists containers; `with_stats` adds the comparatively expensive `docker stats`.
async fn docker(session: &Session, with_stats: bool) -> Result<Vec<Container>> {
    let stats = async {
        if with_stats {
            Some(
                exec(
                    session,
                    "docker stats --no-stream --format '{{json .}}'",
                    12,
                )
                .await,
            )
        } else {
            None
        }
    };
    let (ps, stats) = tokio::join!(exec(session, "docker ps --format '{{json .}}'", 12), stats);
    let ps = ps?;
    if ps.code != 0 {
        let error = if !ps.stderr.trim().is_empty() {
            ps.stderr
        } else if !ps.out.trim().is_empty() {
            ps.out
        } else {
            format!("docker ps exited with status {}", ps.code)
        };
        if error.contains("not found") {
            bail!("Docker is not installed on this host.");
        }
        bail!("{}", error.chars().take(300).collect::<String>());
    }
    Ok(parse_containers(
        &ps.out,
        &stats
            .and_then(Result::ok)
            .map(|s| s.out)
            .unwrap_or_default(),
    ))
}
fn message<T>(r: Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("{e:#}"))
}

enum ShellCommand {
    Input(Vec<u8>),
    Resize(u16, u16),
    Close,
}
async fn shell(
    session: Arc<Session>,
    id: u64,
    container: Option<String>,
    cols: u16,
    rows: u16,
    mut commands: mpsc::UnboundedReceiver<ShellCommand>,
    events: Events,
) {
    let result = async {
        let mut channel = timeout(Duration::from_secs(8), session.channel_open_session()).await??;
        channel.request_pty(true, "xterm-256color", cols as u32, rows as u32, 0, 0, &[]).await?;
        if let Some(container) = container { channel.exec(true, docker_shell(&container)?).await?; }
        else { channel.request_shell(true).await?; }
        loop {
            tokio::select! {
                msg = channel.wait() => match msg {
                    Some(ChannelMsg::Data { data }) | Some(ChannelMsg::ExtendedData { data, .. }) => events.send(Event::Data(id, data.to_vec())).await,
                    Some(ChannelMsg::Failure) => bail!("Server rejected shell or PTY request"),
                    Some(ChannelMsg::Close) | None => break,
                    _ => {},
                },
                cmd = commands.recv() => match cmd {
                    Some(ShellCommand::Input(data)) => channel.data(data.as_slice()).await?,
                    Some(ShellCommand::Resize(cols, rows)) => channel.window_change(cols as u32, rows as u32, 0, 0).await?,
                    Some(ShellCommand::Close) | None => { let _ = channel.close().await; break; },
                }
            }
        }
        Ok::<_, anyhow::Error>(())
    }.await;
    events
        .send(Event::ShellClosed(
            id,
            result
                .err()
                .map(|e| format!("{e:#}"))
                .unwrap_or_else(|| "session closed".into()),
        ))
        .await;
}

/// Idle polling cadence. Each poll opens one SSH channel, and the host starts a
/// shell for it, so these intervals bound the client's own load on the server.
const DOCKER_VISIBLE_SECS: u64 = 5;
const DOCKER_HIDDEN_SECS: u64 = 15;
pub const HOST_DETAILS_SECS: u64 = 10;
/// Security status is refreshed on every sixth host-details poll (once a minute).
pub const SECURITY_EVERY_POLLS: u64 = 6;

async fn run(session: Session, mut commands: mpsc::UnboundedReceiver<Command>, events: Events) {
    let session = Arc::new(session);
    let mut tasks = JoinSet::new();
    let mut shells = HashMap::new();
    events.send(Event::Connected).await;
    let (s, e) = (session.clone(), events.clone());
    tasks.spawn(async move {
        let mut tick = interval(Duration::from_secs(3));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            e.send(Event::Metrics(message(metrics(&s).await))).await;
        }
    });
    let (docker_visible, mut visible) = watch::channel(false);
    let (s, e) = (session.clone(), events.clone());
    tasks.spawn(async move {
        // The tab count needs `docker ps` while hidden; stats only matter on screen.
        let mut previous: Vec<Container> = vec![];
        loop {
            let shown = *visible.borrow_and_update();
            let mut result = docker(&s, shown).await;
            if let Ok(list) = &mut result {
                if !shown {
                    carry_stats(list, &previous);
                }
                previous.clone_from(list);
            }
            e.send(Event::Docker(message(result))).await;
            let wait = Duration::from_secs(if shown {
                DOCKER_VISIBLE_SECS
            } else {
                DOCKER_HIDDEN_SECS
            });
            tokio::select! {
                _ = sleep(wait) => {},
                changed = visible.changed() => if changed.is_err() { break; },
            }
        }
    });
    let (s, e) = (session.clone(), events.clone());
    tasks.spawn(async move {
        let mut tick = interval(Duration::from_secs(HOST_DETAILS_SECS));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut security: Option<(String, String)> = None;
        let mut poll: u64 = 0;
        loop {
            tick.tick().await;
            let refresh_security = security.is_none() || poll.is_multiple_of(SECURITY_EVERY_POLLS);
            poll = poll.wrapping_add(1);
            let result = async {
                let command = if refresh_security {
                    format!("{HOST_DETAILS_COMMAND}; {HOST_SECURITY_COMMAND}")
                } else {
                    HOST_DETAILS_COMMAND.to_owned()
                };
                let snapshot = exec_limited(&s, &command, 8, 256 * 1024).await?;
                if snapshot.code != 0 {
                    bail!(
                        "Host details: {}",
                        snapshot.stderr.chars().take(240).collect::<String>()
                    );
                }
                let mut details = parse_host_details(&snapshot.out)?;
                if refresh_security {
                    security = Some((details.firewall.clone(), details.fail2ban.clone()));
                } else if let Some((firewall, fail2ban)) = &security {
                    details.firewall.clone_from(firewall);
                    details.fail2ban.clone_from(fail2ban);
                }
                Ok(Box::new(details))
            }
            .await;
            e.send(Event::HostDetails(message(result))).await;
        }
    });
    let mut health = interval(Duration::from_secs(1));
    let reason = loop {
        tokio::select! {
            _ = health.tick() => if session.is_closed() { break "SSH connection closed by remote host"; },
            _ = tasks.join_next(), if !tasks.is_empty() => {},
            command = commands.recv() => {
                let Some(command) = command else { break "Disconnected"; };
                let (s, e) = (session.clone(), events.clone());
                match command {
                    Command::Disconnect => break "Disconnected",
                    Command::Open { id, container, cols, rows } => {
                        let (tx, rx) = mpsc::unbounded_channel();
                        if let Some(old) = shells.insert(id, tx) { let _ = old.send(ShellCommand::Close); }
                        tasks.spawn(shell(s, id, container, cols, rows, rx, e));
                    },
                    Command::Input(id, data) => if let Some(tx) = shells.get(&id) { let _ = tx.send(ShellCommand::Input(data)); },
                    Command::Resize(id, cols, rows) => if let Some(tx) = shells.get(&id) { let _ = tx.send(ShellCommand::Resize(cols, rows)); },
                    Command::Close(id) => if let Some(tx) = shells.remove(&id) { let _ = tx.send(ShellCommand::Close); },
                    Command::Docker => { tasks.spawn(async move { e.send(Event::Docker(message(docker(&s, true).await))).await; }); },
                    Command::DockerVisible(shown) => { docker_visible.send_if_modified(|v| std::mem::replace(v, shown) != shown); },
                    Command::Inspect(id) => { tasks.spawn(async move {
                        let result = async {
                            let r = exec(&s, &format!("docker inspect {}", container_id(&id)?), 15).await?;
                            if r.code != 0 { bail!("{}", r.stderr); }
                            let value: serde_json::Value = serde_json::from_str(&r.out)?;
                            Ok(value.as_array().and_then(|a| a.first()).cloned().unwrap_or(value))
                        }.await;
                        e.send(Event::Inspect(id, message(result))).await;
                    }); },
                    Command::Action(id, action) => { tasks.spawn(async move {
                        let result = async {
                            if action != "restart" && action != "stop" { bail!("Invalid container action"); }
                            let r = exec(&s, &format!("docker {action} {}", container_id(&id)?), 30).await?;
                            if r.code != 0 { bail!("{}", r.stderr); }
                            Ok(format!("Container {action} completed"))
                        }.await;
                        e.send(Event::Action(id, message(result))).await;
                        e.send(Event::Docker(message(docker(&s, true).await))).await;
                    }); },
                    Command::Logs { request, container, options } => { tasks.spawn(async move {
                        let result = async {
                            let r = exec(&s, &logs_command(&container, &options)?, 15).await?;
                            if r.code != 0 { bail!("{}", if r.out.is_empty() { r.stderr } else { r.out }); }
                            Ok(r.out)
                        }.await;
                        e.send(Event::Logs(request, message(result))).await;
                    }); },
                }
            }
        }
    };
    tasks.abort_all();
    let _ = timeout(
        Duration::from_secs(2),
        session.disconnect(Disconnect::ByApplication, reason, "en"),
    )
    .await;
    events.send(Event::Disconnected(reason.into())).await;
}

#[cfg(test)]
#[path = "../tests/support/server.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::*;
    fn key(dir: &std::path::Path, name: &str, pass: &str) -> String {
        let path = dir.join(name);
        assert!(
            std::process::Command::new("/usr/bin/ssh-keygen")
                .args(["-q", "-t", "ed25519", "-N", pass, "-f"])
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        std::fs::read_to_string(path).unwrap()
    }
    async fn next(rx: &mut mpsc::Receiver<Event>) -> Event {
        timeout(Duration::from_secs(10), rx.recv())
            .await
            .expect("SSH event timed out")
            .expect("SSH worker ended")
    }
    #[tokio::test]
    async fn ssh_password_key_auth_multiplexing_and_remote_commands() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let host_key = key(dir.path(), "host", "");
        let (port, fixture, server) = fixture::start(&host_key).await?;
        let credentials = || Credentials {
            password: "fixture-password".into(),
            private_key: String::new(),
            passphrase: String::new(),
        };
        let connect = |credentials| Connect {
            host: "127.0.0.1".into(),
            port,
            username: "tester".into(),
            credentials,
        };
        let hosts = dir.path().join("known.json");
        let mut wrong = credentials();
        wrong.password = "wrong".into();
        assert!(
            authenticate_with_store(connect(wrong), hosts.clone())
                .await
                .is_err()
        );
        let (metadata_tx, mut metadata_rx) = mpsc::channel(16);
        let session = authenticate_inner(
            connect(credentials()),
            hosts.clone(),
            Some(Events {
                tx: metadata_tx,
                context: eframe::egui::Context::default(),
            }),
        )
        .await?;
        let mut metadata = SshDetails::default();
        while let Ok(Event::SshDetails(details)) = metadata_rx.try_recv() {
            metadata = details;
        }
        assert!(metadata.fingerprint.starts_with("SHA256:"));
        assert!(!metadata.cipher.is_empty());
        let output = exec(&session, "stderr-test", 3).await?;
        assert_eq!(output.code, 7);
        assert_eq!(output.stderr, "test error");
        assert!(exec_limited(&session, "stderr-test", 3, 4).await.is_err());
        let encrypted = key(dir.path(), "client", "secret-passphrase");
        let key_credentials = Credentials {
            private_key: encrypted,
            passphrase: "secret-passphrase".into(),
            password: String::new(),
        };
        let key_session = authenticate_with_store(connect(key_credentials), hosts.clone()).await?;
        key_session
            .disconnect(Disconnect::ByApplication, "done", "")
            .await?;
        let (tx, rx) = mpsc::unbounded_channel();
        let (event_tx, mut events) = mpsc::channel(1024);
        let worker = tokio::spawn(run(
            session,
            rx,
            Events {
                tx: event_tx,
                context: eframe::egui::Context::default(),
            },
        ));
        assert!(matches!(next(&mut events).await, Event::Connected));
        for id in [1, 2] {
            tx.send(Command::Open {
                id,
                container: None,
                cols: 80,
                rows: 24,
            })?;
        }
        tx.send(Command::Resize(1, 120, 40))?;
        tx.send(Command::Input(2, "hello 界\r".as_bytes().to_vec()))?;
        tx.send(Command::Logs {
            request: 42,
            container: "abc123def456".into(),
            options: LogsOptions {
                tail: 500,
                timestamps: true,
                since: "1h".into(),
                ..Default::default()
            },
        })?;
        tx.send(Command::DockerVisible(true))?;
        tx.send(Command::Inspect("abc123def456".into()))?;
        tx.send(Command::Action("abc123def456".into(), "restart".into()))?;
        tx.send(Command::Open {
            id: 3,
            container: Some("abc123def456".into()),
            cols: 90,
            rows: 30,
        })?;
        let (
            mut echoed,
            mut docker_shell,
            mut logs,
            mut inspect,
            mut action,
            mut metrics,
            mut docker,
            mut details,
        ) = (false, false, false, false, false, false, false, false);
        for _ in 0..40 {
            match next(&mut events).await {
                Event::Data(2, data) if String::from_utf8_lossy(&data).contains("hello 界") => {
                    echoed = true
                }
                Event::Data(3, data)
                    if String::from_utf8_lossy(&data).contains("root@container") =>
                {
                    docker_shell = true
                }
                Event::Logs(42, Ok(text)) => {
                    assert!(text.contains("retrying upstream"));
                    logs = true;
                }
                Event::Inspect(_, Ok(value)) => {
                    assert_eq!(value["Config"]["Image"], "nginx:alpine");
                    inspect = true;
                }
                Event::Action(_, Ok(_)) => action = true,
                Event::Metrics(Ok(m)) => {
                    assert_eq!(m.hostname, "fixture-vm");
                    metrics = true;
                }
                Event::HostDetails(Ok(d)) => {
                    assert_eq!(d.network.unwrap().interface, "eth0");
                    assert_eq!(d.sockets[0].port, "22");
                    assert_eq!(d.processes[0].name, "sshd");
                    assert!(d.firewall.contains("permission denied"));
                    details = true;
                }
                // Hidden polls omit stats; the visible poll and refreshes include them.
                Event::Docker(Ok(c)) => docker |= c[0].cpu == "2.1%",
                Event::Error(e) => panic!("{e}"),
                _ => {}
            }
            if echoed && docker_shell && logs && inspect && action && metrics && docker && details {
                break;
            }
        }
        assert!(
            echoed && docker_shell && logs && inspect && action && metrics && docker && details
        );
        assert!(
            fixture
                .received
                .lock()
                .unwrap()
                .iter()
                .any(|s| s == "resize:120x40")
        );
        tx.send(Command::Close(1))?;
        loop {
            if matches!(next(&mut events).await, Event::ShellClosed(1, _)) {
                break;
            }
        }
        tx.send(Command::Disconnect)?;
        timeout(Duration::from_secs(3), worker).await??;
        server.abort();
        Ok(())
    }
}
