//! Connection form, profile import, and login presentation.
use super::*;

impl Console {
    pub(super) fn login(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |_| {});
        egui::Area::new(egui::Id::new("login_card"))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(480.0);
                card(ui)
                    .corner_radius(14.0)
                    .shadow(ui.visuals().window_shadow)
                    .inner_margin(0.0)
                    .show(ui, |ui| {
                        ui.set_width(480.0);
                        Frame::new()
                            .fill(design::palette(ui).raised)
                            .corner_radius(egui::CornerRadius {
                                nw: 14,
                                ne: 14,
                                sw: 0,
                                se: 0,
                            })
                            .inner_margin(egui::Margin::symmetric(18, 10))
                            .show(ui, |ui| {
                                ui.set_width(444.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for color in [
                                        Color32::from_rgb(113, 74, 82),
                                        Color32::from_rgb(121, 105, 66),
                                        Color32::from_rgb(58, 113, 96),
                                    ] {
                                        dot(ui, color);
                                    }
                                    ui.add_space(7.0);
                                    ui.label(
                                        RichText::new("console").monospace().size(12.0).strong(),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            design::badge(ui, "SSH", design::palette(ui).blue);
                                        },
                                    );
                                });
                            });
                        Frame::new().inner_margin(24.0).show(ui, |ui| {
                            ui.set_width(432.0);
                            ui.horizontal(|ui| {
                                Frame::new()
                                    .fill(ACCENT.gamma_multiply(0.13))
                                    .stroke(Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.25)))
                                    .corner_radius(10.0)
                                    .inner_margin(11.0)
                                    .show(ui, |ui| {
                                        design::icon(
                                            ui,
                                            Icon::Server,
                                            design::palette(ui).blue,
                                            22.0,
                                        );
                                    });
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Connect to a host").size(23.0).strong(),
                                    );
                                    design::hint(
                                        ui,
                                        "Your terminal, containers and telemetry. In one place.",
                                    );
                                });
                            });
                            ui.add_space(13.0);
                            let max_form_height = (ctx.content_rect().height() - 370.0).max(150.0);
                            egui::ScrollArea::vertical()
                                .id_salt("connect_form_scroll")
                                .auto_shrink([false, true])
                                .min_scrolled_height(
                                    (if self.form.key { 452.0_f32 } else { 315.0_f32 }
                                        + if self.profiles.is_empty() { 0.0 } else { 72.0 })
                                    .min(max_form_height),
                                )
                                .max_height(max_form_height)
                                .show(ui, |ui| {
                                    self.connection_form(ui, ctx);
                                });
                            ui.add_space(10.0);
                            self.connection_actions(ui, ctx);
                            ui.add_space(9.0);
                            ui.separator();
                            ui.horizontal(|ui| {
                                if design::button(ui, Icon::Folder, "Import", Kind::Ghost)
                                    .on_hover_text("Import saved connection profiles from JSON")
                                    .clicked()
                                {
                                    self.import_profiles();
                                }
                                ui.add_enabled_ui(!self.profiles.is_empty(), |ui| {
                                    if design::button(ui, Icon::Download, "Export", Kind::Ghost)
                                        .on_hover_text("Export host profiles without credentials")
                                        .clicked()
                                        && let Some(path) = rfd::FileDialog::new()
                                            .set_file_name("ssh-profiles.json")
                                            .save_file()
                                    {
                                        match serde_json::to_vec_pretty(&self.profiles)
                                            .map_err(anyhow::Error::from)
                                            .and_then(|v| {
                                                std::fs::write(path, v).map_err(anyhow::Error::from)
                                            }) {
                                            Ok(_) => {}
                                            Err(e) => self.error = Some(e.to_string()),
                                        }
                                    }
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    theme_menu,
                                );
                            });
                        });
                    });
            });
    }
    fn connection_form(&mut self, ui: &mut egui::Ui, _: &egui::Context) {
        let mut chosen = self.form.selected.clone();
        if !self.profiles.is_empty() {
            ui.horizontal(|ui| {
                caption(ui, "SAVED CONNECTION");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !self.form.selected.is_empty()
                        && design::button(ui, Icon::Close, "Remove", Kind::Ghost)
                            .on_hover_text("Remove this saved profile and its cached credentials")
                            .clicked()
                    {
                        let id = self.form.selected.clone();
                        match store::save_credentials(&id, None) {
                            Ok(()) => {
                                self.profiles.retain(|p| p.id != id);
                                if let Err(e) = store::save_profiles(&self.profiles) {
                                    self.error = Some(e.to_string());
                                }
                                self.form = Form {
                                    port: "22".into(),
                                    remember: true,
                                    cache: true,
                                    ..Default::default()
                                };
                                chosen.clear();
                            }
                            Err(e) => self.error = Some(e.to_string()),
                        }
                    }
                });
            });
            let title = self
                .profiles
                .iter()
                .find(|p| p.id == chosen)
                .map(|p| p.name.as_str())
                .unwrap_or("New connection");
            let profile_picker = egui::ComboBox::from_id_salt("profile")
                .width(ui.available_width())
                .selected_text(title)
                .show_ui(ui, |ui| {
                    ui.set_min_width(370.0);
                    ui.selectable_value(&mut chosen, String::new(), "+ New connection");
                    ui.separator();
                    for p in &self.profiles {
                        ui.selectable_value(
                            &mut chosen,
                            p.id.clone(),
                            format!("{}  ·  {}@{}", p.name, p.username, p.host),
                        );
                    }
                });
            #[cfg(feature = "qa")]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("qa-profile-picker"),
                    profile_picker.response.rect,
                )
            });
            #[cfg(not(feature = "qa"))]
            let _ = profile_picker;
            ui.add_space(8.0);
        }
        if chosen != self.form.selected {
            if let Some(p) = self.profiles.iter().find(|p| p.id == chosen).cloned() {
                self.apply_profile(p);
            } else {
                self.form = Form {
                    port: "22".into(),
                    remember: true,
                    cache: true,
                    ..Default::default()
                };
            }
        }
        let connecting = self.phase == Phase::Connecting;
        ui.add_enabled_ui(!connecting, |ui| {
            let width = ui.available_width();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(width - 94.0, 60.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        caption(ui, "HOST ADDRESS");
                        ui.add_sized(
                            [ui.available_width(), 36.0],
                            design::field(&mut self.form.host, "hostname or ip")
                                .id_salt("connect_host"),
                        );
                    },
                );
                ui.vertical(|ui| {
                    ui.set_width(86.0);
                    caption(ui, "PORT");
                    if ui
                        .add_sized(
                            [86.0, 36.0],
                            design::field(&mut self.form.port, "22")
                                .char_limit(5)
                                .id_salt("connect_port"),
                        )
                        .changed()
                    {
                        self.form.port.retain(|c| c.is_ascii_digit());
                    }
                });
            });
            if !self.form.port.is_empty() && self.form.port.parse::<u16>().is_err()
                || self.form.port == "0"
            {
                ui.colored_label(
                    RED,
                    RichText::new("Use a port between 1 and 65535.").size(11.0),
                );
            }
            ui.columns(2, |columns| {
                caption(&mut columns[0], "USERNAME");
                columns[0].add_sized(
                    [columns[0].available_width(), 36.0],
                    design::field(&mut self.form.username, "root").id_salt("connect_user"),
                );
                caption(&mut columns[1], "LABEL · OPTIONAL");
                columns[1].add_sized(
                    [columns[1].available_width(), 36.0],
                    design::field(&mut self.form.label, "Production server")
                        .id_salt("connect_label"),
                );
            });
            ui.add_space(7.0);
            caption(ui, "AUTHENTICATION");
            design::inset(ui).inner_margin(4.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let w = (ui.available_width() - 4.0) / 2.0;
                    if design::segment(ui, Icon::Lock, "Password", !self.form.key, w).clicked() {
                        self.form.key = false;
                    }
                    if design::segment(ui, Icon::Key, "Private key", self.form.key, w).clicked() {
                        self.form.key = true;
                    }
                });
            });
            if self.form.key {
                ui.horizontal(|ui| {
                    design::hint(ui, "OpenSSH or PEM private key");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if design::button(ui, Icon::Folder, "Load file", Kind::Ghost).clicked()
                            && let Some(path) = rfd::FileDialog::new()
                                .set_title("Load SSH private key")
                                .pick_file()
                        {
                            match std::fs::read_to_string(path) {
                                Ok(key) => self.form.credentials.private_key = key,
                                Err(e) => self.error = Some(e.to_string()),
                            }
                        }
                    });
                });
                ui.add_sized(
                    [ui.available_width(), 105.0],
                    egui::TextEdit::multiline(&mut self.form.credentials.private_key)
                        .id_salt("connect_key")
                        .font(FontId::monospace(11.0))
                        .margin(12.0)
                        .hint_text("-----BEGIN OPENSSH PRIVATE KEY-----\n…"),
                );
                secret_field(
                    ui,
                    &mut self.form.credentials.passphrase,
                    &mut self.form.reveal,
                    "Passphrase (optional)",
                    "connect_passphrase",
                );
            } else {
                secret_field(
                    ui,
                    &mut self.form.credentials.password,
                    &mut self.form.reveal,
                    "Enter your password",
                    "connect_password",
                );
            }
            ui.add_space(7.0);
            design::inset(ui).inner_margin(12.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.checkbox(&mut self.form.remember, "Remember this host");
                if self.form.remember {
                    ui.checkbox(&mut self.form.cache, "Save credentials in macOS Keychain");
                }
            });
        });
        if let Some(err) = &self.error {
            design::message(ui, err, true);
        }
    }
    fn connection_actions(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let connecting = self.phase == Phase::Connecting;
        let valid = !self.form.host.trim().is_empty()
            && !self.form.username.trim().is_empty()
            && self.form.port.parse::<u16>().is_ok_and(|p| p > 0)
            && if self.form.key {
                !self.form.credentials.private_key.trim().is_empty()
            } else {
                !self.form.credentials.password.is_empty()
            };
        let enter = ui
            .input(|i| i.key_pressed(egui::Key::Enter) && (!self.form.key || i.modifiers.command));
        let clicked = ui
            .add_enabled_ui(valid && !connecting, |ui| {
                design::primary(
                    ui,
                    Icon::Arrow,
                    if connecting {
                        "Connecting to host…"
                    } else {
                        "Connect session"
                    },
                    ui.available_width(),
                )
            })
            .inner
            .clicked();
        if clicked || (enter && valid && !connecting) {
            self.connect(ctx);
        }
        ui.horizontal(|ui| {
            if connecting {
                ui.spinner();
                design::hint(ui, "Establishing a secure SSH connection…");
                if ui.small_button("Cancel").clicked() {
                    self.disconnect();
                }
            } else {
                design::icon(ui, Icon::Lock, design::palette(ui).faint, 12.0);
                design::hint(
                    ui,
                    if self.form.remember && self.form.cache {
                        "Credentials are stored securely in your Mac’s Keychain."
                    } else {
                        "Credentials stay in memory for this session."
                    },
                );
            }
        });
    }
    fn import_profiles(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Profile JSON", &["json"])
            .pick_file()
        {
            let result = std::fs::read_to_string(path)
                .map(zeroize::Zeroizing::new)
                .map_err(anyhow::Error::from)
                .and_then(|s| store::import_profiles(&s, &mut self.profiles));
            match result {
                Ok(_) => {
                    if let Some(p) = self.profiles.first().cloned() {
                        self.apply_profile(p);
                    }
                }
                Err(e) => self.error = Some(format!("Import failed: {e:#}")),
            }
        }
    }
}
