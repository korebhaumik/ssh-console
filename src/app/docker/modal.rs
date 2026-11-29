//! Container modal chrome follows the supplied console reference in logical pixels.
use super::*;
use design::{
    console as c,
    docker::{self as d, at},
    tui,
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
                    .stroke(Stroke::new(
                        1.0_f32,
                        d::Colors::new(ctx.style().visuals.dark_mode).selected_border,
                    ))
                    .corner_radius(0.0)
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
                // `● name  repo:tag · id` │ logs inspect │ open shell  [esc] close
                let mid = header.center().y;
                let dot = if container.running() {
                    colors.green
                } else {
                    colors.faint
                };
                let close_width = tui::button_width(ui, Some("esc"), "close", 12.0);
                let shell_width = tui::button_width(ui, None, "open shell", 12.0);
                let actions_left = header.right() - 16.0 - close_width - 6.0 - shell_width;
                let tabs_width =
                    tui::text_width(ui, "logs", 12.0) + tui::text_width(ui, "inspect", 12.0) + 36.0;
                let name_room = (actions_left - 24.0 - tabs_width - 40.0).max(80.0);
                let name_width = tui::parts(
                    ui,
                    header.left() + 16.0,
                    mid,
                    &[("● ", dot), (&container.name, colors.text)],
                    tui::bold(14.0),
                    header.with_max_x(header.left() + 16.0 + name_room),
                );
                ui.interact(
                    at(header.min, 16.0, 0.0, name_width, 46.0),
                    ui.id().with("modal-name"),
                    egui::Sense::hover(),
                )
                .on_hover_text(&container.name);
                let (repo, tag) = super::cards::split_image(&container.image);
                let meta_left = header.left() + 16.0 + name_width + 12.0;
                let meta_right = actions_left - tabs_width - 24.0;
                if meta_right - meta_left > 80.0 {
                    let meta = egui::Rect::from_min_max(
                        egui::pos2(meta_left, header.top()),
                        egui::pos2(meta_right, header.bottom()),
                    );
                    let id = format!(" · {}", container.short_id());
                    tui::parts(
                        ui,
                        meta_left,
                        mid,
                        &[
                            (repo, colors.muted),
                            (tag, colors.faint),
                            (&id, colors.faint),
                        ],
                        tui::mono(12.0),
                        meta,
                    );
                    if ui
                        .interact(meta, ui.id().with("copy-image"), egui::Sense::click())
                        .on_hover_text(format!("{}\nClick to copy image", container.image))
                        .clicked()
                    {
                        ctx.copy_text(container.image.clone());
                    }
                }
                let mut x = actions_left - tabs_width - 12.0;
                for (label, inspect) in [("logs", false), ("inspect", true)] {
                    let w = tui::text_width(ui, label, 12.0) + 16.0;
                    if tui::tab(
                        ui,
                        egui::Rect::from_min_size(egui::pos2(x, mid - 12.0), Vec2::new(w, 24.0)),
                        (label, "tab"),
                        label,
                        self.inspect_tab == inspect,
                        12.0,
                    )
                    .clicked()
                    {
                        self.inspect_tab = inspect;
                    }
                    x += w + 4.0;
                }
                if tui::button(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(actions_left, mid - 13.0),
                        Vec2::new(shell_width, 26.0),
                    ),
                    "open-shell",
                    None,
                    "open shell",
                    tui::Tone::Accent,
                    12.0,
                )
                .on_hover_text("Open an interactive shell in this container")
                .clicked()
                {
                    self.new_terminal(Some(container.clone()));
                    close = true;
                }
                if tui::button(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(actions_left + shell_width + 6.0, mid - 13.0),
                        Vec2::new(close_width, 26.0),
                    ),
                    "close-modal",
                    Some("esc"),
                    "close",
                    tui::Tone::Plain,
                    12.0,
                )
                .on_hover_text("Close (Esc)")
                .clicked()
                {
                    close = true;
                }
                let footer = at(rect.min, 0.0, rect.height() - 28.0, rect.width(), 28.0);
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
                // A `less`-style status line: mode block, context, position block.
                ui.painter().rect_filled(footer, 0.0, colors.modal);
                ui.painter().hline(
                    footer.x_range(),
                    footer.top(),
                    Stroke::new(1.0_f32, colors.border),
                );
                let (mode, position) = match (&self.logs, self.inspect_tab) {
                    (Some(logs), false) => logs.status_line(),
                    _ => ("INSPECT", String::new()),
                };
                let mode_text = format!("-- {mode} --");
                let mode_width = tui::text_width(ui, &mode_text, 11.0) + 20.0;
                let mode_fill = match mode {
                    "FOLLOW" | "LIVE" => colors.green,
                    _ => colors.faint,
                };
                tui::block(
                    ui,
                    at(footer.min, 0.0, 0.0, mode_width, 28.0),
                    &mode_text,
                    mode_fill,
                    colors.modal,
                    11.0,
                );
                let hint = if self.inspect_tab {
                    "container configuration · docker inspect"
                } else {
                    "newest first · [/] search"
                };
                tui::text(
                    ui,
                    at(
                        footer.min,
                        mode_width + 12.0,
                        0.0,
                        footer.width() - mode_width - 140.0,
                        28.0,
                    ),
                    hint,
                    tui::mono(11.0),
                    colors.faint,
                    false,
                );
                if !position.is_empty() {
                    let width = tui::text_width(ui, &position, 11.0) + 20.0;
                    tui::block(
                        ui,
                        at(footer.min, footer.width() - width, 0.0, width, 28.0),
                        &position,
                        d::Colors::new(ui.visuals().dark_mode).selected,
                        d::Colors::new(ui.visuals().dark_mode).selected_text,
                        11.0,
                    );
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
