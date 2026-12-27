//! Local SSH protocol fixture. No real Docker daemon or remote VM is required.
use anyhow::Result;
use russh::{
    Channel, ChannelId,
    keys::decode_secret_key,
    server::{self, Auth, Msg, Server as _, Session, VerifiedPublicKey},
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone, Default)]
pub struct Fixture {
    pub received: Arc<Mutex<Vec<String>>>,
}
impl server::Server for Fixture {
    type Handler = Self;
    fn new_client(&mut self, _: Option<std::net::SocketAddr>) -> Self {
        self.clone()
    }
}
impl server::Handler for Fixture {
    type Error = anyhow::Error;
    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth> {
        Ok(if user == "tester" && password == "fixture-password" {
            Auth::Accept
        } else {
            Auth::reject()
        })
    }
    async fn auth_publickey(&mut self, user: &str, _: VerifiedPublicKey<'_>) -> Result<Auth> {
        Ok(if user == "tester" {
            Auth::Accept
        } else {
            Auth::reject()
        })
    }
    async fn channel_open_session(
        &mut self,
        _: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _: &mut Session,
    ) -> Result<()> {
        reply.accept().await;
        Ok(())
    }
    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _: &str,
        cols: u32,
        rows: u32,
        _: u32,
        _: u32,
        _: &[(russh::Pty, u32)],
        session: &mut Session,
    ) -> Result<()> {
        self.received
            .lock()
            .unwrap()
            .push(format!("pty:{cols}x{rows}"));
        session.channel_success(channel)?;
        Ok(())
    }
    async fn window_change_request(
        &mut self,
        _: ChannelId,
        cols: u32,
        rows: u32,
        _: u32,
        _: u32,
        _: &mut Session,
    ) -> Result<()> {
        self.received
            .lock()
            .unwrap()
            .push(format!("resize:{cols}x{rows}"));
        Ok(())
    }
    async fn shell_request(&mut self, channel: ChannelId, session: &mut Session) -> Result<()> {
        session.channel_success(channel)?;
        session.data(channel, b"\x1b[32mtester@fixture\x1b[0m:~$ ".as_slice())?;
        Ok(())
    }
    async fn data(&mut self, channel: ChannelId, data: &[u8], session: &mut Session) -> Result<()> {
        self.received
            .lock()
            .unwrap()
            .push(String::from_utf8_lossy(data).into());
        session.data(channel, data.to_vec())?;
        Ok(())
    }
    async fn exec_request(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<()> {
        let cmd = String::from_utf8_lossy(data);
        self.received.lock().unwrap().push(cmd.to_string());
        session.channel_success(channel)?;
        let output = if cmd.starts_with("docker exec -it") {
            session.data(channel, b"root@container:/# ".as_slice())?;
            return Ok(());
        } else if cmd.contains("===HOST:system===") {
            "===HOST:system===\nLinux 6.8\nFixture Linux\n===HOST:network===\neth0 00000000 1\n===HOST:counters===\neth0: 10000 0 0 0 0 0 0 0 20000 0\n===HOST:sockets===\ntcp LISTEN 0 128 0.0.0.0:22 *:* users:((\"sshd\",pid=1,fd=3))\n===HOST:processes===\n1 root 0.1 1024 sshd\n===HOST:firewall===\nERROR: permission denied\n===HOST:fail2ban===\nunavailable: fail2ban is not installed\n".into()
        } else if cmd.contains("===METRICS_SEP===") {
            format!(
                "cpu 100 0 50 800 50 0 0 0\n===METRICS_SAMPLE===\n{}",
                "cpu 130 0 60 850 60 0 0 0\n===METRICS_SEP===\nMem: 8589934592 2147483648 1073741824 0 1073741824 6442450944\n===METRICS_SEP===\nFilesystem 1B Used Avail Use% Mounted\n/dev/sda 100000000000 20000000000 80000000000 20% /\n===METRICS_SEP===\n86460 2\n0.5 0.4 0.3 1/2 9\n===METRICS_SEP===\nfixture-vm\n4"
            )
        } else if cmd.starts_with("docker ps") {
            "{\"ID\":\"abc123def456\",\"Names\":\"web\",\"Image\":\"nginx:alpine\",\"State\":\"running\",\"Status\":\"Up 2 hours\",\"Ports\":\"0.0.0.0:8080->80/tcp\"}\n".into()
        } else if cmd.starts_with("docker stats") {
            "{\"Name\":\"web\",\"CPUPerc\":\"2.1%\",\"MemUsage\":\"16MiB / 1GiB\"}\n".into()
        } else if cmd.starts_with("docker logs") {
            "2026-10-26T10:00:00.000Z {\"level\":\"info\",\"msg\":\"ready\"}\n2026-10-26T10:00:01.000Z [WARN] retrying upstream\n".into()
        } else if cmd.starts_with("docker inspect") {
            "[{\"Id\":\"abc123def456\",\"Created\":\"2026-10-25T10:00:00Z\",\"Config\":{\"Image\":\"nginx:alpine\",\"Env\":[\"PORT=80\"],\"Cmd\":[\"nginx\"]},\"Mounts\":[],\"NetworkSettings\":{\"Networks\":{\"bridge\":{\"IPAddress\":\"172.17.0.2\"}}}}]".into()
        } else if cmd.starts_with("docker restart") || cmd.starts_with("docker stop") {
            "abc123def456\n".into()
        } else if cmd == "stderr-test" {
            session.extended_data(channel, 1, b"test error".as_slice())?;
            session.exit_status_request(channel, 7)?;
            session.eof(channel)?;
            session.close(channel)?;
            return Ok(());
        } else {
            "fixture output\n".into()
        };
        session.data(channel, output.into_bytes())?;
        session.exit_status_request(channel, 0)?;
        session.eof(channel)?;
        session.close(channel)?;
        Ok(())
    }
}
pub async fn start(key: &str) -> Result<(u16, Fixture, tokio::task::JoinHandle<()>)> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let port = listener.local_addr()?.port();
    let config = Arc::new(server::Config {
        keys: vec![decode_secret_key(key, None)?],
        auth_rejection_time: Duration::from_millis(5),
        auth_rejection_time_initial: Some(Duration::ZERO),
        ..Default::default()
    });
    let fixture = Fixture::default();
    let mut server = fixture.clone();
    let task = tokio::spawn(async move {
        server.run_on_socket(config, &listener).await.unwrap();
    });
    Ok((port, fixture, task))
}
