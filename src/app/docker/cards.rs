//! Reference container cards; presentation never projects away remote values.
use super::*;
use design::docker::{self as d, at};
use design::tui;

/// Height of a grid card, including the half of its border title above the frame.
pub(in crate::app) const CARD_HEIGHT: f32 = 232.0;

impl Console {
    /// A titled frame (`● name ─── running`) holding aligned key/value rows, cell
    /// meters and bracketed actions.
    pub(super) fn container_card(&mut self, ui: &mut egui::Ui, c: &Container, rect: egui::Rect) {
        ui.push_id(("container-card", &c.id), |ui| {
            let colors = d::colors(ui);
            let origin = rect.min;
            let width = rect.width();
            let frame = at(origin, 0.0, 9.0, width, CARD_HEIGHT - 9.0);
            let response = ui.interact(frame, ui.id().with("card"), egui::Sense::hover());
            tui::frame(
                ui,
                frame,
                colors.surface,
                if response.hovered() {
                    colors.selected_border
                } else {
                    colors.card_border
                },
            );
            let running = c.running();
            let dot = if running { colors.green } else { colors.faint };
            let state = if running { "running" } else { "exited" };
            let health = c.status.contains("(healthy)").then_some(" · healthy");
            let state_parts: Vec<tui::Part<'_>> = std::iter::once((state, dot))
                .chain(health.map(|h| (h, colors.green)))
                .collect();
            let state_rect = tui::title(
                ui,
                frame,
                tui::Edge::Right,
                10.0,
                &state_parts,
                tui::mono(12.0),
                colors.canvas,
            );
            let name_room = (state_rect.left() - frame.left() - 30.0).max(40.0);
            let name = elide(ui, &c.name, tui::bold(14.0), name_room - 20.0);
            tui::title(
                ui,
                frame,
                tui::Edge::Left,
                10.0,
                &[("● ", dot), (&name, colors.white)],
                tui::bold(14.0),
                colors.canvas,
            );
            // Key/value rows with a fixed key column, like `docker inspect` output.
            let key_x = 16.0;
            let value_x = 72.0;
            let value_w = width - value_x - 16.0;
            let rows = ["id", "image", "cpu", "mem", "up", "ports"];
            let row_y = |i: usize| 30.0 + i as f32 * 22.0;
            for (i, key) in rows.iter().enumerate() {
                tui::text(
                    ui,
                    at(origin, key_x, row_y(i), 52.0, 20.0),
                    key,
                    tui::mono(12.0),
                    colors.faint,
                    false,
                );
            }
            let id_rect = at(origin, value_x, row_y(0), value_w, 20.0);
            tui::text(
                ui,
                id_rect,
                c.short_id(),
                tui::mono(12.0),
                colors.muted,
                false,
            );
            if ui
                .interact(id_rect, ui.id().with("copy-id"), egui::Sense::click())
                .on_hover_text("Copy container ID")
                .clicked()
            {
                ui.ctx().copy_text(c.id.clone());
            }
            let image_rect = at(origin, value_x, row_y(1), value_w, 20.0);
            let (repo, tag) = split_image(&c.image);
            tui::parts(
                ui,
                image_rect.left(),
                image_rect.center().y,
                &[(repo, colors.text), (tag, colors.faint)],
                tui::mono(12.0),
                image_rect,
            );
            if ui
                .interact(image_rect, ui.id().with("copy-image"), egui::Sense::click())
                .on_hover_text(format!("{}\nClick to copy image", c.image))
                .clicked()
            {
                ui.ctx().copy_text(c.image.clone());
            }
            let meter_w = (value_w - 150.0).clamp(48.0, 160.0);
            let cpu_y = row_y(2);
            tui::meter(
                ui,
                at(origin, value_x, cpu_y + 6.0, meter_w, 8.0),
                if running {
                    f64::from(c.cpu_pct()) / 100.0
                } else {
                    0.0
                },
                colors.green,
            );
            tui::text(
                ui,
                at(
                    origin,
                    value_x + meter_w + 10.0,
                    cpu_y,
                    value_w - meter_w - 10.0,
                    20.0,
                ),
                &c.cpu_label(),
                tui::mono(12.0),
                if running { colors.white } else { colors.faint },
                false,
            );
            let mem_y = row_y(3);
            let fraction = c
                .memory_parts()
                .filter(|(_, limit)| *limit > 0.0)
                .map(|(used, limit)| used / limit);
            tui::meter(
                ui,
                at(origin, value_x, mem_y + 6.0, meter_w, 8.0),
                fraction.unwrap_or(0.0),
                colors.blue,
            );
            let (used, limit) = memory_labels(c);
            let limit = limit.strip_prefix("of ").unwrap_or(&limit).to_owned();
            let mem_rect = at(
                origin,
                value_x + meter_w + 10.0,
                mem_y,
                value_w - meter_w - 10.0,
                20.0,
            );
            tui::parts(
                ui,
                mem_rect.left(),
                mem_rect.center().y,
                &[
                    (&used, if running { colors.white } else { colors.faint }),
                    (" / ", colors.dim),
                    (&limit, colors.faint),
                ],
                tui::mono(12.0),
                mem_rect,
            );
            ui.interact(mem_rect, ui.id().with("mem"), egui::Sense::hover())
                .on_hover_text(&c.memory);
            let status = c
                .status
                .split_once(" (")
                .map_or(c.status.as_str(), |(s, _)| s);
            tui::text(
                ui,
                at(origin, value_x, row_y(4), value_w, 20.0),
                status,
                tui::mono(12.0),
                colors.muted,
                false,
            )
            .on_hover_text(&c.status);
            let mappings = c.port_mappings();
            let ports = if mappings.is_empty() {
                "—".to_owned()
            } else {
                mappings.join(", ")
            };
            let ports_rect = at(origin, value_x, row_y(5), value_w, 20.0);
            tui::text(
                ui,
                ports_rect,
                &ports,
                tui::mono(12.0),
                colors.selected_text,
                false,
            );
            if !c.ports.is_empty()
                && ui
                    .interact(ports_rect, ui.id().with("copy-ports"), egui::Sense::click())
                    .on_hover_text(format!("{}\nClick to copy port mappings", c.ports))
                    .clicked()
            {
                ui.ctx().copy_text(c.ports.clone());
            }
            dashed(ui, at(origin, 16.0, 176.0, width - 32.0, 1.0));
            let actions_y = 188.0;
            let height = 28.0;
            let mut x = 16.0;
            for (label, tone, action) in [
                ("logs", tui::Tone::Plain, 0),
                ("inspect", tui::Tone::Plain, 1),
                ("shell", tui::Tone::Accent, 2),
            ] {
                let w = tui::button_width(ui, None, label, 12.0);
                let clicked = tui::button(
                    ui,
                    at(origin, x, actions_y, w, height),
                    label,
                    None,
                    label,
                    tone,
                    12.0,
                )
                .on_hover_text(match action {
                    0 => "Show logs",
                    1 => "Inspect configuration",
                    _ => "Open an interactive shell in this container",
                })
                .clicked();
                if clicked {
                    match action {
                        0 => self.select_container(c.clone(), false),
                        1 => self.select_container(c.clone(), true),
                        _ => self.new_terminal(Some(c.clone())),
                    }
                }
                x += w + 6.0;
            }
            let more = at(origin, width - 16.0 - 34.0, actions_y, 34.0, height);
            self.reference_container_menu(ui, c, more);
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new(("grid-card", &c.id)), rect);
            });
        });
    }

    /// The `···` actions menu shared by cards and list rows. Shows the prompt
    /// cursor while an action for this container is running.
    pub(super) fn reference_container_menu(
        &mut self,
        ui: &mut egui::Ui,
        c: &Container,
        rect: egui::Rect,
    ) {
        let busy = self.actions.contains(&c.id);
        ui.add_enabled_ui(!busy, |ui| {
            let response = tui::button(
                ui,
                rect,
                ("more", &c.id),
                None,
                if busy { "" } else { "···" },
                tui::Tone::Plain,
                12.0,
            )
            .on_hover_text("Container actions")
            .on_disabled_hover_text("Working…");
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, !busy, "Container actions")
            });
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new(("list-menu", &c.id)), response.rect)
            });
            egui::Popup::menu(&response).show(|ui| self.container_menu_contents(ui, c));
        });
        if busy {
            design::loading::indicator(ui, rect.shrink(6.0), d::colors(ui).blue);
        }
    }
}

/// `text` shortened with `…` to fit `width` at `font`.
fn elide(ui: &egui::Ui, text: &str, font: egui::FontId, width: f32) -> String {
    let fits = |t: &str| {
        ui.painter()
            .layout_no_wrap(t.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>() + "…";
        if fits(&candidate) {
            return candidate;
        }
    }
    "…".into()
}

/// A dashed horizontal rule across `rect`.
pub(super) fn dashed(ui: &egui::Ui, rect: egui::Rect) {
    let color = d::colors(ui).border;
    let mut x = rect.left();
    while x < rect.right() {
        ui.painter().hline(
            x..=(x + 4.0).min(rect.right()),
            rect.top(),
            Stroke::new(1.0_f32, color),
        );
        x += 7.0;
    }
}
pub(super) fn split_image(image: &str) -> (&str, &str) {
    let last_slash = image.rfind('/').map_or(0, |i| i + 1);
    image[last_slash..]
        .rfind(':')
        .map(|i| image.split_at(last_slash + i))
        .unwrap_or((image, ""))
}
/// Used and limit memory, formatted like host telemetry ("84.0 MiB"). Docker's
/// own text is kept when it cannot be parsed.
pub(super) fn memory_labels(c: &Container) -> (String, String) {
    if let Some((used, limit)) = c.memory_parts() {
        return (bytes(used), format!("of {}", bytes(limit)));
    }
    match c.memory.split_once('/') {
        Some((used, limit)) => (
            used.trim().replace(' ', ""),
            format!("of {}", limit.trim().replace(' ', "")),
        ),
        None => (
            if c.memory.is_empty() {
                "—".into()
            } else {
                c.memory.clone()
            },
            "Not reported".into(),
        ),
    }
}
