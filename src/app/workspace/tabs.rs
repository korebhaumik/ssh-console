//! tmux-style window list cut into the terminal frame's top border:
//! `0:title  1:title [+]` on the left, pane tools on the right.
use super::*;
use design::tui;

/// Height of the border strip in reference pixels; the frame line runs through its middle.
pub(super) const STRIP: f32 = 22.0;

impl Console {
    pub(super) fn terminal_tabs(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let size = w::px(12.0);
        let height = w::px(STRIP - 2.0);
        let tools = self.pane_tools(ui, rect);
        let mut close = None;
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("tabs")
                .max_rect(Rect::from_min_max(
                    rect.min + Vec2::new(w::px(10.0), 0.0),
                    egui::pos2(tools - w::px(12.0), rect.bottom()),
                )),
            |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("tabs-scroll")
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        let origin = ui.cursor().min;
                        let top = origin.y + (rect.height() - height) / 2.0;
                        let mut x = origin.x;
                        let mask = |ui: &egui::Ui, left: f32, width: f32| {
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    egui::pos2(left, top),
                                    Vec2::new(width, height),
                                ),
                                0.0,
                                c.canvas,
                            );
                        };
                        for (index, t) in self.terminals.iter_mut().enumerate() {
                            let label = format!("{index}:{}", t.title);
                            let tab_width = (tui::text_width(ui, &label, size) + w::px(14.0))
                                .clamp(w::px(72.0), w::px(240.0));
                            let close_width = w::px(18.0);
                            mask(ui, x - w::px(4.0), tab_width + close_width + w::px(8.0));
                            let tab = Rect::from_min_size(
                                egui::pos2(x, top),
                                Vec2::new(tab_width, height),
                            );
                            let active = self.active == Some(t.id);
                            if self.rename == Some(t.id) {
                                let edit = ui.put(
                                    tab,
                                    design::field(ui, &mut self.rename_text, "Session name")
                                        .font(w::font(12.0))
                                        .id(egui::Id::new(("rename", t.id))),
                                );
                                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                    self.rename = None;
                                } else if edit.lost_focus()
                                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    if !self.rename_text.trim().is_empty() {
                                        t.title = self.rename_text.trim().into();
                                    }
                                    self.rename = None;
                                }
                            } else {
                                let r = tui::tab(ui, tab, ("tab", t.id), &label, active, size)
                                    .on_hover_text(if t.container.is_some() {
                                        "Container shell · double-click to rename"
                                    } else {
                                        "Host shell · double-click to rename"
                                    });
                                if r.clicked() {
                                    if self.secondary_focused
                                        && self.layout != Layout::Single
                                        && self.active != Some(t.id)
                                    {
                                        self.secondary = Some(t.id);
                                    } else {
                                        self.active = Some(t.id);
                                    }
                                    if !r.double_clicked() {
                                        t.focus();
                                    }
                                }
                                if r.double_clicked() {
                                    self.rename = Some(t.id);
                                    self.rename_text = t.title.clone();
                                    ui.memory_mut(|m| {
                                        m.request_focus(egui::Id::new(("rename", t.id)))
                                    });
                                }
                            }
                            let close_rect = Rect::from_min_size(
                                egui::pos2(tab.right() + w::px(2.0), top),
                                Vec2::new(close_width, height),
                            );
                            if tui::tab(ui, close_rect, ("close", t.id), "×", false, size)
                                .on_hover_text(format!("Close {} · ⌘W", t.title))
                                .clicked()
                            {
                                close = Some(t.id);
                            }
                            x = close_rect.right() + w::px(8.0);
                        }
                        let new_width = tui::text_width(ui, "[+]", size) + w::px(8.0);
                        mask(ui, x - w::px(4.0), new_width + w::px(8.0));
                        if tui::tab(
                            ui,
                            Rect::from_min_size(egui::pos2(x, top), Vec2::new(new_width, height)),
                            "new",
                            "[+]",
                            false,
                            size,
                        )
                        .on_hover_text("New terminal · ⌘T")
                        .clicked()
                        {
                            self.new_terminal(None);
                        }
                        ui.allocate_rect(
                            Rect::from_min_max(
                                origin,
                                egui::pos2(x + new_width, origin.y + rect.height()),
                            ),
                            egui::Sense::hover(),
                        );
                    });
            },
        );
        if let Some(id) = close {
            self.close_terminal(id);
        }
    }

    /// Layout toggles, the telemetry toggle and `[^L] clear`, right-aligned on
    /// the border. Returns the left edge of the tools so tabs stop before them.
    fn pane_tools(&mut self, ui: &mut egui::Ui, rect: Rect) -> f32 {
        let c = w::colors(ui);
        let size = w::px(12.0);
        let height = w::px(STRIP - 2.0);
        let top = rect.top() + (rect.height() - height) / 2.0;
        let clear_width = tui::button_width(ui, Some("^L"), "clear", size);
        let cell = w::px(24.0);
        let total = cell * 4.0 + w::px(6.0) + clear_width;
        let left = rect.right() - w::px(10.0) - total;
        ui.painter().rect_filled(
            Rect::from_min_size(
                egui::pos2(left - w::px(6.0), top),
                Vec2::new(total + w::px(12.0), height),
            ),
            0.0,
            c.canvas,
        );
        let mut x = left;
        for (icon, layout, tip) in [
            (Icon::Single, Some(Layout::Single), "Single pane"),
            (
                Icon::Columns,
                Some(Layout::Columns),
                "Split side-by-side · ⌘D",
            ),
            (Icon::Rows, Some(Layout::Rows), "Split stacked · ⇧⌘D"),
            (Icon::Chart, None, "Show or hide host telemetry"),
        ] {
            let cell_rect =
                Rect::from_min_size(egui::pos2(x, top), Vec2::new(cell - w::px(2.0), height));
            let selected = layout.is_some_and(|l| l == self.layout);
            let response = ui
                .interact(
                    cell_rect,
                    ui.id().with(("pane-tool", tip)),
                    egui::Sense::click(),
                )
                .on_hover_text(tip);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, tip)
            });
            let (fill, color) = if selected {
                tui::inverse(ui)
            } else if response.hovered() || response.has_focus() {
                (c.elevated, c.text)
            } else {
                (Color32::TRANSPARENT, c.muted)
            };
            ui.painter().rect_filled(cell_rect, 0.0, fill);
            #[cfg(test)]
            if layout.is_none() {
                ui.data_mut(|d| d.insert_temp(egui::Id::new("pane-telemetry-toggle"), cell_rect));
            }
            w::glyph(ui, cell_rect, icon, 12.0, color);
            if response.clicked() {
                match layout {
                    Some(layout) => self.set_layout(layout),
                    None if ui.ctx().content_rect().width() < 922.0 => {
                        self.telemetry_popup = !self.telemetry_popup
                    }
                    None => self.sidebar = !self.sidebar,
                }
            }
            x += cell;
        }
        if tui::button(
            ui,
            Rect::from_min_size(
                egui::pos2(x + w::px(6.0), top),
                Vec2::new(clear_width, height),
            ),
            "clear",
            Some("^L"),
            "clear",
            tui::Tone::Plain,
            size,
        )
        .on_hover_text("Clear screen (Ctrl+L)")
        .clicked()
        {
            self.clear_terminal();
        }
        left
    }
}
