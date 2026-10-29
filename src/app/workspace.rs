//! Native terminal workbench: measured reference layout around the existing PTY.
use super::*;
use design::{docker as d, workspace as w};
use egui::{Pos2, Rect};
mod banner;
mod loading;
mod pane;
mod radar;
mod tabs;
mod telemetry;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum RadarTab {
    Network,
    Processes,
    Security,
}

/// Twelve columns with one shared gutter; the right deck owns four columns.
fn workbench_rects(rect: Rect, sidebar: bool) -> (Rect, Option<Rect>) {
    let rect = rect.shrink(w::px(12.0));
    if sidebar && rect.width() >= 900.0 {
        let gap = w::px(12.0);
        let right = (rect.width() + gap) / 3.0 - gap;
        let left = Rect::from_min_max(
            rect.min,
            egui::pos2(rect.right() - right - gap, rect.bottom()),
        );
        let right = Rect::from_min_max(egui::pos2(left.right() + gap, rect.top()), rect.max);
        (left, Some(right))
    } else {
        (rect, None)
    }
}
pub(super) fn traffic_bytes(value: f64) -> String {
    if value >= 1e9 {
        format!("{:.1} GB", value / 1e9)
    } else if value >= 1e6 {
        format!("{:.2} MB", value / 1e6)
    } else if value >= 1e3 {
        format!("{:.0} KB", value / 1e3)
    } else {
        format!("{value:.0} B")
    }
}
impl Console {
    pub(super) fn workspace(&mut self, ctx: &egui::Context) {
        design::native_titlebar_height(ctx, w::px(36.0));
        self.workspace_header(ctx);
        if self.phase != Phase::Connected {
            return;
        }
        self.workspace_status(ctx);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(if self.docker_view {
                d::Colors::new(ctx.style().visuals.dark_mode).canvas
            } else if ctx.style().visuals.dark_mode {
                Color32::from_rgb(6, 8, 12)
            } else {
                design::Palette::new(false).canvas
            }))
            .show(ctx, |ui| {
                if self.docker_view {
                    self.docker_ui(ui);
                    return;
                }
                w::style(ui);
                let (left, right) = workbench_rects(ui.max_rect(), self.sidebar);
                self.terminals_ui(ui, left);
                if let Some(right) = right {
                    ui.scope_builder(
                        egui::UiBuilder::new().id_salt("host-deck").max_rect(right),
                        |ui| {
                            ui.set_clip_rect(right.intersect(ui.clip_rect()));
                            egui::ScrollArea::vertical()
                                .id_salt("telemetry-scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let origin = ui.cursor().min;
                                    let width = ui.available_width() / w::SCALE;
                                    self.host_matrix(ui, w::at(origin, 0.0, 0.0, width, 340.0));
                                    let radar_height =
                                        ((right.height() / w::SCALE) - 352.0).max(360.0);
                                    self.host_radar(
                                        ui,
                                        w::at(origin, 0.0, 352.0, width, radar_height),
                                    );
                                    ui.allocate_rect(
                                        w::at(origin, 0.0, 0.0, width, 352.0 + radar_height),
                                        egui::Sense::hover(),
                                    );
                                });
                        },
                    );
                }
            });
        if self.telemetry_popup && !self.docker_view {
            let mut open = true;
            egui::Window::new("Host telemetry")
                .id(egui::Id::new("compact-telemetry"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(w::px(464.0))
                .max_height((ctx.content_rect().height() - 100.0).max(200.0))
                .show(ctx, |ui| {
                    w::style(ui);
                    egui::ScrollArea::vertical()
                        .id_salt("compact-deck")
                        .show(ui, |ui| {
                            let origin = ui.cursor().min;
                            let width = ui.available_width() / w::SCALE;
                            self.host_matrix(ui, w::at(origin, 0.0, 0.0, width, 340.0));
                            self.host_radar(ui, w::at(origin, 0.0, 352.0, width, 416.0));
                            ui.allocate_rect(
                                w::at(origin, 0.0, 0.0, width, 768.0),
                                egui::Sense::hover(),
                            );
                        });
                });
            self.telemetry_popup = open;
        }
        self.container_window(ctx);
    }
    fn focused_terminal(&self) -> Option<u64> {
        if self.secondary_focused && self.layout != Layout::Single {
            self.secondary
        } else {
            self.active
        }
    }
    /// Explicit operator action: replace the prompt's pending line, then execute.
    fn quick_exec(&mut self, command: &'static str) {
        if let Some(id) = self.focused_terminal()
            && let Some(t) = self.terminals.iter_mut().find(|t| t.id == id && !t.closed)
        {
            t.focus();
            self.send(Command::Input(id, format!("\x15{command}\r").into_bytes()));
        }
    }
    fn clear_terminal(&mut self) {
        if let Some(id) = self.focused_terminal()
            && let Some(t) = self.terminals.iter_mut().find(|t| t.id == id && !t.closed)
        {
            t.focus();
            self.send(Command::Input(id, vec![12]));
        }
    }
    fn terminals_ui(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let bg = if ui.visuals().dark_mode {
            Color32::from_rgb(5, 7, 11)
        } else {
            Color32::WHITE
        };
        d::panel(ui, rect, bg, c.card_border, w::px(6.0));
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("terminal-workbench")
                .max_rect(rect.shrink(w::px(1.0))),
            |ui| {
                ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                let rect = ui.max_rect();
                let width = rect.width() / w::SCALE;
                self.terminal_tabs(ui, w::at(rect.min, 0.0, 0.0, width, 40.0));
                self.terminal_context(ui, w::at(rect.min, 0.0, 40.0, width, 26.0));
                let mut content = Rect::from_min_max(
                    rect.min + Vec2::new(0.0, w::px(66.0)),
                    rect.max - Vec2::new(0.0, w::px(38.0)),
                );
                if self.terminals.is_empty() {
                    let button = Rect::from_center_size(
                        content.center(),
                        Vec2::new(w::px(180.0), w::px(32.0)),
                    );
                    if w::button(
                        ui,
                        button,
                        "open-empty",
                        Some(Icon::Plus),
                        "Open host shell",
                        Kind::Selected,
                    )
                    .clicked()
                    {
                        self.new_terminal(None);
                    }
                } else if self.layout == Layout::Single {
                    if let Some(id) = self.active {
                        let host_shell = self
                            .terminals
                            .iter()
                            .find(|t| t.id == id)
                            .is_some_and(|t| t.container.is_none());
                        if host_shell && content.height() >= w::px(300.0) && self.metrics.is_some()
                        {
                            self.host_banner(
                                ui,
                                w::at(content.min, 16.0, 16.0, width - 32.0, 96.0),
                            );
                            content.min.y += w::px(112.0);
                        }
                        self.terminal_pane(ui, content, id, false);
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
                        (
                            Rect::from_min_max(
                                content.min,
                                egui::pos2(content.center().x - w::px(2.0), content.bottom()),
                            ),
                            Rect::from_min_max(
                                egui::pos2(content.center().x + w::px(2.0), content.top()),
                                content.max,
                            ),
                        )
                    } else {
                        (
                            Rect::from_min_max(
                                content.min,
                                egui::pos2(content.right(), content.center().y - w::px(2.0)),
                            ),
                            Rect::from_min_max(
                                egui::pos2(content.left(), content.center().y + w::px(2.0)),
                                content.max,
                            ),
                        )
                    };
                    if let Some(id) = self.active {
                        self.terminal_pane(ui, a, id, false);
                    }
                    if let Some(id) = secondary {
                        self.terminal_pane(ui, b, id, true);
                    }
                }
                self.quick_bar(
                    ui,
                    Rect::from_min_max(
                        egui::pos2(rect.left(), rect.bottom() - w::px(38.0)),
                        rect.max,
                    ),
                );
            },
        );
    }
    fn terminal_context(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        ui.painter().rect_filled(rect, 0.0, c.recessed);
        w::line(ui, rect, 26.0);
        let title = self
            .focused_terminal()
            .and_then(|id| self.terminals.iter().find(|t| t.id == id))
            .map(|t| {
                format!(
                    "{}  •  {}",
                    if t.closed { "closed" } else { "PTY" },
                    if t.container.is_some() {
                        "container shell"
                    } else {
                        &self.connection
                    }
                )
            })
            .unwrap_or_else(|| "No active shell".into());
        ui.painter().circle_filled(
            rect.min + Vec2::new(w::px(17.0), rect.height() / 2.0),
            w::px(3.0),
            c.green,
        );
        let wide = rect.width() >= w::px(760.0);
        w::label(
            ui,
            w::at(
                rect.min,
                24.0,
                0.0,
                if wide {
                    350.0
                } else {
                    rect.width() / w::SCALE - 34.0
                },
                26.0,
            ),
            title,
            11.0,
            c.muted,
        );
        if wide {
            let x = rect.width() / w::SCALE - 288.0;
            w::label(
                ui,
                w::at(rect.min, x, 0.0, 32.0, 26.0),
                "Try:",
                10.0,
                c.faint,
            );
            for (offset, width, label, command) in [
                (32.0, 55.0, "sysinfo", "uname -a; uptime; free -h; df -h /"),
                (88.0, 70.0, "docker ps", "docker ps"),
                (159.0, 77.0, "ss -tulnp", "ss -tulnp"),
                (237.0, 33.0, "top", "top"),
            ] {
                let r = w::button(
                    ui,
                    w::at(rect.min, x + offset, 2.0, width, 22.0),
                    ("try", label),
                    None,
                    label,
                    Kind::Ghost,
                );
                if r.on_hover_text(command).clicked() {
                    self.quick_exec(command);
                }
            }
        }
    }
    fn quick_bar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        ui.painter().rect_filled(rect, 0.0, c.recessed);
        w::line(ui, rect, 0.0);
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("quick-exec")
                .max_rect(rect.shrink2(Vec2::new(w::px(12.0), w::px(8.0)))),
            |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("quick-scroll")
                    .show(ui, |ui| {
                        let origin = ui.cursor().min;
                        w::glyph(
                            ui,
                            w::at(origin, 0.0, 0.0, 12.0, 22.0),
                            Icon::Zap,
                            12.0,
                            c.blue,
                        );
                        w::label(
                            ui,
                            w::at(origin, 17.0, 0.0, 76.0, 22.0),
                            "QUICK EXEC:",
                            10.0,
                            c.faint,
                        );
                        let mut x = 99.0;
                        for (width, label, command) in [
                            (90.0, "$ top-procs", "top -b -n 1 | head -25"),
                            (64.0, "$ df -h", "df -h"),
                            (70.0, "$ free -m", "free -m"),
                            (90.0, "$ open-ports", "ss -tulnp"),
                            (110.0, "$ docker stats", "docker stats --no-stream"),
                        ] {
                            if w::button(
                                ui,
                                w::at(origin, x, 0.0, width, 22.0),
                                label,
                                None,
                                label,
                                Kind::Default,
                            )
                            .on_hover_text(command)
                            .clicked()
                            {
                                self.quick_exec(command);
                            }
                            x += width + 6.0;
                        }
                        if rect.width() > w::px(880.0) {
                            w::label(
                                ui,
                                w::at(
                                    origin,
                                    (rect.width() / w::SCALE - 264.0).max(x + 12.0),
                                    0.0,
                                    240.0,
                                    22.0,
                                ),
                                "Click any snippet to execute in shell",
                                10.0,
                                c.faint,
                            );
                        }
                        ui.allocate_rect(w::at(origin, 0.0, 0.0, x, 22.0), egui::Sense::hover());
                    });
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::{click_at, docker_frame, text_position};
    #[test]
    fn reference_grid_preserves_gutters_and_collapses_at_minimum_size() {
        let rect = Rect::from_min_size(
            Pos2::new(0.0, w::px(80.0)),
            Vec2::new(1280.0, 800.0 - w::px(108.0)),
        );
        let (left, right) = workbench_rects(rect, true);
        let right = right.unwrap();
        assert!((left.left() - 10.6667).abs() < 0.01);
        assert!((left.top() - 81.7778).abs() < 0.01);
        assert!((left.width() - 835.5556).abs() < 0.01);
        assert!((right.width() - 412.4444).abs() < 0.01);
        assert!((right.left() - left.right() - w::px(12.0)).abs() < 0.01);
        assert_eq!(left.bottom(), right.bottom());
        assert!(
            workbench_rects(
                Rect::from_min_size(Pos2::ZERO, Vec2::new(760.0, 480.0)),
                true
            )
            .1
            .is_none()
        );
    }
    #[test]
    fn compact_telemetry_and_tab_rename_remain_accessible() {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "workspace-reference");
        let size = Vec2::new(760.0, 580.0);
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        let clear = text_position(&output, "Clear");
        click_at(&mut app, &ctx, size, clear - Vec2::new(w::px(42.0), 0.0));
        assert!(app.telemetry_popup);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        text_position(&output, "HOST TELEMETRY");
        app.telemetry_popup = false;
        output = docker_frame(&mut app, &ctx, size, vec![]);
        let tab = text_position(&output, "terminal 1");
        click_at(&mut app, &ctx, size, tab);
        click_at(&mut app, &ctx, size, tab);
        assert_eq!(app.rename, app.active);
        let _ = docker_frame(&mut app, &ctx, size, vec![]);
        let _ = docker_frame(
            &mut app,
            &ctx,
            size,
            vec![
                egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND,
                },
                egui::Event::Text("workbench".into()),
            ],
        );
        let _ = docker_frame(
            &mut app,
            &ctx,
            size,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert_eq!(app.terminals[0].title, "workbench");
        assert!(app.rename.is_none());
    }
    #[test]
    fn quick_actions_clear_and_radar_tabs_preserve_the_focused_shell() {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "workspace-reference");
        app.set_layout(Layout::Columns);
        app.secondary_focused = true;
        let target = app.secondary.unwrap();
        let first = app.active;
        let (backend, mut commands, _) = Backend::fixture(&app.runtime);
        app.backend = Some(backend);
        let size = Vec2::new(1280.0, 800.0);
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        while commands.try_recv().is_ok() {}
        let click = |app: &mut Console, label: &str, output: &egui::FullOutput| {
            click_at(app, &ctx, size, text_position(output, label))
        };
        click(&mut app, "$ df -h", &output);
        assert!(
            matches!(commands.try_recv(),Ok(Command::Input(id,data)) if id==target && data==b"\x15df -h\r")
        );
        output = docker_frame(&mut app, &ctx, size, vec![]);
        click(&mut app, "Clear", &output);
        assert!(
            matches!(commands.try_recv(),Ok(Command::Input(id,data)) if id==target && data==[12])
        );
        output = docker_frame(&mut app, &ctx, size, vec![]);
        click(&mut app, "Processes", &output);
        assert!(app.radar_tab == RadarTab::Processes);
        output = docker_frame(&mut app, &ctx, size, vec![]);
        text_position(&output, "dockerd");
        click(&mut app, "Security", &output);
        assert!(app.radar_tab == RadarTab::Security);
        output = docker_frame(&mut app, &ctx, size, vec![]);
        text_position(&output, "chacha20-poly1305@openssh.com");
        click(&mut app, "Dump report to terminal", &output);
        assert!(
            matches!(commands.try_recv(),Ok(Command::Input(id,data)) if id==target && String::from_utf8_lossy(&data).contains("HOST REPORT"))
        );
        assert_eq!(app.active, first);
        assert_eq!(app.secondary, Some(target));
        app.terminals
            .iter_mut()
            .find(|t| t.id == target)
            .unwrap()
            .close("fixture closed");
        app.quick_exec("df -h");
        app.clear_terminal();
        assert!(commands.try_recv().is_err());
    }
}
