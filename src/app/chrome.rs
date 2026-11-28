use super::workspace::traffic_bytes;
use super::*;
use design::{docker as d, workspace as w};
impl Console {
    pub(super) fn workspace_header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("workspace-header")
            .exact_height(w::px(44.0))
            .frame(Frame::new().fill(d::Colors::new(ctx.style().visuals.dark_mode).header))
            .show(ctx, |ui| {
                w::style(ui);
                let c = w::colors(ui);
                let rect = ui.max_rect();
                let p = rect.min;
                let width = rect.width() / w::SCALE;
                w::line(ui, rect, 44.0);
                w::glyph(
                    ui,
                    w::at(p, 20.0, 0.0, 16.0, 44.0),
                    Icon::Terminal,
                    14.0,
                    c.blue,
                );
                w::strong(
                    ui,
                    w::at(p, 44.0, 0.0, 65.0, 44.0),
                    "console",
                    14.0,
                    c.white,
                );
                w::label(ui, w::at(p, 110.0, 0.0, 12.0, 44.0), "|", 12.0, c.dim);
                ui.painter().circle_filled(
                    p + Vec2::new(w::px(133.0), w::px(22.0)),
                    w::px(4.0),
                    c.green,
                );
                if width > 1050.0 {
                    let badge = w::at(p, 151.0, 12.0, 112.0, 21.0);
                    w::panel(ui, badge, c.surface);
                    w::label(
                        ui,
                        badge.shrink2(Vec2::new(w::px(8.0), 0.0)),
                        "SSH-2.0 • secure",
                        10.0,
                        c.green,
                    );
                }
                let x = width - 487.0;
                let host_x = if width > 1050.0 {
                    width / 2.0 - 192.0
                } else {
                    152.0
                };
                let host_width = (x - host_x - 8.0).clamp(0.0, 230.0);
                if host_width >= 70.0 {
                    let host = w::at(p, host_x, 5.0, host_width, 34.0);
                    w::label(ui, host, &self.connection, 12.0, c.text)
                        .on_hover_text(&self.connection);
                    if ui
                        .interact(host, ui.id().with("copy-host"), egui::Sense::click())
                        .on_hover_text("Copy SSH address")
                        .clicked()
                    {
                        ctx.copy_text(self.connection.clone());
                    }
                    if width > 1050.0 && !self.form.label.is_empty() {
                        let name_width = ui
                            .painter()
                            .layout_no_wrap(self.connection.clone(), w::font(12.0), c.text)
                            .size()
                            .x
                            / w::SCALE;
                        let label_x = host_x + name_width.min(host_width) + 8.0;
                        w::label(
                            ui,
                            w::at(p, label_x, 5.0, (x - label_x - 8.0).clamp(0.0, 100.0), 34.0),
                            &self.form.label,
                            10.0,
                            c.faint,
                        );
                    }
                }
                if w::button(
                    ui,
                    w::at(p, x, 9.0, 122.0, 26.0),
                    "terminals",
                    Some(Icon::Terminal),
                    &format!("Terminals {}", self.terminals.len()),
                    if self.docker_view {
                        Kind::Ghost
                    } else {
                        Kind::Selected
                    },
                )
                .clicked()
                {
                    self.docker_view = false;
                }
                // "—" means pending; an unavailable Docker shows no count at all.
                let label = match &self.containers {
                    Some(Ok(list)) => format!("Docker {}", list.len()),
                    Some(Err(_)) => "Docker".into(),
                    None => "Docker —".into(),
                };
                if w::button(
                    ui,
                    w::at(p, x + 130.0, 9.0, 100.0, 26.0),
                    "docker",
                    Some(Icon::Container),
                    &label,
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
                let appearance = w::button(
                    ui,
                    w::at(p, x + 238.0, 9.0, 116.0, 26.0),
                    "appearance",
                    Some(Icon::Sliders),
                    "Appearance",
                    Kind::Default,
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
                if w::button(
                    ui,
                    w::at(p, x + 362.0, 9.0, 108.0, 26.0),
                    "disconnect",
                    Some(Icon::Close),
                    "Disconnect",
                    Kind::Ghost,
                )
                .clicked()
                {
                    self.disconnect();
                }
            });
    }
    pub(super) fn workspace_status(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("workspace-status")
            .exact_height(w::px(28.0))
            .frame(Frame::new().fill(d::Colors::new(ctx.style().visuals.dark_mode).footer))
            .show(ctx, |ui| {
                w::style(ui);
                let c = w::colors(ui);
                let rect = ui.max_rect();
                let p = rect.min;
                let width = rect.width() / w::SCALE;
                w::line(ui, rect, 0.0);
                ui.painter().circle_filled(
                    p + Vec2::new(w::px(19.0), w::px(14.0)),
                    w::px(3.0),
                    c.green,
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
                let measure = |text: &str| {
                    ui.painter()
                        .layout_no_wrap(text.to_owned(), w::font(11.0), c.muted)
                        .size()
                        .x
                };
                let available = w::px(width - 230.0);
                let widths: Vec<f32> = segments.iter().map(|s| measure(s)).collect();
                let shown = fitting_segments(&widths, measure(SEPARATOR), available);
                let status = segments[..shown].join(SEPARATOR);
                w::label(
                    ui,
                    w::at(p, 28.0, 0.0, width - 230.0, 28.0),
                    status,
                    11.0,
                    c.muted,
                );
                w::label(
                    ui,
                    w::at(p, width - 160.0, 0.0, 88.0, 28.0),
                    "[ssh active]",
                    11.0,
                    c.blue,
                );
                let now = chrono::Local::now();
                w::label(
                    ui,
                    w::at(p, width - 70.0, 0.0, 60.0, 28.0),
                    now.format("%H:%M:%S").to_string(),
                    11.0,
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
