//! Split headers keep channel identity independent of visual layout.
use super::*;
impl Console {
    pub(super) fn terminal_pane(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        id: u64,
        secondary: bool,
    ) {
        let split = self.layout != Layout::Single;
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(rect).id_salt(("pane", id)),
            |ui| {
                ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                if split {
                    let c = w::colors(ui);
                    let strip = w::at(rect.min, 0.0, 0.0, rect.width() / w::SCALE, 40.0);
                    super::radar::dashed(
                        ui,
                        Rect::from_min_size(
                            egui::pos2(strip.left() + w::px(14.0), strip.bottom()),
                            Vec2::new(strip.width() - w::px(28.0), 1.0),
                        ),
                    );
                    ui.painter().rect_filled(
                        Rect::from_center_size(
                            strip.min + Vec2::new(w::px(10.0), w::px(20.0)),
                            Vec2::splat(w::px(6.0)),
                        ),
                        0.0,
                        if secondary { c.blue } else { c.green },
                    );
                    let mut selected = id;
                    let title = self
                        .terminals
                        .iter()
                        .find(|t| t.id == id)
                        .map(|t| t.title.clone())
                        .unwrap_or_default();
                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(w::at(
                            strip.min,
                            20.0,
                            4.0,
                            (rect.width() / w::SCALE - 62.0).min(160.0),
                            32.0,
                        )),
                        |ui| {
                            design::dropdown(
                                ui,
                                ("pane_select", secondary),
                                w::px(160.0),
                                title,
                                |ui| {
                                    for t in &self.terminals {
                                        if Some(t.id)
                                            != if secondary {
                                                self.active
                                            } else {
                                                self.secondary
                                            }
                                        {
                                            design::dropdown_value(
                                                ui,
                                                &mut selected,
                                                t.id,
                                                &t.title,
                                            );
                                        }
                                    }
                                },
                            );
                        },
                    );
                    if selected != id {
                        if secondary {
                            self.secondary = Some(selected);
                        } else {
                            self.active = Some(selected);
                        }
                        if let Some(t) = self.terminals.iter_mut().find(|t| t.id == selected) {
                            t.focus();
                        }
                    }
                    if w::button(
                        ui,
                        w::at(strip.min, rect.width() / w::SCALE - 34.0, 7.0, 26.0, 26.0),
                        "maximize",
                        Some(Icon::Maximize),
                        "",
                        Kind::Ghost,
                    )
                    .on_hover_text("Maximize this pane")
                    .clicked()
                    {
                        self.active = Some(selected);
                        self.set_layout(Layout::Single);
                    }
                    ui.advance_cursor_after_rect(strip);
                }
                if self.selected_container.is_some() {
                    ui.disable();
                }
                let tx = self.backend.as_ref().map(|b| &b.tx);
                if let Some(t) = self.terminals.iter_mut().find(|t| t.id == id) {
                    t.ui(ui, tx);
                }
                if ui.rect_contains_pointer(rect) && ui.input(|i| i.pointer.any_pressed()) {
                    self.secondary_focused = secondary;
                }
            },
        );
    }
}
