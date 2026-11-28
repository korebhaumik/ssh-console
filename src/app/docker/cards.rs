//! Reference container cards; presentation never projects away remote values.
use super::*;
use design::docker::{self as d, at};

impl Console {
    pub(super) fn container_card(&mut self, ui: &mut egui::Ui, c: &Container, rect: egui::Rect) {
        ui.push_id(("container-card", &c.id), |ui| {
            let colors = d::colors(ui);
            let origin = rect.min;
            let width = rect.width();
            let inner_width = width - 32.0;
            let response = ui.interact(rect, ui.id().with("card"), egui::Sense::hover());
            d::panel(
                ui,
                rect,
                colors.surface,
                if response.hovered() {
                    colors.card_border.lerp_to_gamma(colors.blue, 0.15)
                } else {
                    colors.card_border
                },
                12.0,
            );
            d::glyph(
                ui,
                at(origin, 16.0, 16.0, 16.0, 22.0),
                Icon::Container,
                16.0,
                if c.running() {
                    colors.blue
                } else {
                    colors.faint
                },
            );
            d::label(
                ui,
                at(origin, 42.0, 16.0, inner_width - 108.0, 22.0),
                &c.name,
                15.0,
                d::SEMIBOLD,
                colors.white,
            )
            .on_hover_text(&c.name);
            d::state_badge(
                ui,
                at(origin, width - 93.0, 17.0, 77.0, 22.0),
                c.running(),
                true,
            );
            let id_rect = at(origin, 16.0, 44.0, 93.0, 16.0);
            let id = d::label(ui, id_rect, c.short_id(), 12.0, d::MONO, colors.muted);
            if ui
                .interact(id_rect, id.id.with("copy"), egui::Sense::click())
                .on_hover_text("Copy container ID")
                .clicked()
            {
                ui.ctx().copy_text(c.id.clone());
            }
            d::label(
                ui,
                at(origin, 111.0, 44.0, 8.0, 16.0),
                "•",
                12.0,
                d::SANS,
                colors.dim,
            );
            d::label(
                ui,
                at(origin, 122.0, 44.0, inner_width - 122.0, 16.0),
                c.category(),
                12.0,
                d::SANS,
                colors.blue,
            );
            let image = at(origin, 16.0, 71.0, inner_width, 30.0);
            image_tag(ui, image, c);
            let stats = at(origin, 16.0, 115.0, inner_width, 112.0);
            d::panel(
                ui,
                stats,
                colors.recessed,
                colors.border.gamma_multiply(0.8),
                12.0,
            );
            let column_width = (inner_width - 44.0) / 2.0;
            let cpu = at(stats.min, 14.0, 14.0, column_width, 84.0);
            let memory = at(stats.min, 30.0 + column_width, 14.0, column_width, 84.0);
            d::glyph(
                ui,
                at(cpu.min, 0.0, 0.0, 12.0, 15.0),
                Icon::Cpu,
                12.0,
                colors.faint,
            );
            d::label(
                ui,
                at(cpu.min, 18.0, 0.0, column_width - 18.0, 15.0),
                "CPU",
                10.0,
                d::MEDIUM,
                colors.muted,
            );
            d::label(
                ui,
                at(cpu.min, 0.0, 21.0, column_width, 28.0),
                c.cpu_label(),
                18.0,
                d::MONO,
                if c.running() {
                    colors.green
                } else {
                    colors.faint
                },
            );
            progress(
                ui,
                at(cpu.min, 0.0, 57.0, column_width, 4.0),
                if c.running() {
                    (c.cpu_pct() / 100.0).clamp(0.04, 1.0)
                } else {
                    0.0
                },
                colors.blue,
            );
            d::label(
                ui,
                at(cpu.min, 0.0, 67.0, column_width, 15.0),
                "live usage",
                10.0,
                d::MONO,
                colors.faint,
            );
            d::glyph(
                ui,
                at(memory.min, 0.0, 0.0, 12.0, 15.0),
                Icon::Memory,
                12.0,
                colors.faint,
            );
            d::label(
                ui,
                at(memory.min, 18.0, 0.0, column_width - 18.0, 15.0),
                "MEMORY",
                10.0,
                d::MEDIUM,
                colors.muted,
            );
            let (used, limit) = memory_labels(c);
            d::label(
                ui,
                at(memory.min, 0.0, 21.0, column_width, 28.0),
                used,
                18.0,
                d::MONO,
                if c.running() {
                    colors.white
                } else {
                    colors.faint
                },
            )
            .on_hover_text(&c.memory);
            let fraction = c
                .memory_parts()
                .filter(|(_, limit)| *limit > 0.0)
                .map(|(used, limit)| (used / limit).clamp(0.0, 1.0) as f32);
            progress(
                ui,
                at(memory.min, 0.0, 57.0, column_width, 4.0),
                fraction.unwrap_or(0.0),
                colors.blue,
            );
            d::label(
                ui,
                at(memory.min, 0.0, 67.0, column_width - 39.0, 15.0),
                limit,
                10.0,
                d::MONO,
                colors.muted,
            )
            .on_hover_text(&c.memory);
            d::label(
                ui,
                at(memory.min, column_width - 37.0, 67.0, 37.0, 15.0),
                fraction
                    .map(|n| format!("{:.1}%", n * 100.0))
                    .unwrap_or("—".into()),
                10.0,
                d::MONO,
                colors.faint,
            );
            d::glyph(
                ui,
                at(origin, 16.0, 241.0, 14.0, 18.0),
                Icon::Clock,
                14.0,
                colors.faint,
            );
            let (status, health) = c
                .status
                .split_once(" (")
                .map(|(s, h)| (s, Some(format!("({h}"))))
                .unwrap_or((&c.status, None));
            let status_width = (inner_width * 0.56).min(202.0);
            let status_text =
                ui.painter()
                    .layout_no_wrap(status.into(), d::font(12.0, d::SANS), colors.muted);
            let status_end = status_text.size().x.min(status_width - 20.0);
            d::label(
                ui,
                at(origin, 36.0, 241.0, status_width - 20.0, 18.0),
                status,
                12.0,
                d::SANS,
                colors.muted,
            )
            .on_hover_text(&c.status);
            if let Some(health) = health {
                d::label(
                    ui,
                    at(
                        origin,
                        40.0 + status_end,
                        241.0,
                        (status_width - status_end - 24.0).max(0.0),
                        18.0,
                    ),
                    health,
                    12.0,
                    d::SANS,
                    if c.status.contains("(healthy)") {
                        colors.green
                    } else {
                        colors.muted
                    },
                )
                .on_hover_text(&c.status);
            }
            let mappings = c.port_mappings();
            let ports = if mappings.is_empty() {
                "No published ports".to_owned()
            } else {
                mappings.join(", ")
            };
            let port_width = (ui
                .painter()
                .layout_no_wrap(ports.clone(), d::font(12.0, d::SANS), colors.faint)
                .size()
                .x
                + 20.0)
                .min(inner_width - status_width - 8.0);
            let port_rect = at(origin, width - 16.0 - port_width, 241.0, port_width, 18.0);
            d::glyph(
                ui,
                at(port_rect.min, 0.0, 0.0, 14.0, 18.0),
                Icon::Plug,
                14.0,
                colors.dim,
            );
            d::label(
                ui,
                at(port_rect.min, 20.0, 0.0, port_rect.width() - 20.0, 18.0),
                ports,
                12.0,
                d::SANS,
                colors.faint,
            )
            .on_hover_text(if c.ports.trim().is_empty() {
                "No published ports"
            } else {
                &c.ports
            });
            if !c.ports.is_empty()
                && ui
                    .interact(port_rect, ui.id().with("copy-ports"), egui::Sense::click())
                    .on_hover_text("Copy port mappings")
                    .clicked()
            {
                ui.ctx().copy_text(c.ports.clone());
            }
            ui.painter().hline(
                rect.left() + 16.0..=rect.right() - 16.0,
                rect.top() + 272.0,
                Stroke::new(1.0_f32, colors.border),
            );
            let actions = at(origin, 16.0, 285.0, inner_width, 30.0);
            if d::button(
                ui,
                at(actions.min, 0.0, 0.0, 69.0, 30.0),
                "logs",
                Some(Icon::Logs),
                "Logs",
                d::Button::Raised,
            )
            .clicked()
            {
                self.select_container(c.clone(), false);
            }
            if d::button(
                ui,
                at(actions.min, 75.0, 0.0, 84.0, 30.0),
                "inspect",
                Some(Icon::Inspect),
                "Inspect",
                d::Button::Raised,
            )
            .clicked()
            {
                self.select_container(c.clone(), true);
            }
            if d::button(
                ui,
                at(actions.min, 165.0, 0.0, 73.0, 30.0),
                "shell",
                Some(Icon::Terminal),
                "Shell",
                d::Button::Selected,
            )
            .on_hover_text("Open an interactive shell in this container")
            .clicked()
            {
                self.new_terminal(Some(c.clone()));
            }
            let more = at(actions.min, actions.width() - 30.0, 0.0, 30.0, 30.0);
            self.reference_container_menu(ui, c, more, d::Button::Raised);
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new(("grid-card", &c.id)), rect);
            });
        });
    }

    pub(super) fn reference_container_menu(
        &mut self,
        ui: &mut egui::Ui,
        c: &Container,
        rect: egui::Rect,
        kind: d::Button,
    ) {
        let busy = self.actions.contains(&c.id);
        ui.add_enabled_ui(!busy, |ui| {
            let response = d::button(
                ui,
                rect,
                ("more", &c.id),
                if busy { None } else { Some(Icon::More) },
                "",
                kind,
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

pub(super) fn image_tag(ui: &mut egui::Ui, rect: egui::Rect, c: &Container) {
    let colors = d::colors(ui);
    let response = ui
        .interact(rect, ui.id().with(("image", &c.id)), egui::Sense::click())
        .on_hover_text(format!("{}\nClick to copy image", c.image));
    d::panel(
        ui,
        rect,
        if ui.visuals().dark_mode {
            Color32::from_rgb(11, 14, 21)
        } else {
            colors.recessed
        },
        colors.border,
        8.0,
    );
    let (repo, tag) = split_image(&c.image);
    let mut job = egui::text::LayoutJob::default();
    job.append(
        repo,
        0.0,
        egui::TextFormat {
            font_id: d::font(11.0, d::MONO),
            color: colors.text,
            ..Default::default()
        },
    );
    job.append(
        tag,
        0.0,
        egui::TextFormat {
            font_id: d::font(11.0, d::MONO),
            color: colors.faint,
            ..Default::default()
        },
    );
    job.wrap.max_width = rect.width() - 38.0;
    job.wrap.max_rows = 1;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        egui::pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        colors.text,
    );
    if response.hovered() {
        d::glyph(
            ui,
            at(rect.min, rect.width() - 24.0, 0.0, 14.0, rect.height()),
            Icon::Copy,
            12.0,
            colors.muted,
        );
    }
    if response.clicked() {
        ui.ctx().copy_text(c.image.clone());
    }
}
pub(super) fn split_image(image: &str) -> (&str, &str) {
    let last_slash = image.rfind('/').map_or(0, |i| i + 1);
    image[last_slash..]
        .rfind(':')
        .map(|i| image.split_at(last_slash + i))
        .unwrap_or((image, ""))
}
fn progress(ui: &egui::Ui, rect: egui::Rect, fraction: f32, color: Color32) {
    let c = d::colors(ui);
    ui.painter().rect_filled(rect, 2.0, c.elevated);
    if fraction > 0.0 {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * fraction, rect.height())),
            2.0,
            color,
        );
    }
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
