use super::*;
impl Console {
    pub(super) fn host_radar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let p = rect.min;
        let width = rect.width() / w::SCALE;
        let height = rect.height() / w::SCALE;
        d::panel(ui, rect, c.surface, c.border, w::px(6.0));
        for (x, bw, tab, icon, label) in [
            (
                14.0,
                109.0,
                RadarTab::Network,
                Icon::Activity,
                "Net & Ports",
            ),
            (129.0, 95.0, RadarTab::Processes, Icon::Layers, "Processes"),
            (230.0, 88.0, RadarTab::Security, Icon::Shield, "Security"),
        ] {
            if w::button(
                ui,
                w::at(p, x, 14.0, bw, 26.0),
                label,
                Some(icon),
                label,
                if self.radar_tab == tab {
                    Kind::Selected
                } else {
                    Kind::Ghost
                },
            )
            .clicked()
            {
                self.radar_tab = tab;
            }
        }
        let details = self.host_details.as_ref().map(|(d, _)| d);
        w::label(
            ui,
            w::at(p, width - 68.0, 14.0, 54.0, 26.0),
            details
                .and_then(|d| d.network.as_ref())
                .map(|n| format!("● {}", n.interface))
                .unwrap_or_else(|| "—".into()),
            10.0,
            c.green,
        );
        w::line(ui, w::at(p, 14.0, 0.0, width - 28.0, height), 50.0);
        // The content scrolls independently so long socket/process lists keep the report action visible.
        let content = w::at(p, 14.0, 62.0, width - 28.0, height - 118.0);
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
        w::line(ui, w::at(p, 14.0, 0.0, width - 28.0, height), height - 53.0);
        // This panel shows the host-details snapshot, so it reports that cadence.
        use crate::ssh::{HOST_DETAILS_SECS, SECURITY_EVERY_POLLS};
        let sampler = if self.host_details_error.is_some() {
            "Sampler: unavailable".to_owned()
        } else {
            format!("Sampler: every {HOST_DETAILS_SECS}s")
        };
        let detail = self.host_details_error.clone().unwrap_or_else(|| {
            format!(
                "Read-only Linux host snapshot every {HOST_DETAILS_SECS}s; \
                 firewall and fail2ban every {}s",
                HOST_DETAILS_SECS * SECURITY_EVERY_POLLS
            )
        });
        w::label(
            ui,
            w::at(p, 14.0, height - 40.0, 170.0, 26.0),
            sampler,
            10.0,
            c.faint,
        )
        .on_hover_text(detail);
        if w::button(
            ui,
            w::at(p, width - 221.0, height - 40.0, 207.0, 26.0),
            "report",
            Some(Icon::Terminal),
            "Dump report to terminal",
            Kind::Default,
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
        let cw = (width - 10.0) / 2.0;
        for (i, label, color, rate, total) in [
            (
                0,
                "INGRESS (RX)",
                c.green,
                network.and_then(|n| n.rx_rate),
                network.map(|n| n.rx),
            ),
            (
                1,
                "EGRESS (TX)",
                c.blue,
                network.and_then(|n| n.tx_rate),
                network.map(|n| n.tx),
            ),
        ] {
            let rect = w::at(p, i as f32 * (cw + 10.0), 0.0, cw, 78.0);
            w::panel(ui, rect, c.recessed);
            w::label(
                ui,
                w::at(rect.min, 10.0, 8.0, cw - 36.0, 18.0),
                label,
                10.0,
                c.muted,
            );
            w::glyph(
                ui,
                w::at(rect.min, cw - 22.0, 8.0, 12.0, 18.0),
                if i == 0 {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronUp
                },
                12.0,
                color,
            );
            if pending || (network.is_some() && rate.is_none()) {
                design::loading::skeleton(
                    ui,
                    w::at(rect.min, 10.0, 33.0, (cw - 20.0) * 0.62, 15.0),
                );
            } else {
                w::strong(
                    ui,
                    w::at(rect.min, 10.0, 29.0, cw - 20.0, 22.0),
                    rate.map(|r| format!("{}/s", traffic_bytes(r)))
                        .unwrap_or_else(|| "Unavailable".into()),
                    14.0,
                    if network.is_some() { color } else { c.muted },
                );
            }
            if pending {
                design::loading::skeleton(ui, w::at(rect.min, 10.0, 59.0, (cw - 20.0) * 0.75, 6.0));
            } else {
                w::label(
                    ui,
                    w::at(rect.min, 10.0, 52.0, cw - 20.0, 18.0),
                    total
                        .map(|n| format!("Total: {}", traffic_bytes(n as f64)))
                        .unwrap_or_else(|| "Total: —".into()),
                    10.0,
                    c.faint,
                );
            }
        }
        let count = details.map(|d| d.sockets.len()).unwrap_or(0);
        w::label(
            ui,
            w::at(p, 0.0, 90.0, width - 150.0, 22.0),
            if pending {
                "LISTENING SOCKETS".into()
            } else {
                format!("LISTENING SOCKETS ({count})")
            },
            10.0,
            c.muted,
        );
        if w::button(
            ui,
            w::at(p, width - 145.0, 90.0, 145.0, 22.0),
            "inspect-sockets",
            None,
            "inspect in shell →",
            Kind::Ghost,
        )
        .clicked()
        {
            self.quick_exec("ss -tulnp");
        }
        let details = self.host_details.as_ref().map(|(d, _)| d);
        if pending {
            super::loading::socket_rows(ui, p, width);
            ui.allocate_rect(w::at(p, 0.0, 0.0, width, 260.0), egui::Sense::hover());
            return;
        }
        if let Some(error) = self
            .host_details_error
            .as_deref()
            .filter(|_| details.is_none())
            .or_else(|| details.and_then(|d| d.sockets_error.as_deref()))
        {
            w::label(
                ui,
                w::at(p, 10.0, 122.0, width - 20.0, 28.0),
                error,
                11.0,
                c.muted,
            )
            .on_hover_text(error);
        } else if count == 0 {
            w::label(
                ui,
                w::at(p, 10.0, 122.0, width - 20.0, 28.0),
                if details.is_some() {
                    "No listening sockets reported"
                } else {
                    "Host snapshot unavailable"
                },
                11.0,
                c.muted,
            );
        }
        if let Some(details) = details {
            let table = w::at(p, 0.0, 112.0, width, details.sockets.len() as f32 * 29.0);
            if !details.sockets.is_empty() {
                w::panel(ui, table, c.recessed);
            }
            for (i, socket) in details.sockets.iter().enumerate() {
                let y = 112.0 + i as f32 * 29.0;
                if i > 0 {
                    w::line(ui, w::at(p, 0.0, y, width, 29.0), 0.0);
                }
                let badge = w::at(
                    p,
                    10.0,
                    y + 7.0,
                    if socket.port.len() >= 4 { 44.0 } else { 38.0 },
                    16.0,
                );
                d::panel(
                    ui,
                    badge,
                    c.blue.gamma_multiply(0.08),
                    c.blue.gamma_multiply(0.25),
                    w::px(3.0),
                );
                w::label(
                    ui,
                    badge.shrink2(Vec2::new(w::px(5.0), 0.0)),
                    format!(":{}", socket.port),
                    10.0,
                    c.blue,
                );
                w::label(
                    ui,
                    w::at(p, 61.0, y, width * 0.43 - 61.0, 29.0),
                    &socket.process,
                    11.0,
                    c.text,
                );
                let address = format!("{} • {}", socket.address, socket.protocol);
                w::label(
                    ui,
                    w::at(p, width * 0.47, y, width * 0.53 - 10.0, 29.0),
                    &address,
                    10.0,
                    c.faint,
                )
                .on_hover_text(address);
            }
        }
        ui.allocate_rect(
            w::at(p, 0.0, 0.0, width, (112.0 + count as f32 * 29.0).max(152.0)),
            egui::Sense::hover(),
        );
    }
    fn process_panel(&self, ui: &mut egui::Ui, p: Pos2, width: f32) {
        let c = w::colors(ui);
        let details = self.host_details.as_ref().map(|(d, _)| d);
        w::label(
            ui,
            w::at(p, 0.0, 0.0, width - 120.0, 22.0),
            "TOP PROCESSES",
            10.0,
            c.muted,
        );
        w::label(
            ui,
            w::at(p, width - 90.0, 0.0, 90.0, 22.0),
            "CPU / MEM",
            10.0,
            c.faint,
        );
        if let Some(error) = details.and_then(|d| d.processes_error.as_deref()) {
            w::label(
                ui,
                w::at(p, 10.0, 38.0, width - 20.0, 30.0),
                error,
                11.0,
                c.muted,
            )
            .on_hover_text(error);
        } else if let Some(details) = details {
            for (i, process) in details.processes.iter().enumerate() {
                let rect = w::at(p, 0.0, 30.0 + i as f32 * 56.0, width, 50.0);
                w::panel(ui, rect, c.recessed);
                w::label(
                    ui,
                    w::at(rect.min, 10.0, 5.0, width - 128.0, 20.0),
                    &process.name,
                    12.0,
                    c.text,
                );
                w::label(
                    ui,
                    w::at(rect.min, 10.0, 25.0, width - 128.0, 18.0),
                    format!("PID {} • {}", process.pid, process.user),
                    10.0,
                    c.faint,
                );
                w::label(
                    ui,
                    w::at(rect.min, width - 105.0, 5.0, 95.0, 20.0),
                    format!("{:.1}% CPU", process.cpu),
                    11.0,
                    c.green,
                );
                w::label(
                    ui,
                    w::at(rect.min, width - 105.0, 25.0, 95.0, 18.0),
                    bytes(process.rss),
                    10.0,
                    c.muted,
                );
            }
        } else if let Some(error) = &self.host_details_error {
            w::label(
                ui,
                w::at(p, 0.0, 32.0, width, 24.0),
                "Process snapshot unavailable",
                11.0,
                c.muted,
            )
            .on_hover_text(error);
        } else {
            super::loading::process_rows(ui, p, width);
            ui.allocate_rect(w::at(p, 0.0, 0.0, width, 230.0), egui::Sense::hover());
            return;
        }
        ui.allocate_rect(
            w::at(
                p,
                0.0,
                0.0,
                width,
                30.0 + details.map(|d| d.processes.len()).unwrap_or(1) as f32 * 56.0,
            ),
            egui::Sense::hover(),
        );
    }
    fn security_panel(&self, ui: &mut egui::Ui, p: Pos2, width: f32) {
        let c = w::colors(ui);
        let details = self.host_details.as_ref().map(|(d, _)| d);
        w::label(
            ui,
            w::at(p, 0.0, 0.0, width, 22.0),
            "SESSION & HOST SECURITY",
            10.0,
            c.muted,
        );
        let blank = |s: &str| {
            if s.is_empty() {
                String::new()
            } else {
                s.to_string()
            }
        };
        let rows = [
            ("Cipher", blank(&self.ssh_details.cipher)),
            ("Host key", blank(&self.ssh_details.fingerprint)),
            (
                "UFW",
                details.map(|d| d.firewall.clone()).unwrap_or_else(|| {
                    if self.host_details_error.is_some() {
                        "Unavailable".into()
                    } else {
                        String::new()
                    }
                }),
            ),
            (
                "Fail2ban",
                details.map(|d| d.fail2ban.clone()).unwrap_or_else(|| {
                    if self.host_details_error.is_some() {
                        "Unavailable".into()
                    } else {
                        String::new()
                    }
                }),
            ),
        ];
        for (i, (label, value)) in rows.into_iter().enumerate() {
            let rect = w::at(p, 0.0, 32.0 + i as f32 * 57.0, width, 51.0);
            w::panel(ui, rect, c.recessed);
            w::label(
                ui,
                w::at(rect.min, 10.0, 3.0, width - 20.0, 18.0),
                label,
                10.0,
                c.faint,
            );
            let value_rect = w::at(rect.min, 10.0, 23.0, width - 20.0, 22.0);
            if value.is_empty() {
                design::loading::skeleton(
                    ui,
                    value_rect.shrink2(Vec2::new(0.0, w::px(7.0))).with_max_x(
                        value_rect.left()
                            + w::px(if label == "Host key" { 220.0 } else { 150.0 })
                                .min(value_rect.width()),
                    ),
                );
            } else {
                w::label(ui, value_rect, &value, 11.0, c.text).on_hover_text(&value);
            }
            if label == "Host key"
                && !self.ssh_details.fingerprint.is_empty()
                && ui
                    .interact(rect, ui.id().with("copy-fingerprint"), egui::Sense::click())
                    .on_hover_text("Copy pinned SHA-256 host fingerprint")
                    .clicked()
            {
                ui.ctx().copy_text(value);
            }
        }
        ui.allocate_rect(w::at(p, 0.0, 0.0, width, 260.0), egui::Sense::hover());
    }
}
