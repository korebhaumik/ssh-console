//! Form fields own their scroll area; the connect action remains visible.
use super::*;
impl Console {
    pub(super) fn connection_fields(&mut self, ui: &mut egui::Ui) {
        let origin = ui.cursor().min;
        let width = ui.available_width();
        let host_width = (width - 36.0) * 0.75 + 24.0;
        let (green, blue, amber) = super::field_markers(ui);
        marker_caption(
            ui,
            at(origin, 0.0, 0.0, host_width, 15.0),
            "host",
            Some(green),
        );
        l::field(
            ui,
            at(origin, 0.0, 21.0, host_width, 34.0),
            &mut self.form.host,
            "hostname or IPv4 / IPv6",
            "connect_host",
            false,
        );
        marker_caption(
            ui,
            at(
                origin,
                host_width + 12.0,
                0.0,
                width - host_width - 12.0,
                15.0,
            ),
            "port",
            Some(amber),
        );
        l::port(
            ui,
            at(
                origin,
                host_width + 12.0,
                21.0,
                width - host_width - 12.0,
                34.0,
            ),
            &mut self.form.port,
        );
        let half = (width - 12.0) / 2.0;
        marker_caption(ui, at(origin, 0.0, 69.0, half, 15.0), "user", Some(blue));
        l::field(
            ui,
            at(origin, 0.0, 90.0, half, 34.0),
            &mut self.form.username,
            "root",
            "connect_user",
            false,
        );
        marker_caption(
            ui,
            at(origin, half + 12.0, 69.0, half, 15.0),
            "label · optional",
            None,
        );
        l::field(
            ui,
            at(origin, half + 12.0, 90.0, half, 34.0),
            &mut self.form.label,
            "e.g. prod-api",
            "connect_label",
            false,
        );
        marker_caption(ui, at(origin, 0.0, 138.0, width, 15.0), "auth", None);
        let auth = at(origin, 0.0, 159.0, width, 40.0);
        let p = l::colors(ui);
        tui::frame(ui, auth, p.input, p.input_border);
        // Radio choices drawn as `(•) private key` / `( ) password`.
        for (index, (key, label)) in [(false, "password"), (true, "private key")]
            .into_iter()
            .enumerate()
        {
            let choice = at(
                auth.min,
                5.0 + index as f32 * (width - 6.0) / 2.0,
                5.0,
                (width - 14.0) / 2.0,
                30.0,
            );
            let selected = self.form.key == key;
            let response = ui.interact(choice, ui.id().with(("auth", label)), egui::Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    ui.is_enabled(),
                    selected,
                    label,
                )
            });
            if response.hovered() || response.has_focus() {
                ui.painter()
                    .rect_filled(choice, 0.0, p.border.gamma_multiply(0.35));
            }
            let mark = if selected { "(•) " } else { "( ) " };
            let width = tui::text_width(ui, mark, 13.0) + tui::text_width(ui, label, 13.0);
            tui::parts(
                ui,
                choice.center().x - width / 2.0,
                choice.center().y,
                &[
                    (mark, if selected { blue } else { p.faint }),
                    (label, if selected { p.text } else { p.muted }),
                ],
                tui::mono(13.0),
                choice,
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.form.key = key;
                self.form.reveal = false;
                self.form.reveal_key = false;
            }
        }
        let mut bottom = 247.0;
        if self.form.key {
            c::label(
                ui,
                at(origin, 0.0, 213.0, width - 184.0, 24.0),
                "OpenSSH or PEM private key",
                11.0,
                p.muted,
            );
            let reveal_key = self.form.reveal_key;
            if c::button(
                ui,
                at(origin, width - 176.0, 213.0, 76.0, 24.0),
                "reveal-key",
                Some(if reveal_key { Icon::EyeOff } else { Icon::Eye }),
                if reveal_key { "Hide" } else { "Show" },
                Kind::Ghost,
            )
            .on_hover_text(if reveal_key {
                "Mask the private key"
            } else {
                "Preview the private key"
            })
            .clicked()
            {
                self.form.reveal_key = !reveal_key;
            }
            if c::button(
                ui,
                at(origin, width - 94.0, 213.0, 94.0, 24.0),
                "load-key",
                Some(Icon::Folder),
                "Load file",
                Kind::Ghost,
            )
            .clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .set_title("Load SSH private key")
                    .pick_file()
            {
                match std::fs::read_to_string(path) {
                    Ok(key) => self.form.credentials.private_key = key,
                    Err(error) => self.error = Some(error.to_string()),
                }
            }
            let key_rect = at(origin, 0.0, 243.0, width, 76.0);
            d::panel(ui, key_rect, p.input, p.input_border, 3.0);
            c::slot(ui, key_rect.shrink(1.0), "private-key", |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(key_rect.shrink(1.0)));
                egui::ScrollArea::vertical()
                    .id_salt("private-key-scroll")
                    .max_height(74.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_sized(
                            ui.available_size(),
                            egui::TextEdit::multiline(&mut self.form.credentials.private_key)
                                .id_salt("connect_key")
                                .font(c::font(11.0))
                                .frame(false)
                                .margin(egui::vec2(11.0, 8.0))
                                .password(!self.form.reveal_key)
                                .hint_text("-----BEGIN OPENSSH PRIVATE KEY-----\n…"),
                        );
                    });
            });
            l::secret(
                ui,
                at(origin, 0.0, 333.0, width, 34.0),
                &mut self.form.credentials.passphrase,
                &mut self.form.reveal,
                "Passphrase (optional)",
                "connect_passphrase",
            );
            bottom = 367.0;
        } else {
            l::secret(
                ui,
                at(origin, 0.0, 213.0, width, 34.0),
                &mut self.form.credentials.password,
                &mut self.form.reveal,
                "Enter your password",
                "connect_password",
            );
        }
        l::checkbox(
            ui,
            at(origin, 0.0, bottom + 14.0, 212.0, 18.0),
            &mut self.form.remember,
            "Remember this host",
            "remember-host",
        );
        let mut height = bottom + 32.0;
        if !self.form.port.is_empty() && !self.form.port.parse::<u16>().is_ok_and(|port| port > 0) {
            c::label(
                ui,
                at(origin, 0.0, height + 6.0, width, 24.0),
                "Use a port between 1 and 65535.",
                11.0,
                design::tone(ui, RED),
            );
            height += 32.0;
        }
        if let Some(error) = &self.error {
            c::slot(
                ui,
                at(origin, 0.0, height + 8.0, width, 44.0),
                "connection-error",
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(error)
                                .font(d::font(11.0, d::SANS))
                                .color(design::tone(ui, RED)),
                        )
                        .wrap(),
                    );
                },
            );
            height += 44.0;
        }
        ui.allocate_rect(at(origin, 0.0, 0.0, width, height), egui::Sense::hover());
    }
}

/// A lowercase monospace field caption; a coloured marker ties it to the same
/// part of the `ssh` command preview.
fn marker_caption(ui: &mut egui::Ui, rect: egui::Rect, text: &str, marker: Option<Color32>) {
    let p = l::colors(ui);
    let mut x = rect.left();
    if let Some(color) = marker {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, rect.center().y - 5.0), Vec2::new(3.0, 10.0)),
            0.0,
            color,
        );
        x += 9.0;
    }
    tui::text(
        ui,
        rect.with_min_x(x),
        text,
        tui::mono(11.0),
        p.muted,
        false,
    );
}
