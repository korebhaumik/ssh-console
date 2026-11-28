//! Saved-host selection and accurate credential-storage status.
use super::*;
impl Console {
    pub(super) fn saved_hosts(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let p = l::colors(ui);
        let content = rect.shrink(20.0);
        l::caption(
            ui,
            at(content.min, 0.0, 1.0, content.width() - 72.0, 15.0),
            "SAVED CONNECTIONS",
        );
        if c::button(
            ui,
            at(content.min, content.width() - 72.0, -3.0, 72.0, 22.0),
            "new-host",
            None,
            "+ New host",
            Kind::Ghost,
        )
        .clicked()
        {
            self.new_host();
        }
        let note_height = if content.width() < 260.0 { 112.0 } else { 86.0 };
        let note = at(
            content.min,
            0.0,
            content.height() - note_height,
            content.width(),
            note_height,
        );
        let list = egui::Rect::from_min_max(
            content.min + Vec2::new(0.0, 32.0),
            egui::pos2(content.right(), note.top() - 16.0),
        );
        let mut selected = None;
        c::slot(ui, list, "host-list", |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(list));
            egui::ScrollArea::vertical()
                .id_salt("saved-host-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if self.profiles.is_empty() {
                        d::label(
                            ui,
                            at(ui.cursor().min, 0.0, 12.0, list.width(), 24.0),
                            "No saved connections",
                            12.0,
                            d::SANS,
                            p.muted,
                        );
                        c::label(
                            ui,
                            at(ui.cursor().min, 0.0, 40.0, list.width(), 24.0),
                            "Add your first host →",
                            11.0,
                            p.faint,
                        );
                    }
                    for profile in &self.profiles {
                        let (row, _) = ui.allocate_exact_size(
                            Vec2::new(list.width(), 68.0),
                            egui::Sense::hover(),
                        );
                        let active = self.form.selected == profile.id;
                        let response =
                            ui.interact(row, ui.id().with(&profile.id), egui::Sense::click());
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel,
                                ui.is_enabled(),
                                active,
                                &profile.name,
                            )
                        });
                        let fill = if active {
                            Color32::from_rgba_unmultiplied(37, 99, 235, 36)
                        } else if ui.visuals().dark_mode {
                            Color32::from_rgb(12, 17, 27)
                        } else {
                            design::palette(ui).raised
                        };
                        d::panel(
                            ui,
                            row,
                            fill,
                            if active || response.has_focus() {
                                Color32::from_rgba_unmultiplied(59, 130, 246, 140)
                            } else if response.hovered() {
                                p.blue.gamma_multiply(0.4)
                            } else {
                                p.border
                            },
                            6.0,
                        );
                        ui.painter().circle_filled(
                            row.min + Vec2::new(16.0, 22.0),
                            4.0,
                            if active {
                                p.blue
                            } else {
                                p.faint.gamma_multiply(0.6)
                            },
                        );
                        d::label(
                            ui,
                            at(row.min, 28.0, 10.0, row.width() - 76.0, 24.0),
                            &profile.name,
                            12.0,
                            d::MEDIUM,
                            p.text,
                        );
                        let port = format!(":{}", profile.port);
                        let port_width = port.len() as f32 * 6.0 + 12.0;
                        let badge = at(
                            row.min,
                            row.width() - 12.0 - port_width,
                            13.0,
                            port_width,
                            20.0,
                        );
                        d::panel(
                            ui,
                            badge,
                            if ui.visuals().dark_mode {
                                Color32::from_white_alpha(10)
                            } else {
                                Color32::from_black_alpha(6)
                            },
                            Color32::TRANSPARENT,
                            3.0,
                        );
                        c::label(ui, badge.shrink2(Vec2::new(6.0, 0.0)), port, 10.0, p.muted);
                        let age = if active {
                            "Active preset".into()
                        } else {
                            profile_age(profile.updated_at)
                        };
                        let age_width = if row.width() > 260.0 {
                            age.len() as f32 * 6.0
                        } else {
                            0.0
                        };
                        c::label(
                            ui,
                            at(row.min, 28.0, 37.0, row.width() - 48.0 - age_width, 20.0),
                            format!("{}@{}", profile.username, profile.host),
                            11.0,
                            p.muted,
                        );
                        if age_width > 0.0 {
                            c::label(
                                ui,
                                at(
                                    row.min,
                                    row.width() - 12.0 - age_width,
                                    37.0,
                                    age_width,
                                    20.0,
                                ),
                                age,
                                10.0,
                                p.faint,
                            );
                        }
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(format!(
                                "{}@{}:{}",
                                profile.username, profile.host, profile.port
                            ))
                            .clicked()
                        {
                            selected = Some(profile.clone());
                        }
                        ui.add_space(8.0);
                    }
                });
        });
        if let Some(profile) = selected {
            self.error = None;
            self.apply_profile(profile);
        }
        d::panel(
            ui,
            note,
            if ui.visuals().dark_mode {
                Color32::from_rgb(11, 16, 24)
            } else {
                p.panel
            },
            p.input_border,
            6.0,
        );
        d::glyph(
            ui,
            at(note.min, 12.0, 10.0, 14.0, 20.0),
            Icon::Shield,
            14.0,
            design::tone(ui, GREEN),
        );
        // Saving credentials only applies to a remembered host, so the toggle
        // appears only then and names what it saves.
        let remember = self.form.remember;
        let secret = if self.form.key { "key" } else { "password" };
        let save_label = if note.width() >= 300.0 {
            format!("Save {secret}")
        } else {
            "Save".to_owned()
        };
        let save_width = 26.0
            + ui.fonts_mut(|f| {
                f.layout_no_wrap(save_label.clone(), d::font(12.0, d::SANS), Color32::WHITE)
                    .size()
                    .x
            });
        c::label(
            ui,
            at(
                note.min,
                32.0,
                9.0,
                note.width() - 44.0 - if remember { save_width } else { 0.0 },
                22.0,
            ),
            if content.width() < 260.0 {
                "Credentials"
            } else if self.form.remember && self.form.cache {
                "Local credentials"
            } else {
                "Session credentials"
            },
            11.0,
            p.muted,
        );
        if remember {
            l::checkbox(
                ui,
                at(
                    note.min,
                    note.width() - 9.0 - save_width,
                    11.0,
                    save_width,
                    18.0,
                ),
                &mut self.form.cache,
                &save_label,
                "save-credentials",
            )
            .on_hover_text(format!(
                "Save the {secret} with this host in a local file with owner-only access"
            ));
        }
        c::slot(
            ui,
            note.shrink(12.0).translate(Vec2::new(0.0, 26.0)),
            "credential-note",
            |ui| {
                let text = if !self.form.remember {
                    "Kept in memory for this session only. Turn on Remember this host to save them."
                } else if self.form.cache {
                    "Stored locally on this Mac with owner-only access. The file is not encrypted."
                } else {
                    "Credentials stay in memory for this session and are cleared on disconnect."
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .font(d::font(11.0, d::SANS))
                            .color(p.muted),
                    )
                    .wrap(),
                );
            },
        );
    }
    fn new_host(&mut self) {
        self.form = Form {
            port: "22".into(),
            username: "root".into(),
            remember: true,
            cache: true,
            ..Default::default()
        };
        self.error = None;
    }
    /// Remove sits beside the form title. The first click asks for confirmation
    /// because removal also deletes the host's saved credentials; Esc cancels.
    pub(super) fn remove_host_control(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        if !self.form.confirm_remove {
            if c::button(
                ui,
                at(rect.min, rect.width() - 84.0, 1.0, 84.0, 24.0),
                "remove-host",
                Some(Icon::Close),
                "Remove",
                Kind::Ghost,
            )
            .on_hover_text("Remove this profile and its saved credentials")
            .clicked()
            {
                self.form.confirm_remove = true;
            }
            return;
        }
        let cancel = c::button(
            ui,
            at(rect.min, rect.width() - 162.0, 1.0, 70.0, 24.0),
            "remove-host-cancel",
            None,
            "Cancel",
            Kind::Ghost,
        )
        .clicked();
        if cancel || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.form.confirm_remove = false;
        }
        if c::button(
            ui,
            at(rect.min, rect.width() - 84.0, 1.0, 84.0, 24.0),
            "remove-host-confirm",
            Some(Icon::Close),
            "Delete",
            Kind::Danger,
        )
        .on_hover_text("Delete this profile and its saved credentials. This cannot be undone.")
        .clicked()
        {
            self.remove_profile();
        }
    }
    pub(super) fn remove_profile(&mut self) {
        let id = self.form.selected.clone();
        match store::save_credentials(&id, None) {
            Ok(()) => {
                self.profiles.retain(|profile| profile.id != id);
                match store::save_profiles(&self.profiles) {
                    Ok(()) => self.new_host(),
                    Err(error) => self.error = Some(error.to_string()),
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
}
fn profile_age(updated_at: i64) -> String {
    let seconds = chrono::Utc::now()
        .timestamp_millis()
        .saturating_sub(updated_at)
        .max(0)
        / 1000;
    match seconds {
        0..60 => "Just saved".into(),
        60..3600 => format!("{}m ago", seconds / 60),
        3600..86400 => format!("{}h ago", seconds / 3600),
        _ => format!("{}d ago", seconds / 86400),
    }
}
