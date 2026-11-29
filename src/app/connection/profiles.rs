//! Saved-host selection and accurate credential-storage status.
use super::*;
impl Console {
    pub(super) fn saved_hosts(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let p = l::colors(ui);
        let content = rect.shrink(20.0);
        tui::text(
            ui,
            at(content.min, 0.0, 0.0, content.width() - 88.0, 17.0),
            "# saved hosts",
            tui::mono(11.0),
            p.faint,
            false,
        );
        let new_width = tui::button_width(ui, None, "+ new host", 11.0);
        if tui::button(
            ui,
            at(
                content.min,
                content.width() - new_width,
                -3.0,
                new_width,
                22.0,
            ),
            "new-host",
            None,
            "+ new host",
            tui::Tone::Plain,
            11.0,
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
                            d::MONO,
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
                        // Each host reads like an ssh_config block.
                        let (row, _) = ui.allocate_exact_size(
                            Vec2::new(list.width(), 82.0),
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
                        let accent = d::colors(ui).blue;
                        if active {
                            ui.painter().rect_filled(
                                row,
                                0.0,
                                d::colors(ui).selected.gamma_multiply(0.8),
                            );
                        } else if response.hovered() || response.has_focus() {
                            ui.painter()
                                .rect_filled(row, 0.0, p.border.gamma_multiply(0.3));
                        }
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(row.min, Vec2::new(3.0, row.height())),
                            0.0,
                            if active { accent } else { Color32::TRANSPARENT },
                        );
                        let keyword = design::tone(ui, Color32::from_rgb(192, 132, 252));
                        let line = |ui: &egui::Ui, index: usize, parts: &[tui::Part<'_>]| {
                            let y = row.top() + 14.0 + index as f32 * 17.0;
                            tui::parts(
                                ui,
                                row.left() + 12.0,
                                y,
                                parts,
                                tui::mono(12.0),
                                row.shrink2(Vec2::new(10.0, 0.0)),
                            );
                        };
                        let port = profile.port.to_string();
                        line(
                            ui,
                            0,
                            &[
                                ("Host ", keyword),
                                (&profile.name, if active { p.text } else { p.muted }),
                            ],
                        );
                        line(ui, 1, &[("  HostName ", p.faint), (&profile.host, p.text)]);
                        line(
                            ui,
                            2,
                            &[("  User     ", p.faint), (&profile.username, p.text)],
                        );
                        line(ui, 3, &[("  Port     ", p.faint), (&port, p.text)]);
                        let auth = match (profile.auth_mode == "key", profile.save_credentials) {
                            (true, true) => "key · saved",
                            (true, false) => "key · session",
                            (false, true) => "password · saved",
                            (false, false) => "password · session",
                        };
                        if row.width() > 230.0 {
                            tui::text(
                                ui,
                                egui::Rect::from_min_size(
                                    egui::pos2(
                                        row.right() - 150.0,
                                        row.top() + 14.0 + 3.0 * 17.0 - 8.0,
                                    ),
                                    Vec2::new(140.0, 16.0),
                                ),
                                auth,
                                tui::mono(11.0),
                                p.faint,
                                true,
                            );
                        }
                        if active {
                            tui::text(
                                ui,
                                egui::Rect::from_min_size(
                                    egui::pos2(row.right() - 30.0, row.top() + 6.0),
                                    Vec2::new(20.0, 16.0),
                                ),
                                "●",
                                tui::mono(12.0),
                                d::colors(ui).green,
                                true,
                            );
                        }
                        ui.add_space(6.0);
                        let age = profile_age(profile.updated_at);
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(format!(
                                "{}@{}:{} · {age}",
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
            0.0,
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
        // The checkbox draws `[x] label` in monospace.
        let save_width = tui::text_width(ui, &format!("[x] {save_label}"), 12.0) + 10.0;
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
    /// `remove` sits beside the form title. The first click asks for confirmation
    /// because removal also deletes the host's saved credentials; Esc cancels.
    pub(super) fn remove_host_control(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let size = 12.0;
        if !self.form.confirm_remove {
            let width = tui::button_width(ui, None, "remove", size);
            if tui::button(
                ui,
                at(rect.min, rect.width() - width, 1.0, width, 24.0),
                "remove-host",
                None,
                "remove",
                tui::Tone::Danger,
                size,
            )
            .on_hover_text("Remove this profile and its saved credentials")
            .clicked()
            {
                self.form.confirm_remove = true;
            }
            return;
        }
        let delete_width = tui::button_width(ui, None, "delete", size);
        let cancel_width = tui::button_width(ui, Some("esc"), "cancel", size);
        let cancel = tui::button(
            ui,
            at(
                rect.min,
                rect.width() - delete_width - 6.0 - cancel_width,
                1.0,
                cancel_width,
                24.0,
            ),
            "remove-host-cancel",
            Some("esc"),
            "cancel",
            tui::Tone::Plain,
            size,
        )
        .clicked();
        if cancel || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.form.confirm_remove = false;
        }
        if tui::button(
            ui,
            at(
                rect.min,
                rect.width() - delete_width,
                1.0,
                delete_width,
                24.0,
            ),
            "remove-host-confirm",
            None,
            "delete",
            tui::Tone::Danger,
            size,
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
