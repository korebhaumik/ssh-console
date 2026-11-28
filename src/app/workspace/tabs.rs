use super::*;
impl Console {
    pub(super) fn terminal_tabs(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        ui.painter().rect_filled(rect, w::px(5.0), c.toolbar);
        w::line(ui, rect, 40.0);
        let width = rect.width() / w::SCALE;
        let tools = if width > 850.0 { 310.0 } else { 190.0 };
        let mut close = None;
        ui.scope_builder(
            egui::UiBuilder::new().id_salt("tabs").max_rect(w::at(
                rect.min,
                10.0,
                7.0,
                width - tools - 20.0,
                26.0,
            )),
            |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("tabs-scroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let origin = ui.cursor().min;
                        let mut x = 0.0;
                        for t in &mut self.terminals {
                            let measured = ui
                                .painter()
                                .layout_no_wrap(t.title.clone(), w::font(12.0), c.text)
                                .size()
                                .x
                                / w::SCALE;
                            let tab_width = (measured + 54.0).clamp(100.0, 220.0);
                            let tab = w::at(origin, x, 0.0, tab_width, 26.0);
                            if self.active == Some(t.id) {
                                d::panel(ui, tab, c.selected, c.selected_border, w::px(3.0));
                            }
                            if self.rename == Some(t.id) {
                                let edit = ui.put(
                                    tab.shrink2(Vec2::new(w::px(5.0), 0.0)),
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
                                let r = w::tab(
                                    ui,
                                    w::at(origin, x + 2.0, 1.0, tab_width - 25.0, 24.0),
                                    t.id,
                                    if t.container.is_some() {
                                        Icon::Container
                                    } else {
                                        Icon::Terminal
                                    },
                                    &t.title,
                                    self.active == Some(t.id),
                                )
                                .on_hover_text("Double-click to rename this session");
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
                                if w::button(
                                    ui,
                                    w::at(origin, x + tab_width - 24.0, 2.0, 22.0, 22.0),
                                    ("close", t.id),
                                    Some(Icon::Close),
                                    "",
                                    Kind::Ghost,
                                )
                                .on_hover_text(format!("Close {}", t.title))
                                .clicked()
                                {
                                    close = Some(t.id);
                                }
                            }
                            x += tab_width + 6.0;
                        }
                        if w::button(
                            ui,
                            w::at(origin, x, 0.0, 26.0, 26.0),
                            "new",
                            Some(Icon::Plus),
                            "",
                            Kind::Ghost,
                        )
                        .on_hover_text("New terminal · ⌘T")
                        .clicked()
                        {
                            self.new_terminal(None);
                        }
                        ui.allocate_rect(
                            w::at(origin, 0.0, 0.0, x + 26.0, 26.0),
                            egui::Sense::hover(),
                        );
                    });
            },
        );
        if let Some(id) = close {
            self.close_terminal(id);
        }
        let mut x = width - tools;
        if width > 850.0 {
            w::label(
                ui,
                w::at(rect.min, x, 7.0, 120.0, 26.0),
                "PTY • UTF-8",
                10.0,
                c.faint,
            );
            x += 120.0;
        }
        for (icon, layout, tip) in [
            (Icon::Single, Layout::Single, "Single pane"),
            (Icon::Columns, Layout::Columns, "Split side-by-side · ⌘D"),
            (Icon::Rows, Layout::Rows, "Split stacked · ⇧⌘D"),
        ] {
            if w::button(
                ui,
                w::at(rect.min, x, 7.0, 26.0, 26.0),
                tip,
                Some(icon),
                "",
                if self.layout == layout {
                    Kind::Selected
                } else {
                    Kind::Ghost
                },
            )
            .on_hover_text(tip)
            .clicked()
            {
                self.set_layout(layout);
            }
            x += 30.0;
        }
        if w::button(
            ui,
            w::at(rect.min, x, 7.0, 26.0, 26.0),
            "telemetry",
            Some(Icon::Chart),
            "",
            Kind::Ghost,
        )
        .on_hover_text("Show or hide host telemetry")
        .clicked()
        {
            if ui.ctx().content_rect().width() < 922.0 {
                self.telemetry_popup = !self.telemetry_popup;
            } else {
                self.sidebar = !self.sidebar;
            }
        }
        x += 30.0;
        if w::button(
            ui,
            w::at(rect.min, x + 4.0, 7.0, 48.0, 26.0),
            "clear",
            None,
            "Clear",
            Kind::Ghost,
        )
        .on_hover_text("Clear screen (Ctrl+L)")
        .clicked()
        {
            self.clear_terminal();
        }
    }
}
