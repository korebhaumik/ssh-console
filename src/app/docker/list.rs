//! Reference list cards, with responsive metadata and real container actions.
use super::*;
use design::docker::{self as d, at};
/// Logs (69) + Inspect (83) + Shell (80) with 6px gaps, matching grid cards.
const ACTIONS_WIDTH: f32 = 244.0;
impl Console {
    pub(super) fn container_list(&mut self, ui: &mut egui::Ui, containers: &[&Container]) {
        let width = ui.available_width();
        let compact = width < 992.0;
        let colors = d::colors(ui);
        for c in containers {
            ui.push_id(("list-row", &c.id), |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(width, if compact { 100.0 } else { 64.0 }),
                    egui::Sense::click(),
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        true,
                        format!(
                            "{}: {}. Right-click for container actions",
                            c.name, c.status
                        ),
                    )
                });
                // Off-screen rows keep their height and accessible label only.
                if !ui.is_rect_visible(rect) {
                    return;
                }
                d::panel(
                    ui,
                    rect,
                    colors.surface,
                    if response.hovered() {
                        colors.card_border.lerp_to_gamma(colors.blue, 0.12)
                    } else {
                        colors.card_border
                    },
                    12.0,
                );
                response.context_menu(|ui| self.container_menu_contents(ui, c));
                // Columns: CPU, memory, status, ports (wide rows only; otherwise in
                // the status tooltip), then actions with the same icons as cards.
                let cpu_width = if compact { 64.0 } else { 80.0 };
                let gap = if compact { 16.0 } else { 24.0 };
                let status_width = if compact { 100.0 } else { 140.0 };
                let ports_width = if !compact && width >= 1180.0 {
                    120.0
                } else {
                    0.0
                };
                let resource_width = cpu_width
                    + gap
                    + 144.0
                    + gap
                    + status_width
                    + gap
                    + if ports_width > 0.0 {
                        ports_width + gap
                    } else {
                        0.0
                    }
                    + ACTIONS_WIDTH;
                let resource_x = if compact {
                    16.0
                } else {
                    width - 16.0 - resource_width
                };
                let identity_width = if compact {
                    width - 76.0
                } else {
                    resource_x - 70.0
                };
                let identity = at(rect.min, 44.0, 12.0, identity_width, 40.0);
                d::glyph(
                    ui,
                    at(
                        rect.min,
                        16.0,
                        13.0,
                        16.0,
                        if compact { 24.0 } else { 38.0 },
                    ),
                    Icon::Container,
                    16.0,
                    if c.running() {
                        colors.blue
                    } else {
                        colors.faint
                    },
                );
                let name_width = ui
                    .painter()
                    .layout_no_wrap(c.name.clone(), d::font(14.0, d::SEMIBOLD), colors.white)
                    .size()
                    .x
                    .min((identity_width - 180.0).max(80.0));
                d::label(
                    ui,
                    at(identity.min, 0.0, 0.0, name_width, 20.0),
                    &c.name,
                    14.0,
                    d::SEMIBOLD,
                    colors.white,
                )
                .on_hover_text(&c.name);
                let id_rect = at(identity.min, name_width + 8.0, 0.0, 88.0, 20.0);
                d::label(ui, id_rect, c.short_id(), 12.0, d::MONO, colors.muted);
                if ui
                    .interact(id_rect, ui.id().with("copy-id"), egui::Sense::click())
                    .on_hover_text("Copy container ID")
                    .clicked()
                {
                    ui.ctx().copy_text(c.id.clone());
                }
                d::state_badge(
                    ui,
                    at(
                        identity.min,
                        name_width + 104.0,
                        1.0,
                        if c.running() { 57.0 } else { 48.0 },
                        20.0,
                    ),
                    c.running(),
                    false,
                );
                let (repo, tag) = super::cards::split_image(&c.image);
                d::suffix_label(
                    ui,
                    at(identity.min, 0.0, 24.0, identity_width, 16.0),
                    (repo, tag),
                    12.0,
                    d::MONO,
                )
                .on_hover_text(format!(
                    "{}\n{}\n{}",
                    c.image,
                    c.status,
                    if c.ports.is_empty() {
                        "No published ports"
                    } else {
                        &c.ports
                    }
                ));
                if response.double_clicked() {
                    self.select_container((*c).clone(), true);
                }
                let y = if compact { 56.0 } else { 16.0 };
                let resources = at(rect.min, resource_x, y, resource_width, 32.0);
                d::label(
                    ui,
                    at(resources.min, 0.0, 0.0, cpu_width, 15.0),
                    "CPU",
                    10.0,
                    d::SANS,
                    colors.faint,
                );
                d::label(
                    ui,
                    at(resources.min, 0.0, 15.0, cpu_width, 17.0),
                    c.cpu_label(),
                    12.0,
                    d::MONO,
                    if c.running() {
                        colors.green
                    } else {
                        colors.faint
                    },
                );
                let memory_x = cpu_width + gap;
                d::label(
                    ui,
                    at(resources.min, memory_x, 0.0, 144.0, 15.0),
                    "MEMORY",
                    10.0,
                    d::SANS,
                    colors.faint,
                );
                let (used, limit) = super::cards::memory_labels(c);
                let suffix = format!(" / {}", limit.strip_prefix("of ").unwrap_or(&limit));
                d::suffix_label(
                    ui,
                    at(resources.min, memory_x, 15.0, 144.0, 17.0),
                    (&used, &suffix),
                    12.0,
                    d::MONO,
                )
                .on_hover_text(&c.memory);
                let status_x = memory_x + 144.0 + gap;
                d::label(
                    ui,
                    at(resources.min, status_x, 0.0, status_width, 15.0),
                    "STATUS",
                    10.0,
                    d::SANS,
                    colors.faint,
                );
                d::label(
                    ui,
                    at(resources.min, status_x, 15.0, status_width, 17.0),
                    c.status
                        .split_once(" (")
                        .map_or(c.status.as_str(), |(status, _)| status),
                    12.0,
                    d::SANS,
                    colors.text,
                )
                .on_hover_text(format!(
                    "{}\n{}",
                    c.status,
                    if c.ports.is_empty() {
                        "No published ports"
                    } else {
                        &c.ports
                    }
                ));
                let mut actions_x = status_x + status_width + gap;
                if ports_width > 0.0 {
                    let mappings = c.port_mappings();
                    d::label(
                        ui,
                        at(resources.min, actions_x, 0.0, ports_width, 15.0),
                        "PORTS",
                        10.0,
                        d::SANS,
                        colors.faint,
                    );
                    d::label(
                        ui,
                        at(resources.min, actions_x, 15.0, ports_width, 17.0),
                        match mappings.as_slice() {
                            [] => "—".to_owned(),
                            [one] => one.clone(),
                            [first, rest @ ..] => format!("{first} +{}", rest.len()),
                        },
                        12.0,
                        d::MONO,
                        colors.text,
                    )
                    .on_hover_text(if mappings.is_empty() {
                        "No published ports".to_owned()
                    } else {
                        mappings.join("\n")
                    });
                    actions_x += ports_width + gap;
                }
                let actions = at(
                    resources.min,
                    actions_x,
                    if compact { 1.0 } else { 3.0 },
                    ACTIONS_WIDTH,
                    26.0,
                );
                let logs = d::button(
                    ui,
                    at(actions.min, 0.0, 0.0, 69.0, 26.0),
                    "logs",
                    Some(Icon::Logs),
                    "Logs",
                    d::Button::Raised,
                );
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(egui::Id::new(("list-logs", &c.id)), logs.rect);
                    data.insert_temp(egui::Id::new(("list-actions", &c.id)), actions);
                });
                if logs.clicked() {
                    self.select_container((*c).clone(), false);
                }
                if d::button(
                    ui,
                    at(actions.min, 75.0, 0.0, 83.0, 26.0),
                    "inspect",
                    Some(Icon::Inspect),
                    "Inspect",
                    d::Button::Raised,
                )
                .clicked()
                {
                    self.select_container((*c).clone(), true);
                }
                if d::button(
                    ui,
                    at(actions.min, 164.0, 0.0, 80.0, 26.0),
                    "shell",
                    Some(Icon::Terminal),
                    "Shell",
                    d::Button::Selected,
                )
                .clicked()
                {
                    self.new_terminal(Some((*c).clone()));
                }
                // Reserve the overflow hit target even while its glyph is hidden,
                // so the first pointer click and keyboard focus both work.
                let more = at(
                    rect.min,
                    if compact {
                        width - 42.0
                    } else {
                        resource_x - 38.0
                    },
                    17.0,
                    26.0,
                    26.0,
                );
                let reveal = response.hovered()
                    || response.has_focus()
                    || ui.rect_contains_pointer(more)
                    || egui::Popup::is_id_open(
                        ui.ctx(),
                        ui.id().with(("more", &c.id)).with("popup"),
                    );
                self.reference_container_menu(
                    ui,
                    c,
                    more,
                    if reveal {
                        d::Button::Ghost
                    } else {
                        d::Button::Reveal
                    },
                );
            });
            ui.add_space(10.0);
        }
    }

    pub(super) fn container_menu_contents(&mut self, ui: &mut egui::Ui, c: &Container) {
        caption(ui, "CONTAINER ACTIONS");
        if design::button(ui, Icon::Refresh, "Restart container", Kind::Ghost).clicked() {
            self.action(&c.id, "restart");
            ui.close();
        }
        if design::button(ui, Icon::Stop, "Stop container", Kind::Danger).clicked() {
            self.action(&c.id, "stop");
            ui.close();
        }
        ui.separator();
        design::copy_button(ui, "Copy container ID", &c.id);
    }
}
