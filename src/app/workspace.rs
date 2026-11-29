//! Native terminal workbench: measured reference layout around the existing PTY.
use super::*;
use design::{docker as d, tui, workspace as w};
use egui::{Pos2, Rect};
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
                                    let radar_top = telemetry::MATRIX_HEIGHT + 12.0;
                                    self.host_matrix(
                                        ui,
                                        w::at(origin, 0.0, 0.0, width, telemetry::MATRIX_HEIGHT),
                                    );
                                    let radar_height =
                                        ((right.height() / w::SCALE) - radar_top).max(360.0);
                                    self.host_radar(
                                        ui,
                                        w::at(origin, 0.0, radar_top, width, radar_height),
                                    );
                                    ui.allocate_rect(
                                        w::at(origin, 0.0, 0.0, width, radar_top + radar_height),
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
                            let radar_top = telemetry::MATRIX_HEIGHT + 12.0;
                            self.host_matrix(
                                ui,
                                w::at(origin, 0.0, 0.0, width, telemetry::MATRIX_HEIGHT),
                            );
                            self.host_radar(ui, w::at(origin, 0.0, radar_top, width, 416.0));
                            ui.allocate_rect(
                                w::at(origin, 0.0, 0.0, width, radar_top + 416.0),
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
        // Square frame whose top line runs through the tab strip.
        let strip = w::px(tabs::STRIP);
        let frame = Rect::from_min_max(rect.min + Vec2::new(0.0, strip / 2.0), rect.max);
        tui::frame(ui, frame, bg, c.selected_border);
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("terminal-workbench")
                .max_rect(rect),
            |ui| {
                ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                self.terminal_tabs(
                    ui,
                    Rect::from_min_size(rect.min, Vec2::new(rect.width(), strip)),
                );
                let inner = frame.shrink(1.0);
                let context = Rect::from_min_size(
                    egui::pos2(inner.left(), inner.top() + w::px(6.0)),
                    Vec2::new(inner.width(), w::px(26.0)),
                );
                self.terminal_context(ui, context);
                let run_height = w::px(38.0);
                let content = Rect::from_min_max(
                    egui::pos2(inner.left(), context.bottom() + w::px(4.0)),
                    egui::pos2(inner.right(), inner.bottom() - run_height),
                );
                if self.terminals.is_empty() {
                    let label = "open host shell";
                    let width = tui::button_width(ui, Some("⌘T"), label, w::px(12.0));
                    let button =
                        Rect::from_center_size(content.center(), Vec2::new(width, w::px(28.0)));
                    if tui::button(
                        ui,
                        button,
                        "open-empty",
                        Some("⌘T"),
                        label,
                        tui::Tone::Accent,
                        w::px(12.0),
                    )
                    .clicked()
                    {
                        self.new_terminal(None);
                    }
                } else if self.layout == Layout::Single {
                    if let Some(id) = self.active {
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
                        egui::pos2(inner.left(), inner.bottom() - run_height),
                        inner.max,
                    ),
                );
            },
        );
    }
    /// `# Ubuntu 24.04.1 LTS · Linux 6.8 · hostname` on the left and the PTY grid
    /// on the right: the host identity printed like a shell comment.
    fn terminal_context(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let size = w::px(11.0);
        let focused = self
            .focused_terminal()
            .and_then(|id| self.terminals.iter().find(|t| t.id == id));
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let hostname = self.metrics.as_ref().map(|m| m.hostname.clone());
        let mut parts: Vec<(String, Color32)> = vec![("# ".into(), c.dim)];
        match focused {
            None => parts.push(("no active shell".into(), c.faint)),
            Some(t) if t.closed => parts.push(("session closed".into(), c.faint)),
            Some(t) if t.container.is_some() => {
                parts.push(("container shell".into(), c.blue));
                parts.push((" · ".into(), c.dim));
                parts.push((t.title.clone(), c.faint));
            }
            Some(_) => {
                match details.filter(|d| !d.distribution.is_empty()) {
                    Some(d) => {
                        parts.push((d.distribution.clone(), c.blue));
                        parts.push((" · ".into(), c.dim));
                        parts.push((d.kernel.clone(), c.faint));
                    }
                    None => parts.push((self.connection.clone(), c.faint)),
                }
                if let Some(hostname) = hostname {
                    parts.push((" · ".into(), c.dim));
                    parts.push((hostname, c.green));
                }
            }
        }
        let grid = focused
            .filter(|t| !t.closed)
            .map(|t| {
                let (cols, rows) = t.grid_size();
                format!("{cols}×{rows} · utf-8")
            })
            .unwrap_or_default();
        let grid_width = tui::text_width(ui, &grid, size);
        let left = rect.left() + w::px(14.0);
        let clip = rect.with_max_x(rect.right() - grid_width - w::px(24.0));
        let borrowed: Vec<tui::Part<'_>> = parts.iter().map(|(t, c)| (t.as_str(), *c)).collect();
        tui::parts(ui, left, rect.center().y, &borrowed, tui::mono(size), clip);
        tui::text(
            ui,
            rect.with_max_x(rect.right() - w::px(14.0)),
            &grid,
            tui::mono(size),
            c.dim,
            true,
        );
        radar::dashed(
            ui,
            Rect::from_min_size(
                egui::pos2(rect.left() + w::px(14.0), rect.bottom()),
                Vec2::new(rect.width() - w::px(28.0), 1.0),
            ),
        );
    }
    /// `run ›  $ sysinfo  $ top-procs …`: explicit commands for the focused shell.
    fn quick_bar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let size = w::px(12.0);
        radar::dashed(
            ui,
            Rect::from_min_size(
                egui::pos2(rect.left() + w::px(14.0), rect.top()),
                Vec2::new(rect.width() - w::px(28.0), 1.0),
            ),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("quick-exec")
                .max_rect(rect.shrink2(Vec2::new(w::px(14.0), w::px(7.0)))),
            |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("quick-scroll")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        let origin = ui.cursor().min;
                        let height = rect.height() - w::px(14.0);
                        let label_width = tui::text_width(ui, "run ›", size) + w::px(10.0);
                        tui::text(
                            ui,
                            Rect::from_min_size(origin, Vec2::new(label_width, height)),
                            "run ›",
                            tui::mono(size),
                            c.faint,
                            false,
                        );
                        let mut x = origin.x + label_width;
                        for (label, command) in [
                            ("$ sysinfo", "uname -a; uptime; free -h; df -h /"),
                            ("$ top-procs", "top -b -n 1 | head -25"),
                            ("$ df -h", "df -h"),
                            ("$ free -m", "free -m"),
                            ("$ open-ports", "ss -tulnp"),
                            ("$ docker stats", "docker stats --no-stream"),
                        ] {
                            let width = tui::button_width(ui, None, label, size);
                            if tui::button(
                                ui,
                                Rect::from_min_size(
                                    egui::pos2(x, origin.y),
                                    Vec2::new(width, height),
                                ),
                                label,
                                None,
                                label,
                                tui::Tone::Plain,
                                size,
                            )
                            .on_hover_text(command)
                            .clicked()
                            {
                                self.quick_exec(command);
                            }
                            x += width + w::px(6.0);
                        }
                        let hint = "→ focused shell";
                        let hint_width = tui::text_width(ui, hint, w::px(11.0));
                        let hint_x = rect.right() - w::px(14.0) - hint_width;
                        if hint_x > x + w::px(12.0) {
                            tui::text(
                                ui,
                                Rect::from_min_size(
                                    egui::pos2(hint_x, origin.y),
                                    Vec2::new(hint_width, height),
                                ),
                                hint,
                                tui::mono(w::px(11.0)),
                                c.dim,
                                false,
                            );
                        }
                        ui.allocate_rect(
                            Rect::from_min_size(origin, Vec2::new(x - origin.x, height)),
                            egui::Sense::hover(),
                        );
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
        let toggle = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new("pane-telemetry-toggle")))
            .expect("telemetry toggle missing");
        click_at(&mut app, &ctx, size, toggle.center());
        assert!(app.telemetry_popup);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        text_position(&output, "host telemetry");
        app.telemetry_popup = false;
        output = docker_frame(&mut app, &ctx, size, vec![]);
        let tab = text_position(&output, "0:terminal 1");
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
        click(&mut app, "clear", &output);
        assert!(
            matches!(commands.try_recv(),Ok(Command::Input(id,data)) if id==target && data==[12])
        );
        output = docker_frame(&mut app, &ctx, size, vec![]);
        click(&mut app, "procs", &output);
        assert!(app.radar_tab == RadarTab::Processes);
        output = docker_frame(&mut app, &ctx, size, vec![]);
        text_position(&output, "dockerd");
        click(&mut app, "security", &output);
        assert!(app.radar_tab == RadarTab::Security);
        output = docker_frame(&mut app, &ctx, size, vec![]);
        text_position(&output, "chacha20-poly1305@openssh.com");
        click(&mut app, "report → shell", &output);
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
