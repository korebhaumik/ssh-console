//! Network, process and security detail as terminal tables inside one titled
//! frame. Tabs sit in the top border; the report action stays pinned below the
//! independently scrolling content.
use super::*;
use design::tui;

/// Reference-pixel row pitch for table rows.
const ROW: f32 = 22.0;

impl Console {
    pub(super) fn host_radar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let p = rect.min;
        let width = rect.width() / w::SCALE;
        let height = rect.height() / w::SCALE;
        let frame = w::at(p, 0.0, 8.0, width, height - 8.0);
        tui::frame(ui, frame, c.surface, c.card_border);
        // Tabs are cut into the top border, like tmux windows.
        let size = w::px(12.0);
        let mut x = frame.left() + w::px(10.0);
        let tab_height = w::px(18.0);
        let strip = Rect::from_min_size(
            egui::pos2(x, frame.top() - tab_height / 2.0),
            Vec2::new(w::px(8.0), tab_height),
        );
        ui.painter().rect_filled(strip, 0.0, c.canvas);
        x += w::px(4.0);
        for (tab, label) in [
            (RadarTab::Network, "net"),
            (RadarTab::Processes, "procs"),
            (RadarTab::Security, "security"),
        ] {
            let tab_width = tui::text_width(ui, label, size) + w::px(14.0);
            let tab_rect = Rect::from_min_size(
                egui::pos2(x, frame.top() - tab_height / 2.0),
                Vec2::new(tab_width + w::px(4.0), tab_height),
            );
            ui.painter().rect_filled(tab_rect, 0.0, c.canvas);
            if tui::tab(
                ui,
                tab_rect.with_max_x(tab_rect.left() + tab_width),
                ("radar", label),
                label,
                self.radar_tab == tab,
                size,
            )
            .clicked()
            {
                self.radar_tab = tab;
            }
            x += tab_width + w::px(4.0);
        }
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let interface = details
            .and_then(|d| d.network.as_ref())
            .map(|n| n.interface.as_str())
            .unwrap_or("—");
        tui::title(
            ui,
            frame,
            tui::Edge::Right,
            w::px(10.0),
            &[(interface, c.green)],
            tui::mono(w::px(11.0)),
            c.canvas,
        );
        // The content scrolls independently so long socket/process lists keep the report action visible.
        let content = w::at(p, 14.0, 30.0, width - 28.0, height - 82.0);
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("radar-content")
                .max_rect(content),
            |ui| {
                ui.set_clip_rect(content.intersect(ui.clip_rect()));
                egui::ScrollArea::vertical()
                    .id_salt(("radar-scroll", self.radar_tab as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let width = ui.available_width() / w::SCALE;
                        let origin = ui.cursor().min;
                        match self.radar_tab {
                            RadarTab::Network => self.network_panel(ui, origin, width),
                            RadarTab::Processes => self.process_panel(ui, origin, width),
                            RadarTab::Security => self.security_panel(ui, origin, width),
                        }
                    });
            },
        );
        dashed(ui, w::at(p, 14.0, height - 46.0, width - 28.0, 1.0));
        // This panel shows the host-details snapshot, so it reports that cadence.
        use crate::ssh::{HOST_DETAILS_SECS, SECURITY_EVERY_POLLS};
        let sampler = if self.host_details_error.is_some() {
            "sampler: unavailable".to_owned()
        } else {
            format!("sampled every {HOST_DETAILS_SECS}s")
        };
        let detail = self.host_details_error.clone().unwrap_or_else(|| {
            format!(
                "Read-only Linux host snapshot every {HOST_DETAILS_SECS}s; \
                 firewall and fail2ban every {}s",
                HOST_DETAILS_SECS * SECURITY_EVERY_POLLS
            )
        });
        tui::text(
            ui,
            w::at(p, 14.0, height - 38.0, 200.0, 26.0),
            &sampler,
            tui::mono(w::px(11.0)),
            c.faint,
            false,
        )
        .on_hover_text(detail);
        let label = "report → shell";
        let report_width = tui::button_width(ui, None, label, size) / w::SCALE;
        if tui::button(
            ui,
            w::at(
                p,
                width - 14.0 - report_width,
                height - 38.0,
                report_width,
                24.0,
            ),
            "report",
            None,
            label,
            tui::Tone::Plain,
            size,
        )
        .on_hover_text("Run a read-only host report in the focused shell")
        .clicked()
        {
            self.quick_exec("printf '\\n--- HOST REPORT ---\\n'; uname -a; uptime; free -h; df -h /; ss -tulnp; ps -eo pid,user,pcpu,rss,comm --sort=-pcpu | head -12");
        }
    }
    fn network_panel(&mut self, ui: &mut egui::Ui, p: Pos2, width: f32) {
        let c = w::colors(ui);
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let network = details.and_then(|d| d.network.as_ref());
        let pending = details.is_none() && self.host_details_error.is_none();
        let size = w::px(12.0);
        // ↓ rx and ↑ tx sparklines, each scaled to its own recent peak.
        for (i, arrow, color, rate) in [
            (0, "↓", c.green, network.and_then(|n| n.rx_rate)),
            (1, "↑", c.blue, network.and_then(|n| n.tx_rate)),
        ] {
            let y = i as f32 * 24.0;
            tui::text(
                ui,
                w::at(p, 0.0, y, 16.0, 20.0),
                arrow,
                tui::bold(size),
                color,
                false,
            );
            let spark = w::at(p, 22.0, y + 2.0, width - 22.0 - 96.0, 16.0);
            let values: Vec<f64> = self
                .net_history
                .iter()
                .map(|(rx, tx)| if i == 0 { *rx } else { *tx })
                .collect();
            let peak = values.iter().copied().fold(1024.0, f64::max);
            if pending || (network.is_some() && rate.is_none()) {
                design::loading::skeleton(ui, spark.shrink2(Vec2::new(0.0, w::px(4.0))));
            } else {
                let scaled: Vec<f32> = values.iter().map(|v| (v / peak) as f32).collect();
                tui::spark(ui, spark, &scaled, color);
            }
            tui::text(
                ui,
                w::at(p, width - 92.0, y, 92.0, 20.0),
                &rate
                    .map(|r| format!("{}/s", traffic_bytes(r)))
                    .unwrap_or_else(|| if pending { String::new() } else { "—".into() }),
                tui::bold(size),
                if network.is_some() { c.white } else { c.muted },
                true,
            );
        }
        if !pending {
            tui::text(
                ui,
                w::at(p, 22.0, 48.0, width - 22.0, 16.0),
                &network
                    .map(|n| {
                        format!(
                            "{} in · {} out",
                            traffic_bytes(n.rx as f64),
                            traffic_bytes(n.tx as f64)
                        )
                    })
                    .unwrap_or_else(|| "Interface counters unavailable".into()),
                tui::mono(w::px(10.0)),
                c.faint,
                false,
            );
        }
        // `$ ss -tulnp` doubles as the command that reruns it in the shell.
        let count = details.map(|d| d.sockets.len()).unwrap_or(0);
        let command = "$ ss -tulnp";
        let command_width = tui::text_width(ui, command, size) / w::SCALE;
        let command_rect = w::at(p, 0.0, 76.0, command_width, 20.0);
        let run = ui
            .interact(
                command_rect,
                ui.id().with("inspect-sockets"),
                egui::Sense::click(),
            )
            .on_hover_text("Run ss -tulnp in the focused shell");
        tui::text(
            ui,
            command_rect,
            command,
            tui::mono(size),
            if run.hovered() { c.blue } else { c.muted },
            false,
        );
        let run_ss = run.clicked();
        rule(
            ui,
            w::at(
                p,
                command_width + 10.0,
                86.0,
                width - command_width - 44.0,
                1.0,
            ),
        );
        if !pending {
            tui::text(
                ui,
                w::at(p, width - 28.0, 76.0, 28.0, 20.0),
                &count.to_string(),
                tui::mono(size),
                c.muted,
                true,
            );
        }
        if pending {
            super::loading::socket_rows(ui, p, width);
            ui.allocate_rect(w::at(p, 0.0, 0.0, width, 220.0), egui::Sense::hover());
            if run_ss {
                self.quick_exec("ss -tulnp");
            }
            return;
        }
        let columns = [(0.0, "PROTO"), (48.0, "PORT"), (102.0, "PROCESS")];
        let header_y = 102.0;
        for (x, name) in columns {
            tui::text(
                ui,
                w::at(p, x, header_y, 80.0, 18.0),
                name,
                tui::mono(w::px(10.0)),
                c.dim,
                false,
            );
        }
        tui::text(
            ui,
            w::at(p, width - 110.0, header_y, 110.0, 18.0),
            "ADDR",
            tui::mono(w::px(10.0)),
            c.dim,
            true,
        );
        if let Some(error) = self
            .host_details_error
            .as_deref()
            .filter(|_| details.is_none())
            .or_else(|| details.and_then(|d| d.sockets_error.as_deref()))
        {
            tui::text(
                ui,
                w::at(p, 0.0, 124.0, width, ROW),
                error,
                tui::mono(w::px(11.0)),
                c.muted,
                false,
            );
        } else if count == 0 {
            tui::text(
                ui,
                w::at(p, 0.0, 124.0, width, ROW),
                if details.is_some() {
                    "No listening sockets reported"
                } else {
                    "Host snapshot unavailable"
                },
                tui::mono(w::px(11.0)),
                c.muted,
                false,
            );
        }
        if let Some(details) = details {
            for (i, socket) in details.sockets.iter().enumerate() {
                let y = 124.0 + i as f32 * ROW;
                tui::text(
                    ui,
                    w::at(p, 0.0, y, 44.0, ROW),
                    &socket.protocol,
                    tui::mono(size),
                    c.faint,
                    false,
                );
                tui::text(
                    ui,
                    w::at(p, 48.0, y, 50.0, ROW),
                    &socket.port,
                    tui::mono(size),
                    c.selected_text,
                    false,
                );
                tui::text(
                    ui,
                    w::at(p, 102.0, y, width - 220.0, ROW),
                    &socket.process,
                    tui::mono(size),
                    c.text,
                    false,
                );
                tui::text(
                    ui,
                    w::at(p, width - 114.0, y, 114.0, ROW),
                    &socket.address,
                    tui::mono(size),
                    c.faint,
                    true,
                );
            }
        }
        ui.allocate_rect(
            w::at(p, 0.0, 0.0, width, (124.0 + count as f32 * ROW).max(150.0)),
            egui::Sense::hover(),
        );
        if run_ss {
            self.quick_exec("ss -tulnp");
        }
    }
    fn process_panel(&self, ui: &mut egui::Ui, p: Pos2, width: f32) {
        let c = w::colors(ui);
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let size = w::px(12.0);
        let small = tui::mono(w::px(10.0));
        tui::text(
            ui,
            w::at(p, 0.0, 0.0, width, 20.0),
            "$ ps --sort=-pcpu",
            tui::mono(size),
            c.muted,
            false,
        );
        for (x, name, right) in [
            (0.0, "PID", false),
            (64.0, "USER", false),
            (132.0, "COMMAND", false),
        ] {
            tui::text(
                ui,
                w::at(p, x, 26.0, 80.0, 18.0),
                name,
                small.clone(),
                c.dim,
                right,
            );
        }
        tui::text(
            ui,
            w::at(p, width - 130.0, 26.0, 60.0, 18.0),
            "CPU",
            small.clone(),
            c.dim,
            true,
        );
        tui::text(
            ui,
            w::at(p, width - 64.0, 26.0, 64.0, 18.0),
            "RSS",
            small,
            c.dim,
            true,
        );
        if let Some(error) = details.and_then(|d| d.processes_error.as_deref()) {
            tui::text(
                ui,
                w::at(p, 0.0, 48.0, width, ROW),
                error,
                tui::mono(w::px(11.0)),
                c.muted,
                false,
            );
        } else if let Some(details) = details {
            for (i, process) in details.processes.iter().enumerate() {
                let y = 48.0 + i as f32 * ROW;
                tui::text(
                    ui,
                    w::at(p, 0.0, y, 60.0, ROW),
                    &process.pid.to_string(),
                    tui::mono(size),
                    c.faint,
                    false,
                );
                tui::text(
                    ui,
                    w::at(p, 64.0, y, 64.0, ROW),
                    &process.user,
                    tui::mono(size),
                    c.muted,
                    false,
                );
                tui::text(
                    ui,
                    w::at(p, 132.0, y, width - 270.0, ROW),
                    &process.name,
                    tui::mono(size),
                    c.text,
                    false,
                );
                tui::text(
                    ui,
                    w::at(p, width - 130.0, y, 60.0, ROW),
                    &format!("{:.1}%", process.cpu),
                    tui::mono(size),
                    c.green,
                    true,
                );
                tui::text(
                    ui,
                    w::at(p, width - 64.0, y, 64.0, ROW),
                    &bytes(process.rss),
                    tui::mono(size),
                    c.muted,
                    true,
                );
            }
        } else if let Some(error) = &self.host_details_error {
            tui::text(
                ui,
                w::at(p, 0.0, 48.0, width, ROW),
                "Process snapshot unavailable",
                tui::mono(w::px(11.0)),
                c.muted,
                false,
            )
            .on_hover_text(error);
        } else {
            super::loading::process_rows(ui, p, width);
            ui.allocate_rect(w::at(p, 0.0, 0.0, width, 160.0), egui::Sense::hover());
            return;
        }
        ui.allocate_rect(
            w::at(
                p,
                0.0,
                0.0,
                width,
                48.0 + details.map(|d| d.processes.len()).unwrap_or(1) as f32 * ROW,
            ),
            egui::Sense::hover(),
        );
    }
    fn security_panel(&self, ui: &mut egui::Ui, p: Pos2, width: f32) {
        let c = w::colors(ui);
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let size = w::px(12.0);
        tui::text(
            ui,
            w::at(p, 0.0, 0.0, width, 20.0),
            "# session & host security",
            tui::mono(size),
            c.muted,
            false,
        );
        let host_value = |value: Option<&String>| {
            value.cloned().unwrap_or_else(|| {
                if self.host_details_error.is_some() {
                    "Unavailable".into()
                } else {
                    String::new()
                }
            })
        };
        let rows = [
            ("cipher", self.ssh_details.cipher.clone()),
            ("host key", self.ssh_details.fingerprint.clone()),
            ("ufw", host_value(details.map(|d| &d.firewall))),
            ("fail2ban", host_value(details.map(|d| &d.fail2ban))),
        ];
        for (i, (label, value)) in rows.into_iter().enumerate() {
            let y = 30.0 + i as f32 * 46.0;
            tui::text(
                ui,
                w::at(p, 0.0, y, width, 18.0),
                label,
                tui::mono(w::px(10.0)),
                c.faint,
                false,
            );
            let value_rect = w::at(p, 0.0, y + 18.0, width, 20.0);
            if value.is_empty() {
                design::loading::skeleton(
                    ui,
                    value_rect.shrink2(Vec2::new(0.0, w::px(6.0))).with_max_x(
                        value_rect.left()
                            + w::px(if label == "host key" { 220.0 } else { 150.0 })
                                .min(value_rect.width()),
                    ),
                );
            } else {
                let first_line = value.lines().next().unwrap_or_default();
                tui::text(ui, value_rect, first_line, tui::mono(size), c.text, false)
                    .on_hover_text(&value);
            }
            dashed(ui, w::at(p, 0.0, y + 42.0, width, 1.0));
            if label == "host key"
                && !self.ssh_details.fingerprint.is_empty()
                && ui
                    .interact(
                        w::at(p, 0.0, y, width, 40.0),
                        ui.id().with("copy-fingerprint"),
                        egui::Sense::click(),
                    )
                    .on_hover_text("Copy pinned SHA-256 host fingerprint")
                    .clicked()
            {
                ui.ctx().copy_text(value);
            }
        }
        ui.allocate_rect(w::at(p, 0.0, 0.0, width, 220.0), egui::Sense::hover());
    }
}

/// A dashed horizontal rule across `rect`, used between table sections.
pub(super) fn dashed(ui: &egui::Ui, rect: Rect) {
    let color = w::colors(ui).border;
    let mut x = rect.left();
    while x < rect.right() {
        let end = (x + w::px(4.0)).min(rect.right());
        ui.painter()
            .hline(x..=end, rect.top(), Stroke::new(1.0_f32, color));
        x += w::px(7.0);
    }
}

/// A solid hairline across `rect`.
fn rule(ui: &egui::Ui, rect: Rect) {
    ui.painter().hline(
        rect.x_range(),
        rect.top(),
        Stroke::new(1.0_f32, w::colors(ui).border),
    );
}
