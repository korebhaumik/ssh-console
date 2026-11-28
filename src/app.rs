use crate::{
    logs::Logs,
    model::*,
    ssh::{Backend, Command, Event},
    store,
    terminal::Terminal,
};
use eframe::egui::{self, Color32, Frame, RichText, Stroke, Vec2};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::Arc,
    time::Duration,
};
use zeroize::Zeroize;

#[cfg(any(test, feature = "qa"))]
mod fixtures;
#[cfg(test)]
mod tests;

use crate::ui::{self as design, GREEN, Icon, Kind, RED};

#[derive(PartialEq)]
enum Phase {
    Idle,
    Connecting,
    Connected,
}
#[derive(Default)]
struct Form {
    host: String,
    port: String,
    username: String,
    label: String,
    key: bool,
    credentials: Credentials,
    reveal: bool,
    /// Private keys stay masked until the user asks to preview them.
    reveal_key: bool,
    remember: bool,
    cache: bool,
    selected: String,
    /// Removing a saved host deletes its credentials, so it takes a second click.
    confirm_remove: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Single,
    Columns,
    Rows,
}

mod backdrop;
mod chrome;
mod connection;
mod docker;
mod inspect;
mod workspace;

pub struct Console {
    runtime: tokio::runtime::Runtime,
    backend: Option<Backend>,
    phase: Phase,
    form: Form,
    profiles: Vec<Profile>,
    error: Option<String>,
    connection: String,
    terminals: Vec<Terminal>,
    sequence: u64,
    terminal_sequence: u64,
    active: Option<u64>,
    secondary: Option<u64>,
    secondary_focused: bool,
    rename: Option<u64>,
    rename_text: String,
    layout: Layout,
    sidebar: bool,
    telemetry_popup: bool,
    docker_view: bool,
    host_details: Option<(HostDetails, std::time::Instant)>,
    host_details_error: Option<String>,
    ssh_details: SshDetails,
    radar_tab: workspace::RadarTab,
    metrics: Option<Metrics>,
    metrics_error: Option<String>,
    cpu_history: VecDeque<f64>,
    /// Recent network receive/transmit rates (bytes/s) for the telemetry sparklines.
    net_history: VecDeque<(f64, f64)>,
    containers: Option<Result<Arc<[Container]>, String>>,
    /// Derived from `containers` and the dashboard controls; see `DockerSummary`.
    docker_summary: Option<docker::DockerSummary>,
    docker_refreshing: bool,
    /// When the container list last arrived, for the dashboard's "refreshed" note.
    docker_updated: Option<std::time::Instant>,
    /// Last Docker visibility sent to the backend, which skips stats while hidden.
    docker_visible_sent: bool,
    query: String,
    filter: String,
    sort: String,
    table: bool,
    inspect: HashMap<String, Result<serde_json::Value, String>>,
    inspecting: HashSet<String>,
    actions: HashSet<String>,
    notice: Option<(String, bool)>,
    selected_container: Option<Container>,
    inspect_tab: bool,
    env_filter: String,
    logs: Option<Logs>,
    log_sequence: u64,
    backdrop: backdrop::Backdrop,
    #[cfg(feature = "qa")]
    qa_frame: u64,
    #[cfg(feature = "qa")]
    qa_started: Option<std::time::Instant>,
    #[cfg(feature = "qa")]
    qa_requested: bool,
}

impl Console {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::with_context(&cc.egui_ctx)
    }
    fn with_context(ctx: &egui::Context) -> Self {
        crate::ui::install(ctx);
        ctx.set_theme(egui::ThemePreference::System);
        let preview = cfg!(feature = "qa") && std::env::var_os("SSH_CONSOLE_QA_SCENE").is_some();
        let (profiles, error) = match if cfg!(test) || preview {
            Ok(vec![])
        } else {
            store::load_profiles()
        } {
            Ok(p) => (p, None),
            Err(e) => (vec![], Some(format!("Could not load saved profiles: {e}"))),
        };
        let mut app = Self {
            runtime: tokio::runtime::Builder::new_multi_thread()
                .worker_threads(3)
                .enable_all()
                .build()
                .expect("Could not start SSH runtime"),
            backend: None,
            phase: Phase::Idle,
            form: Form {
                port: "22".into(),
                remember: true,
                cache: true,
                ..Default::default()
            },
            profiles,
            error,
            connection: String::new(),
            terminals: vec![],
            sequence: 0,
            terminal_sequence: 0,
            active: None,
            secondary: None,
            secondary_focused: false,
            rename: None,
            rename_text: String::new(),
            layout: Layout::Single,
            sidebar: true,
            telemetry_popup: false,
            docker_view: false,
            host_details: None,
            host_details_error: None,
            ssh_details: SshDetails::default(),
            radar_tab: workspace::RadarTab::Network,
            metrics: None,
            metrics_error: None,
            cpu_history: VecDeque::new(),
            net_history: VecDeque::new(),
            containers: None,
            docker_summary: None,
            docker_refreshing: false,
            docker_updated: None,
            docker_visible_sent: false,
            query: String::new(),
            filter: "all".into(),
            sort: "status".into(),
            table: false,
            inspect: HashMap::new(),
            inspecting: HashSet::new(),
            actions: HashSet::new(),
            notice: None,
            selected_container: None,
            inspect_tab: false,
            env_filter: String::new(),
            logs: None,
            log_sequence: 0,
            backdrop: backdrop::Backdrop::default(),
            #[cfg(feature = "qa")]
            qa_frame: 0,
            #[cfg(feature = "qa")]
            qa_started: None,
            #[cfg(feature = "qa")]
            qa_requested: false,
        };
        if let Some(profile) = app.profiles.first().cloned() {
            app.apply_profile(profile);
        }
        #[cfg(feature = "qa")]
        if let Ok(scene) = std::env::var("SSH_CONSOLE_QA_SCENE") {
            app.qa_scene(ctx, &scene);
        }
        app
    }
    fn send(&self, command: Command) {
        if let Some(b) = &self.backend {
            b.send(command);
        }
    }
    fn apply_profile(&mut self, p: Profile) {
        let credentials = match if p.save_credentials {
            store::load_credentials(&p.id)
        } else {
            Ok(Credentials::default())
        } {
            Ok(c) => c,
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                Credentials::default()
            }
        };
        self.form = Form {
            selected: p.id,
            host: p.host,
            port: if p.port == 0 {
                "22".into()
            } else {
                p.port.to_string()
            },
            username: p.username,
            label: p.name,
            key: p.auth_mode == "key",
            remember: true,
            cache: p.save_credentials,
            credentials,
            ..Default::default()
        };
    }
    fn save_profile(&mut self) -> anyhow::Result<()> {
        let f = &mut self.form;
        let id = if f.selected.is_empty() {
            format!("profile_{}", chrono::Utc::now().timestamp_millis())
        } else {
            f.selected.clone()
        };
        let name = if f.label.trim().is_empty() {
            format!(
                "{}@{}{}",
                f.username.trim(),
                f.host.trim(),
                if f.port == "22" {
                    String::new()
                } else {
                    format!(":{}", f.port)
                }
            )
        } else {
            f.label.trim().into()
        };
        let mut credentials = f.credentials.clone();
        if f.key {
            credentials.password.zeroize();
        } else {
            credentials.private_key.zeroize();
            credentials.passphrase.zeroize();
        }
        store::save_credentials(&id, f.cache.then_some(&credentials))?;
        let p = Profile {
            id: id.clone(),
            name: name.clone(),
            host: f.host.trim().into(),
            port: f.port.parse()?,
            username: f.username.trim().into(),
            auth_mode: if f.key { "key" } else { "password" }.into(),
            save_credentials: f.cache,
            updated_at: chrono::Utc::now().timestamp_millis(),
        };
        self.profiles.retain(|p| p.id != id);
        self.profiles.insert(0, p);
        store::save_profiles(&self.profiles)?;
        f.selected = id;
        f.label = name;
        Ok(())
    }
    fn connect(&mut self, ctx: &egui::Context) {
        self.error = None;
        if self.form.remember
            && let Err(e) = self.save_profile()
        {
            self.error = Some(format!("Could not save profile: {e:#}"));
            return;
        }
        let f = &self.form;
        let Ok(port) = f.port.parse::<u16>() else {
            self.error = Some("Port must be between 1 and 65535".into());
            return;
        };
        if port == 0 {
            self.error = Some("Port must be between 1 and 65535".into());
            return;
        }
        let mut credentials = f.credentials.clone();
        if f.key {
            credentials.password.zeroize();
        } else {
            credentials.private_key.zeroize();
            credentials.passphrase.zeroize();
        }
        self.connection = format!(
            "{}@{}{}",
            f.username.trim(),
            f.host.trim(),
            if port == 22 {
                String::new()
            } else {
                format!(":{port}")
            }
        );
        self.backend = Some(Backend::connect(
            &self.runtime,
            Connect {
                host: f.host.trim().trim_matches(['[', ']']).into(),
                port,
                username: f.username.trim().into(),
                credentials,
            },
            ctx.clone(),
        ));
        self.phase = Phase::Connecting;
    }
    fn disconnect(&mut self) {
        self.send(Command::Disconnect);
        self.backend = None;
        self.phase = Phase::Idle;
        self.terminals.clear();
        self.active = None;
        self.secondary = None;
        self.metrics = None;
        self.host_details = None;
        self.telemetry_popup = false;
        self.host_details_error = None;
        self.ssh_details = SshDetails::default();
        self.metrics_error = None;
        self.containers = None;
        self.docker_summary = None;
        self.cpu_history.clear();
        self.net_history.clear();
        self.inspect.clear();
        self.inspecting.clear();
        self.actions.clear();
        self.logs = None;
        self.selected_container = None;
        self.backdrop.clear();
        self.notice = None;
        self.docker_refreshing = false;
        self.docker_updated = None;
        self.docker_visible_sent = false;
    }
    fn events(&mut self, ctx: &egui::Context) {
        let mut events = vec![];
        if let Some(backend) = &mut self.backend {
            for _ in 0..256 {
                match backend.rx.try_recv() {
                    Ok(event) => events.push(event),
                    Err(_) => break,
                }
            }
            if !backend.rx.is_empty() {
                ctx.request_repaint();
            }
        }
        for event in events {
            match event {
                Event::Connected => {
                    self.phase = Phase::Connected;
                    self.terminal_sequence = 0;
                    self.layout = Layout::Single;
                    self.docker_view = false;
                    self.form.credentials = Credentials::default();
                    self.new_terminal(None);
                }
                Event::Error(err) => {
                    self.disconnect();
                    self.error = Some(err);
                }
                Event::Disconnected(reason) => {
                    self.disconnect();
                    self.error = Some(reason);
                }
                Event::Data(id, data) => {
                    let tx = self.backend.as_ref().map(|b| &b.tx);
                    if let Some(t) = self.terminals.iter_mut().find(|t| t.id == id) {
                        t.feed(&data, tx);
                    }
                }
                Event::ShellClosed(id, reason) => {
                    if let Some(t) = self.terminals.iter_mut().find(|t| t.id == id) {
                        t.close(&reason);
                    }
                }
                Event::SshDetails(details) => self.ssh_details = details,
                Event::HostDetails(result) => match result {
                    Ok(mut details) => {
                        let now = std::time::Instant::now();
                        network_rates(
                            &mut details,
                            self.host_details.as_ref().map(|(d, t)| (d, *t)),
                            now,
                        );
                        if let Some(n) = &details.network
                            && let (Some(rx), Some(tx)) = (n.rx_rate, n.tx_rate)
                        {
                            self.net_history.push_back((rx, tx));
                            if self.net_history.len() > 40 {
                                self.net_history.pop_front();
                            }
                        }
                        self.host_details = Some((*details, now));
                        self.host_details_error = None;
                    }
                    Err(error) => self.host_details_error = Some(error),
                },
                Event::Metrics(result) => match result {
                    Ok(m) => {
                        self.cpu_history.push_back(m.cpu);
                        if self.cpu_history.len() > 40 {
                            self.cpu_history.pop_front();
                        }
                        self.metrics = Some(m);
                        self.metrics_error = None;
                    }
                    Err(err) => self.metrics_error = Some(err),
                },
                Event::Docker(result) => {
                    self.containers = Some(result.map(Into::into));
                    self.docker_updated = Some(std::time::Instant::now());
                    self.docker_refreshing = false;
                }
                Event::Inspect(id, result) => {
                    self.inspecting.remove(&id);
                    self.inspect.insert(id, result);
                }
                Event::Action(id, result) => {
                    self.actions.remove(&id);
                    self.notice = Some(match result {
                        Ok(s) => (s, false),
                        Err(e) => (e, true),
                    });
                }
                Event::Logs(request, result) => {
                    if let Some(logs) = &mut self.logs
                        && logs.request == request
                    {
                        logs.receive(result);
                    }
                }
            }
        }
    }
    fn new_terminal(&mut self, container: Option<Container>) {
        if let Some(c) = &container
            && let Some(t) = self
                .terminals
                .iter_mut()
                .find(|t| t.container.as_deref() == Some(&c.id) && !t.closed)
        {
            self.active = Some(t.id);
            t.focus();
            self.docker_view = false;
            return;
        }
        self.sequence += 1;
        self.terminal_sequence += 1;
        let title = container
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_else(|| format!("terminal {}", self.terminal_sequence));
        let t = Terminal::new(self.sequence, title, container.map(|c| c.id));
        self.active = Some(t.id);
        self.secondary_focused = false;
        self.terminals.push(t);
        self.docker_view = false;
    }
    fn close_terminal(&mut self, id: u64) {
        self.send(Command::Close(id));
        self.terminals.retain(|t| t.id != id);
        if self.active == Some(id) {
            self.active = self.terminals.last().map(|t| t.id);
        }
        if self.secondary == Some(id) {
            self.secondary = None;
        }
    }
    fn set_layout(&mut self, layout: Layout) {
        if layout != Layout::Single && self.terminals.len() == 1 {
            let old = self.active;
            self.new_terminal(None);
            self.secondary = self.active;
            self.active = old;
        }
        self.layout = layout;
        if let Some(t) = self
            .terminals
            .iter_mut()
            .find(|t| Some(t.id) == self.active)
        {
            t.focus();
        }
    }
    fn request_inspect(&mut self, id: &str) {
        if !self.inspect.contains_key(id) {
            self.refresh_inspect(id);
        }
    }
    fn refresh_inspect(&mut self, id: &str) {
        if self.inspecting.insert(id.into()) {
            self.send(Command::Inspect(id.into()));
        }
    }
    fn select_container(&mut self, c: Container, inspect: bool) {
        if self.logs.as_ref().is_none_or(|l| l.container() != c.id) {
            self.logs = Some(Logs::new(c.id.clone()));
        }
        self.request_inspect(&c.id);
        self.env_filter.clear();
        self.selected_container = Some(c);
        self.inspect_tab = inspect;
    }
    fn refresh_docker(&mut self) {
        if !self.docker_refreshing {
            self.docker_refreshing = true;
            self.send(Command::Docker);
        }
    }
    fn action(&mut self, id: &str, action: &str) {
        if self.actions.insert(id.into()) {
            self.send(Command::Action(id.into(), action.into()));
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Q)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.phase != Phase::Connected
            || self.selected_container.is_some()
            || self.rename.is_some()
        {
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Num1)) {
            self.docker_view = false;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Num2)) {
            self.docker_view = true;
        }
        if self.docker_view && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::R)) {
            self.refresh_docker();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::T)) {
            self.new_terminal(None);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::W))
            && let Some(id) = if self.secondary_focused {
                self.secondary
            } else {
                self.active
            }
        {
            self.close_terminal(id);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::D)) {
            self.set_layout(if ctx.input(|i| i.modifiers.shift) {
                Layout::Rows
            } else {
                Layout::Columns
            });
        }
    }
}
impl eframe::App for Console {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.events(ctx);
        self.shortcuts(ctx);
        #[cfg(feature = "qa")]
        {
            self.qa_frame += 1;
            let settled = self
                .qa_started
                .get_or_insert_with(std::time::Instant::now)
                .elapsed()
                > Duration::from_millis(700);
            if std::env::var_os("SSH_CONSOLE_QA_OUTPUT").is_some() {
                ctx.request_repaint();
            }
            if self.qa_frame >= 12
                && settled
                && !self.qa_requested
                && std::env::var_os("SSH_CONSOLE_QA_OUTPUT").is_some()
            {
                self.qa_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            for event in ctx.input(|i| i.events.clone()) {
                if let egui::Event::Screenshot {
                    image, user_data, ..
                } = event
                    && user_data.data.is_none()
                    && let Ok(path) = std::env::var("SSH_CONSOLE_QA_OUTPUT")
                {
                    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                    image::save_buffer(
                        path,
                        &rgba,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    )
                    .expect("QA screenshot failed");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        if self.phase == Phase::Connected {
            self.workspace(ctx);
            if self.docker_view != self.docker_visible_sent {
                self.docker_visible_sent = self.docker_view;
                self.send(Command::DockerVisible(self.docker_view));
            }
        } else {
            self.login(ctx);
        }
        // No fixed-rate loop: backend events, input, loaders, the status clock,
        // cursor blink and live-log polling each request the repaint they need.
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        design::limit_texture_size(input);
        #[cfg(not(feature = "qa"))]
        let _ = ctx;
        #[cfg(feature = "qa")]
        if let Ok(scene) = std::env::var("SSH_CONSOLE_QA_SCENE")
            && scene.ends_with("-menu")
            && matches!(self.qa_frame, 4 | 5)
        {
            let id = if scene.starts_with("logs-tail") {
                egui::Id::new("log_tail").with("qa-trigger")
            } else if scene.starts_with("logs-time") {
                egui::Id::new("log_time").with("qa-trigger")
            } else {
                egui::Id::new(
                    if scene.starts_with("profiles") || scene.starts_with("login-appearance") {
                        "qa-login-appearance"
                    } else {
                        "qa-log-options"
                    },
                )
            };
            if let Some(rect) = ctx.data(|d| d.get_temp::<egui::Rect>(id)) {
                let pos = rect.center();
                input.events.push(egui::Event::PointerMoved(pos));
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: self.qa_frame == 4,
                    modifiers: egui::Modifiers::NONE,
                });
            }
        }
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.send(Command::Disconnect);
    }
}

fn caption(ui: &mut egui::Ui, text: &str) {
    design::caption(ui, text);
}
