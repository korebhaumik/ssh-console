use crate::{
    logs::Logs,
    model::*,
    ssh::{Backend, Command, Event},
    store,
    terminal::Terminal,
};
use eframe::egui::{self, Color32, FontId, Frame, RichText, Stroke, Vec2};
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

use crate::ui::{self as design, ACCENT, GREEN, Icon, Kind, RED};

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
    remember: bool,
    cache: bool,
    selected: String,
}
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Single,
    Columns,
    Rows,
}

mod connection;
mod docker;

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
    docker_view: bool,
    metrics: Option<Metrics>,
    metrics_error: Option<String>,
    cpu_history: VecDeque<f64>,
    mem_history: VecDeque<f64>,
    containers: Option<Result<Arc<[Container]>, String>>,
    docker_refreshing: bool,
    query: String,
    filter: String,
    sort: String,
    table: bool,
    inspect: HashMap<String, Result<serde_json::Value, String>>,
    inspecting: HashSet<String>,
    expanded: HashSet<String>,
    actions: HashSet<String>,
    notice: Option<(String, bool)>,
    selected_container: Option<Container>,
    inspect_tab: bool,
    env_filter: String,
    logs: Option<Logs>,
    log_sequence: u64,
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
            docker_view: false,
            metrics: None,
            metrics_error: None,
            cpu_history: VecDeque::new(),
            mem_history: VecDeque::new(),
            containers: None,
            docker_refreshing: false,
            query: String::new(),
            filter: "all".into(),
            sort: "status".into(),
            table: false,
            inspect: HashMap::new(),
            inspecting: HashSet::new(),
            expanded: HashSet::new(),
            actions: HashSet::new(),
            notice: None,
            selected_container: None,
            inspect_tab: false,
            env_filter: String::new(),
            logs: None,
            log_sequence: 0,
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
        let credentials = match store::load_credentials(&p.id) {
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
        self.metrics_error = None;
        self.containers = None;
        self.cpu_history.clear();
        self.mem_history.clear();
        self.inspect.clear();
        self.inspecting.clear();
        self.expanded.clear();
        self.actions.clear();
        self.logs = None;
        self.selected_container = None;
        self.notice = None;
        self.docker_refreshing = false;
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
                Event::Metrics(result) => match result {
                    Ok(m) => {
                        self.cpu_history.push_back(m.cpu);
                        self.mem_history
                            .push_back(m.mem.as_ref().map(|m| m.pct).unwrap_or(0.0));
                        if self.cpu_history.len() > 40 {
                            self.cpu_history.pop_front();
                            self.mem_history.pop_front();
                        }
                        self.metrics = Some(m);
                        self.metrics_error = None;
                    }
                    Err(err) => self.metrics_error = Some(err),
                },
                Event::Docker(result) => {
                    self.containers = Some(result.map(Into::into));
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
        if !self.inspect.contains_key(id) && self.inspecting.insert(id.into()) {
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

    fn workspace(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .exact_height(54.0)
            .frame(
                Frame::new()
                    .fill(chrome_ctx(ctx))
                    .inner_margin(egui::Margin::symmetric(16, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    design::icon(ui, Icon::Terminal, design::palette(ui).blue, 19.0);
                    ui.label(RichText::new("console").monospace().size(15.0).strong());
                    ui.label(RichText::new("│").weak());
                    dot(ui, GREEN);
                    ui.add_sized(
                        [(ui.available_width() - 440.0).max(95.0), 32.0],
                        egui::Label::new(
                            RichText::new(&self.connection)
                                .monospace()
                                .size(12.0)
                                .strong(),
                        )
                        .truncate()
                        .halign(egui::Align::Min),
                    )
                    .on_hover_text(&self.connection);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if design::button(ui, Icon::Close, "Disconnect", Kind::Ghost).clicked() {
                            self.disconnect();
                        }
                        theme_menu(ui);
                        let count = self
                            .containers
                            .as_ref()
                            .and_then(|r| r.as_ref().ok())
                            .map(|list| list.len())
                            .map(|n| n.to_string())
                            .unwrap_or("—".into());
                        if design::button(
                            ui,
                            Icon::Container,
                            &format!("Docker  {count}"),
                            if self.docker_view {
                                Kind::Selected
                            } else {
                                Kind::Ghost
                            },
                        )
                        .clicked()
                        {
                            self.docker_view = true;
                        }
                        if design::button(
                            ui,
                            Icon::Terminal,
                            &format!("Terminals  {}", self.terminals.len()),
                            if !self.docker_view {
                                Kind::Selected
                            } else {
                                Kind::Ghost
                            },
                        )
                        .clicked()
                        {
                            self.docker_view = false;
                        }
                    });
                });
            });
        if self.phase != Phase::Connected {
            return;
        }
        egui::TopBottomPanel::bottom("status")
            .exact_height(28.0)
            .frame(
                Frame::new()
                    .fill(chrome_ctx(ctx))
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 18.0;
                ui.horizontal(|ui| {
                    dot(ui, GREEN);
                    ui.label(RichText::new(&self.connection).size(10.0).strong());
                    ui.label(RichText::new("│").weak());
                    if let Some(m) = &self.metrics {
                        ui.label(
                            RichText::new(format!(
                                "up {}  │  1m: {:.2}",
                                uptime(m.uptime),
                                m.load[0]
                            ))
                            .size(10.0)
                            .weak(),
                        );
                    }
                    if let Some(Ok(containers)) = &self.containers {
                        ui.label(
                            RichText::new(format!("│  docker: {} containers", containers.len()))
                                .size(10.0)
                                .weak(),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(chrono::Local::now().format("%H:%M:%S").to_string())
                                .size(10.0),
                        );
                        ui.label(
                            RichText::new("[ssh active]")
                                .size(10.0)
                                .color(ACCENT)
                                .strong(),
                        );
                    });
                });
            });
        if self.docker_view {
            egui::CentralPanel::default().show(ctx, |ui| {
                self.docker_ui(ui);
            });
        } else {
            if self.sidebar {
                egui::SidePanel::right("telemetry")
                    .default_width(336.0)
                    .width_range(312.0..=450.0)
                    .resizable(true)
                    .frame(
                        Frame::new()
                            .fill(design::Palette::new(ctx.style().visuals.dark_mode).canvas)
                            .inner_margin(10.0),
                    )
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            card(ui).inner_margin(10.0).show(ui, |ui| {
                                self.metrics_ui(ui);
                            });
                            ui.add_space(3.0);
                            card(ui).inner_margin(10.0).show(ui, |ui| {
                                self.docker_sidebar(ui);
                            });
                        });
                    });
            }
            egui::CentralPanel::default()
                .frame(
                    Frame::new()
                        .fill(design::Palette::new(ctx.style().visuals.dark_mode).canvas)
                        .inner_margin(10.0),
                )
                .show(ctx, |ui| {
                    self.terminals_ui(ui);
                });
        }
        self.container_window(ctx);
    }
    fn terminals_ui(&mut self, ui: &mut egui::Ui) {
        if self.terminals.is_empty() {
            card(ui).inner_margin(28.0).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() / 2.0 - 80.0).max(0.0));
                    design::icon(ui, Icon::Terminal, design::palette(ui).blue, 32.0);
                    ui.label(
                        RichText::new("A fresh shell is one click away")
                            .size(18.0)
                            .strong(),
                    );
                    design::hint(ui, "Open a terminal to start working on this host.");
                    if design::button(ui, Icon::Plus, "Open host shell", Kind::Primary).clicked() {
                        self.new_terminal(None);
                    }
                });
            });
            return;
        }
        let mut close = None;
        card(ui).inner_margin(0.0).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            Frame::new()
                .fill(chrome(ui))
                .corner_radius(egui::CornerRadius {
                    nw: 12,
                    ne: 12,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(egui::Margin::symmetric(7, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let tabs_width = (ui.available_width() - 172.0).max(70.0);
                        egui::ScrollArea::horizontal()
                            .id_salt("tabs")
                            .max_width(tabs_width)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    for t in &mut self.terminals {
                                        ui.push_id(t.id, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 1.0;
                                                if self.rename == Some(t.id) {
                                                    let edit = ui.add(
                                                        design::field(
                                                            &mut self.rename_text,
                                                            "Session name",
                                                        )
                                                        .id(egui::Id::new(("rename", t.id)))
                                                        .desired_width(105.0),
                                                    );
                                                    if ui
                                                        .input(|i| i.key_pressed(egui::Key::Escape))
                                                    {
                                                        self.rename = None;
                                                    } else if edit.lost_focus()
                                                        || ui.input(|i| {
                                                            i.key_pressed(egui::Key::Enter)
                                                        })
                                                    {
                                                        if !self.rename_text.trim().is_empty() {
                                                            t.title =
                                                                self.rename_text.trim().into();
                                                        }
                                                        self.rename = None;
                                                    }
                                                } else {
                                                    let r = design::button(
                                                        ui,
                                                        if t.container.is_some() {
                                                            Icon::Container
                                                        } else {
                                                            Icon::Terminal
                                                        },
                                                        &t.title,
                                                        if self.active == Some(t.id) {
                                                            Kind::Selected
                                                        } else {
                                                            Kind::Ghost
                                                        },
                                                    )
                                                    .on_hover_text(
                                                        "Double-click to rename this session",
                                                    );
                                                    if r.clicked() {
                                                        if self.secondary_focused
                                                            && self.layout != Layout::Single
                                                            && self.active != Some(t.id)
                                                        {
                                                            self.secondary = Some(t.id);
                                                        } else {
                                                            self.active = Some(t.id);
                                                        }
                                                        t.focus();
                                                    }
                                                    if r.double_clicked() {
                                                        self.rename = Some(t.id);
                                                        self.rename_text = t.title.clone();
                                                        ui.memory_mut(|m| {
                                                            m.request_focus(egui::Id::new((
                                                                "rename", t.id,
                                                            )))
                                                        });
                                                    }
                                                }
                                                if design::icon_button(
                                                    ui,
                                                    Icon::Close,
                                                    &format!("Close {}", t.title),
                                                    false,
                                                )
                                                .clicked()
                                                {
                                                    close = Some(t.id);
                                                }
                                            });
                                        });
                                    }
                                });
                            });
                        if design::icon_button(ui, Icon::Plus, "New terminal · ⌘T", false).clicked()
                        {
                            self.new_terminal(None);
                        }
                        ui.separator();
                        for (symbol, layout, tip) in [
                            (Icon::Single, Layout::Single, "Single pane"),
                            (Icon::Columns, Layout::Columns, "Split side-by-side · ⌘D"),
                            (Icon::Rows, Layout::Rows, "Split stacked · ⇧⌘D"),
                        ] {
                            if design::icon_button(ui, symbol, tip, self.layout == layout).clicked()
                            {
                                self.set_layout(layout);
                            }
                        }
                        if design::icon_button(
                            ui,
                            Icon::Chart,
                            "Show or hide host telemetry",
                            self.sidebar,
                        )
                        .clicked()
                        {
                            self.sidebar = !self.sidebar;
                        }
                    });
                });
            if let Some(id) = close {
                self.close_terminal(id);
            }
            let rect = ui.available_rect_before_wrap();
            if self.layout == Layout::Single {
                if let Some(id) = self.active {
                    self.terminal_pane(ui, rect, id, false);
                }
            } else {
                let secondary = self
                    .secondary
                    .filter(|id| {
                        Some(*id) != self.active && self.terminals.iter().any(|t| t.id == *id)
                    })
                    .or_else(|| {
                        self.terminals
                            .iter()
                            .find(|t| Some(t.id) != self.active)
                            .map(|t| t.id)
                    });
                self.secondary = secondary;
                let (a, b) = if self.layout == Layout::Columns {
                    let mid = rect.center().x;
                    (
                        egui::Rect::from_min_max(rect.min, egui::pos2(mid - 2.0, rect.max.y)),
                        egui::Rect::from_min_max(egui::pos2(mid + 2.0, rect.min.y), rect.max),
                    )
                } else {
                    let mid = rect.center().y;
                    (
                        egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, mid - 2.0)),
                        egui::Rect::from_min_max(egui::pos2(rect.min.x, mid + 2.0), rect.max),
                    )
                };
                if let Some(id) = self.active {
                    self.terminal_pane(ui, a, id, false);
                }
                if let Some(id) = secondary {
                    self.terminal_pane(ui, b, id, true);
                }
            }
        });
    }
    fn terminal_pane(&mut self, ui: &mut egui::Ui, rect: egui::Rect, id: u64, secondary: bool) {
        let split = self.layout != Layout::Single;
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(rect).id_salt(("pane", id)),
            |ui| {
                if split {
                    Frame::new()
                        .fill(chrome(ui))
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                dot(
                                    ui,
                                    if secondary {
                                        Color32::from_rgb(192, 132, 252)
                                    } else {
                                        GREEN
                                    },
                                );
                                let mut selected = id;
                                let title = self
                                    .terminals
                                    .iter()
                                    .find(|t| t.id == id)
                                    .map(|t| t.title.clone())
                                    .unwrap_or_default();
                                egui::ComboBox::from_id_salt(("pane_select", secondary))
                                    .width(130.0)
                                    .selected_text(title)
                                    .show_ui(ui, |ui| {
                                        for t in &self.terminals {
                                            if Some(t.id)
                                                != (if secondary {
                                                    self.active
                                                } else {
                                                    self.secondary
                                                })
                                            {
                                                ui.selectable_value(&mut selected, t.id, &t.title);
                                            }
                                        }
                                    });
                                if selected != id {
                                    if secondary {
                                        self.secondary = Some(selected);
                                    } else {
                                        self.active = Some(selected);
                                    }
                                }
                                if design::icon_button(
                                    ui,
                                    Icon::Maximize,
                                    "Maximize this pane",
                                    false,
                                )
                                .clicked()
                                {
                                    self.active = Some(selected);
                                    self.set_layout(Layout::Single);
                                }
                            });
                        });
                }
                if self.selected_container.is_some() {
                    ui.disable();
                }
                let tx = self.backend.as_ref().map(|b| &b.tx);
                if let Some(t) = self.terminals.iter_mut().find(|t| t.id == id) {
                    t.ui(ui, tx);
                }
                if ui.rect_contains_pointer(rect) && ui.input(|i| i.pointer.any_pressed()) {
                    self.secondary_focused = secondary;
                }
            },
        );
    }
    fn metrics_ui(&mut self, ui: &mut egui::Ui) {
        caption(ui, "# HOST TELEMETRY");
        if let Some(err) = &self.metrics_error {
            ui.label(
                RichText::new(if self.metrics.is_some() {
                    "telemetry stale"
                } else {
                    "telemetry unavailable"
                })
                .small()
                .color(RED),
            )
            .on_hover_text(err);
        }
        let Some(m) = &self.metrics else {
            ui.label(RichText::new("polling host…").weak());
            ui.add_space(135.0);
            return;
        };
        ui.label(
            RichText::new(format!("up {} · {}", uptime(m.uptime), m.hostname))
                .small()
                .weak(),
        );
        ui.columns(2, |columns| {
            card(&columns[0])
                .inner_margin(8.0)
                .show(&mut columns[0], |ui| {
                    ui.set_min_height(154.0);
                    caption(ui, &format!("CPU · {} CORES", m.cpus));
                    ui.label(RichText::new(format!("{:.1}%", m.cpu)).size(20.0).strong());
                    sparkline(ui, &self.cpu_history);
                    ui.separator();
                    ui.horizontal(|ui| {
                        for (i, label) in ["1M", "5M", "15M"].iter().enumerate() {
                            ui.vertical(|ui| {
                                caption(ui, label);
                                ui.label(RichText::new(format!("{:.2}", m.load[i])).size(10.0));
                            });
                        }
                    });
                });
            card(&columns[1])
                .inner_margin(8.0)
                .show(&mut columns[1], |ui| {
                    ui.set_min_height(154.0);
                    caption(ui, "MEMORY");
                    ui.label(
                        RichText::new(
                            m.mem
                                .as_ref()
                                .map(|m| format!("{:.1}%", m.pct))
                                .unwrap_or("—".into()),
                        )
                        .size(20.0)
                        .strong(),
                    );
                    sparkline(ui, &self.mem_history);
                    ui.separator();
                    if let Some(mem) = &m.mem {
                        ui.label(
                            RichText::new(format!("{} used", bytes(mem.used)))
                                .size(11.0)
                                .weak(),
                        );
                        ui.label(
                            RichText::new(format!("of {}", bytes(mem.total)))
                                .size(11.0)
                                .weak(),
                        );
                    }
                });
        });
        card(ui).inner_margin(9.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                caption(ui, "DISK /");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(
                            m.disk
                                .as_ref()
                                .map(|m| format!("{:.1}%", m.pct))
                                .unwrap_or("—".into()),
                        )
                        .size(18.0)
                        .strong(),
                    );
                });
            });
            ui.add(
                egui::ProgressBar::new(
                    m.disk.as_ref().map(|m| m.pct as f32 / 100.0).unwrap_or(0.0),
                )
                .fill(ACCENT)
                .desired_height(4.0),
            );
            if let Some(disk) = &m.disk {
                ui.label(
                    RichText::new(format!(
                        "{} used · {} free of {}",
                        bytes(disk.used),
                        bytes(disk.available),
                        bytes(disk.total)
                    ))
                    .size(9.0)
                    .weak(),
                );
            }
        });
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
                if let egui::Event::Screenshot { image, .. } = event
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
        } else {
            self.login(ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(if self.phase == Phase::Connected {
            100
        } else {
            500
        }));
    }
    #[cfg(feature = "qa")]
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if let Ok(scene) = std::env::var("SSH_CONSOLE_QA_SCENE")
            && scene.ends_with("-menu")
            && matches!(self.qa_frame, 4 | 5)
        {
            let id = egui::Id::new(if scene.starts_with("profiles") {
                "qa-profile-picker"
            } else {
                "qa-log-options"
            });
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

fn chrome(ui: &egui::Ui) -> Color32 {
    design::palette(ui).surface
}
fn chrome_ctx(ctx: &egui::Context) -> Color32 {
    design::Palette::new(ctx.style().visuals.dark_mode).surface
}
fn card(ui: &egui::Ui) -> Frame {
    design::card(ui)
}
fn caption(ui: &mut egui::Ui, text: &str) {
    design::caption(ui, text);
}
fn dot(ui: &mut egui::Ui, color: Color32) {
    let color = design::tone(ui, color);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.0, color);
}
fn secret_field(
    ui: &mut egui::Ui,
    value: &mut String,
    reveal: &mut bool,
    placeholder: &str,
    id: &str,
) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [ui.available_width() - 40.0, 36.0],
            design::field(value, placeholder)
                .id_salt(id)
                .password(!*reveal),
        );
        if design::icon_button(
            ui,
            if *reveal { Icon::EyeOff } else { Icon::Eye },
            if *reveal {
                "Hide secret"
            } else {
                "Show secret"
            },
            false,
        )
        .clicked()
        {
            *reveal = !*reveal;
        }
    });
}
fn theme_menu(ui: &mut egui::Ui) {
    ui.menu_button("Appearance", |ui| {
        caption(ui, "APPEARANCE");
        let mut theme = ui.ctx().options(|o| o.theme_preference);
        for (label, value) in [
            ("System", egui::ThemePreference::System),
            ("Light", egui::ThemePreference::Light),
            ("Dark", egui::ThemePreference::Dark),
        ] {
            if ui.selectable_value(&mut theme, value, label).clicked() {
                ui.ctx().set_theme(value);
                ui.close();
            }
        }
    });
}
fn sparkline(ui: &mut egui::Ui, history: &VecDeque<f64>) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), egui::Sense::hover());
    let points: Vec<_> = history
        .iter()
        .enumerate()
        .map(|(i, n)| {
            egui::pos2(
                rect.min.x + i as f32 * rect.width() / 39.0,
                rect.max.y - 2.0 - (*n as f32 / 100.0) * (rect.height() - 4.0),
            )
        })
        .collect();
    if points.len() > 1 {
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(1.5_f32, ACCENT)));
    }
}
