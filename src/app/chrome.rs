use super::workspace::traffic_bytes;
use super::*;
use design::{docker as d, tui, workspace as w};
impl Console {
    pub(super) fn workspace_header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("workspace-header")
            .exact_height(w::px(44.0))
            .frame(Frame::new().fill(d::Colors::new(ctx.style().visuals.dark_mode).header))
            .show(ctx, |ui| {
                w::style(ui);
                let c = w::colors(ui);
                let rect = ui.max_rect();
                let mid = rect.center().y;
                let size = w::px(12.0);
                w::line(ui, rect, 44.0);
                // Left: `>_ console │ ■ user@host label  ssh-2.0 · pinned`.
                let mut x = rect.left() + w::px(18.0);
                w::glyph(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(x, rect.top()),
                        Vec2::new(w::px(16.0), rect.height()),
                    ),
                    Icon::Terminal,
                    14.0,
                    c.blue,
                );
                x += w::px(24.0);
                let brand =
                    ui.painter()
                        .layout_no_wrap("console".into(), tui::bold(w::px(14.0)), c.white);
                x += brand.size().x;
                ui.painter().galley(
                    egui::pos2(x - brand.size().x, mid - brand.size().y / 2.0),
                    brand,
                    c.white,
                );
                x += w::px(10.0);
                text_at(ui, egui::pos2(x, mid), "│", size, c.dim);
                x += w::px(18.0);
                ui.painter().rect_filled(
                    egui::Rect::from_center_size(
                        egui::pos2(x + w::px(3.0), mid),
                        Vec2::splat(w::px(7.0)),
                    ),
                    0.0,
                    c.green,
                );
                x += w::px(14.0);
                // The right side is measured first so the host never runs under it.
                let views = self.view_labels();
                let tab_widths: Vec<f32> = views
                    .iter()
                    .map(|label| tui::text_width(ui, label, size) + w::px(18.0))
                    .collect();
                let appearance_width = tui::button_width(ui, None, "appearance", size);
                let disconnect_width = tui::button_width(ui, None, "disconnect", size);
                let right_width = tab_widths.iter().sum::<f32>()
                    + appearance_width
                    + disconnect_width
                    + w::px(16.0 + 8.0 + 20.0 + 8.0);
                let host_space = rect.right() - right_width - x - w::px(16.0);
                let host_width =
                    tui::text_width(ui, &self.connection, size).min(host_space.max(0.0));
                if host_width >= w::px(60.0) {
                    let host = egui::Rect::from_min_size(
                        egui::pos2(x, rect.top()),
                        Vec2::new(host_width, rect.height()),
                    );
                    d::label(ui, host, &self.connection, size, d::MONO, c.white)
                        .on_hover_text(&self.connection);
                    if ui
                        .interact(host, ui.id().with("copy-host"), egui::Sense::click())
                        .on_hover_text("Copy SSH address")
                        .clicked()
                    {
                        ctx.copy_text(self.connection.clone());
                    }
                    x += host_width + w::px(10.0);
                    let mut room = rect.right() - right_width - x - w::px(16.0);
                    if !self.form.label.is_empty() {
                        let label = format!("~ {}", self.form.label);
                        let width = tui::text_width(ui, &label, size);
                        if width <= room {
                            text_at(ui, egui::pos2(x, mid), &label, size, c.dim);
                            x += width + w::px(12.0);
                            room -= width + w::px(12.0);
                        }
                    }
                    // Host keys are pinned on first use and checked before auth.
                    let badge = "ssh-2.0 · pinned";
                    let width = tui::text_width(ui, badge, w::px(10.0)) + w::px(12.0);
                    if width <= room {
                        let badge_rect = egui::Rect::from_min_size(
                            egui::pos2(x, mid - w::px(10.0)),
                            Vec2::new(width, w::px(20.0)),
                        );
                        tui::frame(
                            ui,
                            badge_rect,
                            Color32::TRANSPARENT,
                            c.green.gamma_multiply(0.35),
                        );
                        text_at(
                            ui,
                            egui::pos2(x + w::px(6.0), mid),
                            badge,
                            w::px(10.0),
                            c.green,
                        );
                    }
                }
                // Right: `1:terminals(n) 2:docker(n) │ appearance  disconnect`.
                let height = w::px(26.0);
                let mut right = rect.right() - w::px(16.0);
                right -= disconnect_width;
                let disconnect = egui::Rect::from_min_size(
                    egui::pos2(right, mid - height / 2.0),
                    Vec2::new(disconnect_width, height),
                );
                if tui::button(
                    ui,
                    disconnect,
                    "disconnect",
                    None,
                    "disconnect",
                    tui::Tone::Danger,
                    size,
                )
                .on_hover_text("Close the SSH session")
                .clicked()
                {
                    self.disconnect();
                }
                right -= w::px(8.0) + appearance_width;
                let appearance = tui::button(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(right, mid - height / 2.0),
                        Vec2::new(appearance_width, height),
                    ),
                    "appearance",
                    None,
                    "appearance",
                    tui::Tone::Plain,
                    size,
                );
                egui::Popup::menu(&appearance).width(160.0).show(|ui| {
                    caption(ui, "APPEARANCE");
                    let mut theme = ctx.options(|o| o.theme_preference);
                    for (label, value) in [
                        ("System", egui::ThemePreference::System),
                        ("Light", egui::ThemePreference::Light),
                        ("Dark", egui::ThemePreference::Dark),
                    ] {
                        if design::dropdown_value(ui, &mut theme, value, label).changed() {
                            ctx.set_theme(value);
                        }
                    }
                });
                right -= w::px(20.0);
                text_at(ui, egui::pos2(right + w::px(6.0), mid), "│", size, c.dim);
                right -= tab_widths.iter().sum::<f32>();
                for (index, (label, width)) in views.iter().zip(&tab_widths).enumerate() {
                    let selected = self.docker_view == (index == 1);
                    let tab = egui::Rect::from_min_size(
                        egui::pos2(right, mid - height / 2.0),
                        Vec2::new(*width, height),
                    );
                    if tui::tab(ui, tab, ("view", index), label, selected, size)
                        .on_hover_text(if index == 0 {
                            "Terminals (⌘1)"
                        } else {
                            "Docker (⌘2)"
                        })
                        .clicked()
                    {
                        self.docker_view = index == 1;
                    }
                    right += width;
                }
            });
    }
    /// `1:terminals(n)` and `2:docker(n)`. Docker shows `…` while pending and
    /// `!` when unavailable, so a missing count never reads as zero.
    fn view_labels(&self) -> [String; 2] {
        let docker = match &self.containers {
            Some(Ok(list)) => list.len().to_string(),
            Some(Err(_)) => "!".into(),
            None => "…".into(),
        };
        [
            format!("1:terminals({})", self.terminals.len()),
            format!("2:docker({docker})"),
        ]
    }
    pub(super) fn workspace_status(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("workspace-status")
            .exact_height(w::px(28.0))
            .frame(Frame::new().fill(d::Colors::new(ctx.style().visuals.dark_mode).footer))
            .show(ctx, |ui| {
                w::style(ui);
                let c = w::colors(ui);
                let rect = ui.max_rect();
                let mid = rect.center().y;
                let size = w::px(11.0);
                w::line(ui, rect, 0.0);
                // tmux-style ends: an `SSH` block on the left, the clock on the right.
                let ssh =
                    egui::Rect::from_min_size(rect.min, Vec2::new(w::px(46.0), rect.height()));
                tui::block(ui, ssh, "SSH", c.green, c.canvas, size);
                let now = chrono::Local::now();
                let clock_text = now.format("%H:%M:%S").to_string();
                let clock_width = tui::text_width(ui, &clock_text, size) + w::px(20.0);
                let clock = egui::Rect::from_min_size(
                    egui::pos2(rect.right() - clock_width, rect.top()),
                    Vec2::new(clock_width, rect.height()),
                );
                tui::block(ui, clock, &clock_text, c.selected, c.selected_text, size);
                let active = "[ssh active]";
                let active_width = tui::text_width(ui, active, size);
                text_at(
                    ui,
                    egui::pos2(clock.left() - w::px(12.0) - active_width, mid),
                    active,
                    size,
                    c.blue,
                );
                // Segments in priority order. When they do not fit, whole
                // segments are dropped from the end instead of cutting one mid-word.
                let mut segments = vec![self.connection.clone()];
                if let Some(m) = &self.metrics {
                    segments.push(format!("up {}", uptime(m.uptime)));
                    segments.push(format!("1m: {:.2}", m.load[0]));
                }
                if let Some(Ok(containers)) = &self.containers {
                    segments.push(format!(
                        "docker: {} {}",
                        containers.len(),
                        if containers.len() == 1 {
                            "container"
                        } else {
                            "containers"
                        }
                    ));
                }
                if let Some((d, _)) = &self.host_details
                    && let Some(n) = &d.network
                {
                    let rate = |r: Option<f64>| {
                        r.map(|r| format!("{}/s", traffic_bytes(r)))
                            .unwrap_or_else(|| "sampling…".into())
                    };
                    segments.push(format!("rx: {} • tx: {}", rate(n.rx_rate), rate(n.tx_rate)));
                }
                const SEPARATOR: &str = "  |  ";
                let left = ssh.right() + w::px(12.0);
                let available = clock.left() - active_width - w::px(36.0) - left;
                let widths: Vec<f32> = segments
                    .iter()
                    .map(|s| tui::text_width(ui, s, size))
                    .collect();
                let shown =
                    fitting_segments(&widths, tui::text_width(ui, SEPARATOR, size), available);
                let status = segments[..shown].join(SEPARATOR);
                d::label(
                    ui,
                    egui::Rect::from_min_max(
                        egui::pos2(left, rect.top()),
                        egui::pos2(left + available.max(0.0), rect.bottom()),
                    ),
                    status,
                    size,
                    d::MONO,
                    c.muted,
                );
                // The clock is the only per-second content; wake on the next second.
                ui.ctx()
                    .request_repaint_after(Duration::from_millis(u64::from(
                        1000 - now.timestamp_subsec_millis().min(999),
                    )));
            });
    }
}

/// Paints one line of monospace text vertically centred on `anchor`.
fn text_at(ui: &egui::Ui, anchor: egui::Pos2, text: &str, size: f32, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), tui::mono(size), color);
    ui.painter().galley(
        egui::pos2(anchor.x, anchor.y - galley.size().y / 2.0),
        galley,
        color,
    );
}

/// How many leading segments fit in `available` when joined by a separator of
/// `separator` width. The first segment is always kept (and may be elided).
fn fitting_segments(widths: &[f32], separator: f32, available: f32) -> usize {
    let mut used = 0.0;
    for (index, width) in widths.iter().enumerate() {
        used += width + if index > 0 { separator } else { 0.0 };
        if used > available {
            return index.max(1).min(widths.len());
        }
    }
    widths.len()
}

#[cfg(test)]
mod tests {
    use super::fitting_segments;
    #[test]
    fn status_segments_drop_whole_items_from_the_end() {
        let widths = [100.0, 40.0, 40.0, 80.0];
        assert_eq!(fitting_segments(&widths, 10.0, 500.0), 4);
        assert_eq!(fitting_segments(&widths, 10.0, 200.0), 3);
        assert_eq!(fitting_segments(&widths, 10.0, 199.0), 2);
        assert_eq!(fitting_segments(&widths, 10.0, 50.0), 1);
        assert_eq!(fitting_segments(&[], 10.0, 50.0), 0);
    }
}
