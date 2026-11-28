//! Container modal chrome follows the supplied console reference in logical pixels.
use super::*;
use design::{
    console as c,
    docker::{self as d, at},
};
impl Console {
    pub(in crate::app) fn container_window(&mut self, ctx: &egui::Context) {
        let Some(selected) = &self.selected_container else {
            self.backdrop.clear();
            return;
        };
        // Prefer the latest polled record; copy it once per frame because the
        // modal body below needs `&mut self` for actions.
        let container = match &self.containers {
            Some(Ok(containers)) => containers.iter().find(|item| item.id == selected.id),
            _ => None,
        }
        .unwrap_or(selected)
        .clone();
        if !self.backdrop.show(ctx) {
            return;
        }
        let width = (ctx.content_rect().width() - 32.0).min(1140.0);
        let height = (ctx.content_rect().height() * 0.88).min(790.0);
        let colors = c::theme(ctx.style().visuals.dark_mode);
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("container_details_modal"))
            .backdrop_color(Color32::from_black_alpha(191))
            .frame(
                Frame::new()
                    .fill(colors.modal)
                    .stroke(Stroke::new(1.0_f32, colors.border))
                    .corner_radius(6.0)
                    .inner_margin(0.0)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 24],
                        blur: 64,
                        spread: 0,
                        color: Color32::from_black_alpha(if ctx.style().visuals.dark_mode {
                            217
                        } else {
                            40
                        }),
                    }),
            )
            .show(ctx, |ui| {
                let size = Vec2::new(width - 2.0, height - 2.0);
                ui.set_min_size(size);
                ui.set_max_size(size);
                c::style(ui);
                let rect = egui::Rect::from_min_size(ui.cursor().min, size);
                let header = at(rect.min, 0.0, 0.0, rect.width(), 46.0);
                ui.allocate_rect(header, egui::Sense::hover());
                c::surface(ui, header, colors.header);
                let name_width = ui
                    .painter()
                    .layout_no_wrap(container.name.clone(), c::font(14.0), colors.text)
                    .size()
                    .x
                    .min((width * 0.22).min(180.0));
                d::glyph(
                    ui,
                    at(header.min, 16.0, 0.0, 16.0, 46.0),
                    Icon::Terminal,
                    14.0,
                    colors.muted,
                );
                d::label(
                    ui,
                    at(header.min, 40.0, 0.0, name_width, 46.0),
                    &container.name,
                    14.0,
                    c::SEMIBOLD,
                    colors.text,
                )
                .on_hover_text(&container.name);
                let tabs_x = 40.0 + name_width + 40.0;
                c::label(
                    ui,
                    at(header.min, tabs_x - 24.0, 0.0, 12.0, 46.0),
                    "|",
                    14.0,
                    colors.faint,
                );
                if c::button(
                    ui,
                    at(header.min, tabs_x, 10.0, 70.0, 26.0),
                    "logs-tab",
                    Some(Icon::Logs),
                    "Logs",
                    if self.inspect_tab {
                        Kind::Ghost
                    } else {
                        Kind::Selected
                    },
                )
                .clicked()
                {
                    self.inspect_tab = false;
                }
                if c::button(
                    ui,
                    at(header.min, tabs_x + 76.0, 10.0, 88.0, 26.0),
                    "inspect-tab",
                    Some(Icon::Inspect),
                    "Inspect",
                    if self.inspect_tab {
                        Kind::Selected
                    } else {
                        Kind::Ghost
                    },
                )
                .clicked()
                {
                    self.inspect_tab = true;
                }
                let right = header.right() - 16.0;
                if c::button(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(right - 20.0, header.top() + 11.0),
                        Vec2::new(20.0, 24.0),
                    ),
                    "close-modal",
                    Some(Icon::Close),
                    "",
                    Kind::Ghost,
                )
                .on_hover_text("Close (Esc)")
                .clicked()
                {
                    close = true;
                }
                let state = if container.running() {
                    "running"
                } else {
                    "exited"
                };
                c::label(
                    ui,
                    at(header.min, header.width() - 112.0, 0.0, 56.0, 46.0),
                    state,
                    12.0,
                    colors.text,
                );
                ui.painter().circle_filled(
                    egui::pos2(header.right() - 52.0, header.center().y),
                    4.0,
                    if container.running() {
                        colors.green
                    } else {
                        colors.faint
                    },
                );
                let natural_image_width = ui
                    .painter()
                    .layout_no_wrap(container.image.clone(), c::font(12.0), colors.text)
                    .size()
                    .x;
                let image_width = (header.width() - tabs_x - 164.0 - 140.0)
                    .clamp(0.0, 570.0)
                    .min(natural_image_width);
                if image_width > 100.0 {
                    let image = at(
                        header.min,
                        header.width() - 124.0 - image_width,
                        0.0,
                        image_width,
                        46.0,
                    );
                    let (repo, tag) = super::cards::split_image(&container.image);
                    d::suffix_label(ui, image, (repo, tag), 12.0, d::MONO)
                        .on_hover_text(&container.image);
                    if ui
                        .interact(image, ui.id().with("copy-image"), egui::Sense::click())
                        .on_hover_text("Copy image tag")
                        .clicked()
                    {
                        ctx.copy_text(container.image.clone());
                    }
                }
                let footer = at(rect.min, 0.0, rect.height() - 50.0, rect.width(), 50.0);
                let body = egui::Rect::from_min_max(
                    egui::pos2(rect.left(), header.bottom()),
                    egui::pos2(rect.right(), footer.top()),
                );
                c::slot(ui, body, "container-body", |ui| {
                    if self.inspect_tab {
                        c::slot(
                            ui,
                            body.shrink2(Vec2::new(16.0, 8.0)),
                            "inspect-body",
                            |ui| {
                                ui.horizontal(|ui| {
                                    caption(ui, "CONFIGURATION");
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let busy = self.inspecting.contains(&container.id);
                                            if busy && self.inspect.contains_key(&container.id) {
                                                let (rect, _) = ui.allocate_exact_size(
                                                    Vec2::new(108.0, 25.0),
                                                    egui::Sense::hover(),
                                                );
                                                design::loading::status(
                                                    ui,
                                                    rect,
                                                    "Refreshing",
                                                    d::font(11.0, d::MONO),
                                                    colors.blue,
                                                );
                                            } else if ui
                                                .add_enabled_ui(!busy, |ui| {
                                                    design::compact_button(
                                                        ui,
                                                        Icon::Refresh,
                                                        "Refresh",
                                                        Kind::Ghost,
                                                    )
                                                })
                                                .inner
                                                .clicked()
                                            {
                                                self.refresh_inspect(&container.id);
                                            }
                                        },
                                    );
                                });
                                egui::ScrollArea::vertical()
                                    .id_salt(("inspect_scroll", &container.id))
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| match self.inspect.get(&container.id) {
                                        Some(Ok(value)) => super::super::inspect::show(
                                            ui,
                                            value,
                                            &mut self.env_filter,
                                        ),
                                        Some(Err(error)) => design::message(ui, error, true),
                                        None => {
                                            let (rect, _) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 170.0),
                                                egui::Sense::hover(),
                                            );
                                            design::loading::panel(
                                                ui,
                                                rect.shrink(8.0),
                                                "Reading configuration",
                                                "Fetching container details from the host",
                                            );
                                        }
                                    });
                            },
                        );
                    } else if let Some(logs) = &mut self.logs {
                        logs.poll(self.backend.as_ref(), &mut self.log_sequence);
                        if let Some(wait) = logs.next_poll_in() {
                            ui.ctx().request_repaint_after(wait);
                        }
                        logs.ui(ui);
                    }
                });
                ui.allocate_rect(footer, egui::Sense::hover());
                ui.painter().rect_filled(footer, 0.0, colors.modal);
                ui.painter().hline(
                    footer.x_range(),
                    footer.top(),
                    Stroke::new(1.0_f32, colors.border),
                );
                c::label(
                    ui,
                    at(footer.min, 16.0, 0.0, 150.0, 50.0),
                    "Esc to close",
                    11.0,
                    colors.faint,
                );
                if c::button(
                    ui,
                    at(footer.min, footer.width() - 210.0, 10.0, 68.0, 30.0),
                    "done",
                    Some(Icon::Close),
                    "Done",
                    Kind::Default,
                )
                .clicked()
                {
                    close = true;
                }
                if c::button(
                    ui,
                    at(footer.min, footer.width() - 134.0, 10.0, 118.0, 30.0),
                    "open-shell",
                    Some(Icon::Terminal),
                    "Open shell",
                    Kind::Default,
                )
                .clicked()
                {
                    self.new_terminal(Some(container.clone()));
                    close = true;
                }
                #[cfg(test)]
                ui.data_mut(|data| data.insert_temp(egui::Id::new("container-modal-body"), body));
            });
        if close || response.should_close() {
            self.selected_container = None;
            self.logs = None;
            self.backdrop.clear();
        }
    }
}
