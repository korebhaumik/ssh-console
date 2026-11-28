//! Connection workbench measured from the supplied native login reference.
use super::*;
use design::{
    console as c,
    docker::{self as d, at},
    login as l, tui,
};
mod form;
mod profiles;

impl Console {
    pub(super) fn login(&mut self, ctx: &egui::Context) {
        design::native_titlebar(ctx);
        self.login_header(ctx);
        self.login_footer(ctx);
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                l::style(ui);
                let available = ui.max_rect();
                l::canvas(ui, available);
                let p = l::colors(ui);
                let compact = available.width() < 900.0;
                let width = (available.width() - if compact { 32.0 } else { 64.0 }).min(880.0);
                let natural_height: f32 = 501.0
                    + if self.form.key { 120.0 } else { 0.0 }
                    + if self.error.is_some() { 44.0 } else { 0.0 };
                // Short windows (down to the 760×580 minimum) cannot hold the whole
                // workbench. Tighten the outer margin and drop the read-only command
                // preview so the password form fits without a field cut by the scroll edge.
                let tight = natural_height > available.height() - 32.0;
                let height =
                    natural_height.min(available.height() - if tight { 16.0 } else { 32.0 });
                let workbench =
                    egui::Rect::from_center_size(available.center(), Vec2::new(width, height));
                ui.painter().add(
                    egui::epaint::Shadow {
                        offset: [0, 24],
                        blur: 64,
                        spread: 0,
                        color: Color32::from_black_alpha(if ui.visuals().dark_mode {
                            191
                        } else {
                            25
                        }),
                    }
                    .as_shape(workbench, 0.0),
                );
                let accent = d::Colors::new(ui.visuals().dark_mode).selected_border;
                tui::frame(ui, workbench, p.panel, accent);
                let left_width = if compact {
                    228.0
                } else {
                    (width - 2.0) * 5.0 / 12.0
                };
                let sidebar = at(workbench.min, 1.0, 1.0, left_width, height - 2.0);
                ui.painter().rect_filled(sidebar, 0.0, p.sidebar);
                ui.painter().vline(
                    sidebar.right(),
                    sidebar.y_range(),
                    Stroke::new(1.0_f32, p.border),
                );
                // Session title and transport facts sit in the frame's top border.
                tui::title(
                    ui,
                    workbench,
                    tui::Edge::Left,
                    14.0,
                    &[("new session", p.text)],
                    tui::bold(12.0),
                    p.canvas,
                );
                if !compact {
                    tui::title(
                        ui,
                        workbench,
                        tui::Edge::Right,
                        14.0,
                        &[("ssh-2.0 · encrypted · host keys pinned", p.faint)],
                        tui::mono(11.0),
                        p.canvas,
                    );
                }
                c::slot(ui, sidebar, "saved-hosts", |ui| {
                    self.saved_hosts(ui, sidebar)
                });
                let right = egui::Rect::from_min_max(
                    egui::pos2(sidebar.right(), workbench.top() + 1.0),
                    workbench.max - Vec2::splat(1.0),
                );
                let form = right.shrink(if compact { 20.0 } else { 28.0 });
                c::slot(ui, form, "connection-form", |ui| {
                    self.connection_heading(ui, form, !tight);
                    let top = if tight { 62.0 } else { 112.0 };
                    let fields = at(form.min, 0.0, top, form.width(), form.height() - top - 52.0);
                    c::slot(ui, fields, "connection-fields", |ui| {
                        ui.set_clip_rect(ui.clip_rect().intersect(fields));
                        egui::ScrollArea::vertical()
                            .id_salt("connect_form_scroll")
                            .max_height(fields.height())
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.add_enabled_ui(self.phase != Phase::Connecting, |ui| {
                                    self.connection_fields(ui)
                                });
                            });
                    });
                    self.connection_action(
                        ui,
                        ctx,
                        at(form.min, 0.0, form.height() - 38.0, form.width(), 38.0),
                    );
                });
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(egui::Id::new("login-workbench"), workbench);
                    data.insert_temp(egui::Id::new("login-form"), form);
                });
            });
    }
    fn login_header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("login-header")
            .exact_height(48.0)
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                l::style(ui);
                let p = l::colors(ui);
                let rect = ui.max_rect();
                ui.painter().rect_filled(rect, 0.0, p.canvas);
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(1.0_f32, p.border.gamma_multiply(0.65)),
                );
                let pad = if rect.width() >= 1024.0 { 32.0 } else { 20.0 };
                d::glyph(
                    ui,
                    at(rect.min, pad, 0.0, 14.0, 48.0),
                    Icon::Terminal,
                    13.0,
                    p.blue,
                );
                d::label(
                    ui,
                    at(rect.min, pad + 24.0, 0.0, 64.0, 48.0),
                    "console",
                    14.0,
                    c::SEMIBOLD,
                    p.text,
                );
                let badge = at(rect.min, pad + 91.0, 13.0, 86.0, 22.0);
                tui::frame(ui, badge, Color32::TRANSPARENT, p.blue.gamma_multiply(0.45));
                tui::text(
                    ui,
                    badge.shrink2(Vec2::new(7.0, 0.0)),
                    "ssh • docker",
                    tui::mono(10.0),
                    p.blue,
                    false,
                );
                let size = 12.0;
                let widths = [
                    tui::button_width(ui, None, "import", size),
                    tui::button_width(ui, None, "export", size),
                    tui::button_width(ui, None, "appearance", size),
                ];
                let mut x = rect.width() - pad - widths.iter().sum::<f32>() - 30.0;
                if tui::button(
                    ui,
                    at(rect.min, x, 11.0, widths[0], 26.0),
                    "import",
                    None,
                    "import",
                    tui::Tone::Plain,
                    size,
                )
                .on_hover_text("Import host profiles from JSON")
                .clicked()
                {
                    self.import_profiles();
                }
                x += widths[0] + 6.0;
                ui.add_enabled_ui(!self.profiles.is_empty(), |ui| {
                    if tui::button(
                        ui,
                        at(rect.min, x, 11.0, widths[1], 26.0),
                        "export",
                        None,
                        "export",
                        tui::Tone::Plain,
                        size,
                    )
                    .on_hover_text("Export profiles without credentials")
                    .clicked()
                    {
                        self.export_profiles();
                    }
                });
                x += widths[1] + 6.0;
                tui::text(
                    ui,
                    at(rect.min, x, 0.0, 12.0, 48.0),
                    "│",
                    tui::mono(12.0),
                    p.border,
                    false,
                );
                x += 18.0;
                let appearance = tui::button(
                    ui,
                    at(rect.min, x, 11.0, widths[2], 26.0),
                    "appearance",
                    None,
                    "appearance",
                    tui::Tone::Plain,
                    size,
                );
                #[cfg(feature = "qa")]
                ui.data_mut(|data| {
                    data.insert_temp(egui::Id::new("qa-login-appearance"), appearance.rect)
                });
                egui::Popup::menu(&appearance)
                    .width(192.0)
                    .frame(
                        Frame::popup(ui.style())
                            .fill(p.panel)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .corner_radius(4.0)
                            .inner_margin(6.0),
                    )
                    .show(|ui| {
                        ui.set_width(180.0);
                        caption(ui, "APPEARANCE");
                        let mut theme = ctx.options(|options| options.theme_preference);
                        for (name, value) in [
                            ("System", egui::ThemePreference::System),
                            ("Light", egui::ThemePreference::Light),
                            ("Dark", egui::ThemePreference::Dark),
                        ] {
                            if design::dropdown_value(ui, &mut theme, value, name).changed() {
                                ctx.set_theme(value);
                            }
                        }
                        #[cfg(test)]
                        ui.data_mut(|data| {
                            data.insert_temp(egui::Id::new("login-appearance-popup"), ui.min_rect())
                        });
                    });
            });
    }
    fn login_footer(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("login-footer")
            .exact_height(32.0)
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                let p = l::colors(ui);
                let rect = ui.max_rect();
                l::canvas(ui, rect);
                ui.painter()
                    .hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, p.border));
                // tmux-style ends: a READY block, then the version line.
                let ready = at(rect.min, 0.0, 0.0, 64.0, 32.0);
                tui::block(ui, ready, "READY", p.border, p.text, 11.0);
                tui::text(
                    ui,
                    at(rect.min, 76.0, 0.0, 330.0, 32.0),
                    concat!(
                        "console v",
                        env!("CARGO_PKG_VERSION"),
                        " • native SSH ready"
                    ),
                    tui::mono(11.0),
                    p.faint,
                    false,
                );
                let hint = if self.form.key {
                    "[⌘⏎] connect"
                } else {
                    "[⏎] connect"
                };
                tui::text(
                    ui,
                    at(rect.min, rect.width() - 245.0, 0.0, 221.0, 32.0),
                    hint,
                    tui::mono(11.0),
                    p.faint,
                    true,
                );
            });
    }
    /// `connect to` over the target's name, then the equivalent `ssh` command
    /// with user, host and port coloured like their field markers.
    fn connection_heading(&mut self, ui: &mut egui::Ui, rect: egui::Rect, command_preview: bool) {
        let p = l::colors(ui);
        tui::text(
            ui,
            at(rect.min, 0.0, 0.0, rect.width() - 180.0, 16.0),
            "connect to",
            tui::mono(11.0),
            p.faint,
            false,
        );
        let title = if !self.form.label.trim().is_empty() {
            self.form.label.trim().to_owned()
        } else if !self.form.host.trim().is_empty() {
            self.form.host.trim().to_owned()
        } else {
            "new host".to_owned()
        };
        tui::text(
            ui,
            at(rect.min, 0.0, 16.0, rect.width() - 180.0, 32.0),
            &title,
            tui::bold(22.0),
            p.text,
            false,
        );
        if !self.form.selected.is_empty() {
            self.remove_host_control(ui, rect);
        }
        if !command_preview {
            return;
        }
        let strip = at(rect.min, 0.0, 62.0, rect.width(), 34.0);
        tui::frame(ui, strip, p.input, p.input_border);
        let command = ssh_preview(&self.form);
        let (green, blue, amber) = field_markers(ui);
        let quoted = command.trim_start_matches("ssh ").starts_with('\'');
        let host = if self.form.host.trim().is_empty() {
            "hostname"
        } else {
            self.form.host.trim()
        };
        let user = if self.form.username.trim().is_empty() {
            "root"
        } else {
            self.form.username.trim()
        };
        let port = if self.form.port.is_empty() {
            "22"
        } else {
            &self.form.port
        };
        let target = command
            .trim_start_matches("ssh ")
            .rsplit_once(" -p ")
            .map(|(target, _)| target.to_owned())
            .unwrap_or_default();
        let mut parts: Vec<tui::Part<'_>> = vec![("$ ", green), ("ssh ", p.text)];
        if quoted {
            parts.push((&target, p.text));
        } else {
            parts.extend([(user, blue), ("@", p.faint), (host, green)]);
        }
        parts.extend([(" -p ", p.muted), (port, amber)]);
        let text_rect = at(strip.min, 12.0, 0.0, strip.width() - 52.0, 34.0);
        tui::parts(
            ui,
            text_rect.left(),
            text_rect.center().y,
            &parts,
            tui::mono(13.0),
            text_rect,
        );
        ui.interact(text_rect, ui.id().with("ssh-preview"), egui::Sense::hover())
            .on_hover_text(&command);
        c::copy(
            ui,
            at(strip.min, strip.width() - 30.0, 4.0, 24.0, 26.0),
            "",
            &command,
            Kind::Ghost,
        );
    }
    fn connection_action(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, rect: egui::Rect) {
        let connecting = self.phase == Phase::Connecting;
        if connecting
            && c::button(
                ui,
                at(rect.min, rect.width() - 76.0, -29.0, 76.0, 24.0),
                "cancel-connect",
                Some(Icon::Close),
                "Cancel",
                Kind::Ghost,
            )
            .clicked()
        {
            self.disconnect();
        }
        let valid = connection_valid(&self.form);
        let enter = ui.input(|input| {
            input.key_pressed(egui::Key::Enter) && (!self.form.key || input.modifiers.command)
        }) && !egui::Popup::is_any_open(ctx)
            && (ctx.wants_keyboard_input() || ctx.memory(|memory| memory.focused().is_none()));
        let target = if !self.form.label.trim().is_empty() {
            self.form.label.trim().to_owned()
        } else if !self.form.host.trim().is_empty() {
            self.form.host.trim().to_owned()
        } else {
            "host".to_owned()
        };
        let clicked = l::connect(ui, rect, valid && !connecting, connecting, &target).clicked();
        if clicked || (enter && valid && !connecting) {
            self.connect(ctx);
        }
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
                    if let Some(profile) = self.profiles.first().cloned() {
                        self.apply_profile(profile);
                    }
                }
                Err(error) => self.error = Some(format!("Import failed: {error:#}")),
            }
        }
    }
    fn export_profiles(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("ssh-profiles.json")
            .save_file()
            && let Err(error) = serde_json::to_vec_pretty(&self.profiles)
                .map_err(anyhow::Error::from)
                .and_then(|bytes| std::fs::write(path, bytes).map_err(anyhow::Error::from))
        {
            self.error = Some(error.to_string());
        }
    }
}
fn connection_valid(form: &Form) -> bool {
    !form.host.trim().is_empty()
        && !form.username.trim().is_empty()
        && form.port.parse::<u16>().is_ok_and(|port| port > 0)
        && if form.key {
            !form.credentials.private_key.trim().is_empty()
        } else {
            !form.credentials.password.is_empty()
        }
}
/// Marker colours tying the host, user and port fields to the command preview.
fn field_markers(ui: &egui::Ui) -> (Color32, Color32, Color32) {
    let c = d::colors(ui);
    (
        c.green,
        c.blue,
        design::tone(ui, Color32::from_rgb(251, 191, 36)),
    )
}
fn ssh_preview(form: &Form) -> String {
    // Copyable display only; the backend authenticates directly, never via a shell.
    let quote = |value: &str| {
        if value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-:@".contains(c))
            && !value.is_empty()
        {
            value.to_owned()
        } else {
            format!("'{}'", value.replace('\'', "'\\''"))
        }
    };
    let host = if form.host.trim().is_empty() {
        "hostname"
    } else {
        form.host.trim()
    };
    let user = if form.username.trim().is_empty() {
        "root"
    } else {
        form.username.trim()
    };
    let port = if form.port.is_empty() {
        "22"
    } else {
        &form.port
    };
    format!(
        "ssh {} -p {}",
        quote(&format!("{user}@{host}")),
        quote(port)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ssh_preview_quotes_shell_characters_and_never_contains_credentials() {
        let mut form = Form {
            host: "[2001:db8::1]".into(),
            username: "root".into(),
            port: "2222".into(),
            ..Default::default()
        };
        form.credentials.password = "private-test-value".into();
        assert_eq!(ssh_preview(&form), "ssh 'root@[2001:db8::1]' -p 2222");
        form.host = "host'; whoami".into();
        assert_eq!(ssh_preview(&form), "ssh 'root@host'\\''; whoami' -p 2222");
        assert!(!ssh_preview(&form).contains(&form.credentials.password));
        form.port = "0".into();
        assert!(!connection_valid(&form));
        form.port = "65536".into();
        assert!(!connection_valid(&form));
        form.port = "22".into();
        assert!(connection_valid(&form));
        form.key = true;
        assert!(!connection_valid(&form));
        form.credentials.private_key = "synthetic-key".into();
        assert!(connection_valid(&form));
    }
}
