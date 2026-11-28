//! btop-style host matrix: one titled frame with cpu, memory, swap and disk as
//! labelled rows of cell meters. Values stay explicit: `—` when a reading is
//! missing, never a zero.
use super::*;
use design::tui;

/// Height of the matrix in reference pixels, including the border title.
pub(super) const MATRIX_HEIGHT: f32 = 236.0;
/// Cached memory, drawn after used memory in the same meter.
const CACHE: Color32 = Color32::from_rgb(30, 113, 145);

impl Console {
    pub(super) fn host_matrix(&self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let p = rect.min;
        let width = rect.width() / w::SCALE;
        let frame = w::at(p, 0.0, 8.0, width, MATRIX_HEIGHT - 12.0);
        tui::frame(ui, frame, c.surface, c.card_border);
        tui::title(
            ui,
            frame,
            tui::Edge::Left,
            w::px(10.0),
            &[("host telemetry", c.text)],
            tui::bold(w::px(12.0)),
            c.canvas,
        );
        let stale = self.metrics_error.is_some()
            || (self.metrics.is_some() && self.host_details_error.is_some());
        let (status, color) = if stale {
            (
                if self.metrics.is_some() {
                    "● stale"
                } else {
                    "● unavailable"
                },
                design::tone(ui, RED),
            )
        } else if self.metrics.is_some() {
            ("● healthy", c.green)
        } else {
            ("● syncing…", c.blue)
        };
        let badge = tui::title(
            ui,
            frame,
            tui::Edge::Right,
            w::px(10.0),
            &[(status, color)],
            tui::mono(w::px(11.0)),
            c.canvas,
        );
        ui.interact(
            badge,
            ui.id().with("telemetry-status"),
            egui::Sense::hover(),
        )
        .on_hover_text(
            self.metrics_error
                .as_deref()
                .or(self.host_details_error.as_deref())
                .unwrap_or("CPU and memory sampled every 3 seconds"),
        );
        let Some(m) = &self.metrics else {
            super::loading::metrics(ui, rect, self.metrics_error.as_deref());
            return;
        };
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let size = w::px(12.0);
        let small = w::px(10.0);
        let subtitle = format!(
            "up {} · {} {} · load {:.2} {:.2} {:.2}",
            uptime(m.uptime),
            m.cpus,
            if m.cpus == 1 { "core" } else { "cores" },
            m.load[0],
            m.load[1],
            m.load[2],
        );
        tui::text(
            ui,
            w::at(p, 14.0, 22.0, width - 28.0, 20.0),
            &subtitle,
            tui::mono(small),
            c.faint,
            false,
        );
        // Each row: name, meter or sparkline, value; an optional caption below.
        let meter_x = 50.0;
        let value_w = 64.0;
        let meter_w = width - meter_x - value_w - 24.0;
        let row = |ui: &mut egui::Ui, y: f32, name: &str, value: &str, strong: bool| {
            tui::text(
                ui,
                w::at(p, 14.0, y, 36.0, 20.0),
                name,
                tui::mono(size),
                c.muted,
                false,
            );
            tui::text(
                ui,
                w::at(p, width - value_w - 14.0, y, value_w, 20.0),
                value,
                if strong {
                    tui::bold(size)
                } else {
                    tui::mono(size)
                },
                if strong { c.white } else { c.faint },
                true,
            );
        };
        let caption = |ui: &mut egui::Ui, y: f32, text: &str| {
            tui::text(
                ui,
                w::at(p, meter_x, y, meter_w + value_w, 16.0),
                text,
                tui::mono(small),
                c.faint,
                false,
            );
        };
        // cpu: one cell per sample, newest on the right.
        row(ui, 50.0, "cpu", &format!("{:.1}%", m.cpu), true);
        let history: Vec<f32> = self
            .cpu_history
            .iter()
            .map(|n| (*n / 100.0) as f32)
            .collect();
        tui::spark(ui, w::at(p, meter_x, 51.0, meter_w, 18.0), &history, c.blue);
        caption(
            ui,
            72.0,
            &format!("{} samples · every 3s", self.cpu_history.len()),
        );
        // mem: used, then cache, in one stacked meter.
        let cache = details.and_then(|d| d.cache_bytes);
        match &m.mem {
            Some(mem) if mem.total > 0.0 => {
                row(ui, 98.0, "mem", &format!("{:.1}%", mem.pct), true);
                let used = mem.used / mem.total;
                let cached = cache
                    .map(|n| (n / mem.total).min(1.0 - used.min(1.0)))
                    .unwrap_or(0.0);
                tui::meter_segments(
                    ui,
                    w::at(p, meter_x, 103.0, meter_w, 10.0),
                    &[(used, c.blue), (cached, CACHE)],
                );
                caption(
                    ui,
                    120.0,
                    &format!(
                        "{} used{} · {} free",
                        bytes(mem.used),
                        cache
                            .map(|n| format!(" · {} cache", bytes(n)))
                            .unwrap_or_default(),
                        bytes(mem.available)
                    ),
                );
            }
            _ => {
                row(ui, 98.0, "mem", "—", false);
                tui::meter(ui, w::at(p, meter_x, 103.0, meter_w, 10.0), 0.0, c.blue);
            }
        }
        let swap = details.and_then(|d| d.swap_pct);
        row(
            ui,
            144.0,
            "swp",
            &swap
                .map(|n| format!("{n:.1}%"))
                .unwrap_or_else(|| "—".into()),
            swap.is_some_and(|n| n > 0.0),
        );
        tui::meter(
            ui,
            w::at(p, meter_x, 149.0, meter_w, 10.0),
            swap.unwrap_or(0.0) / 100.0,
            c.green,
        );
        match &m.disk {
            Some(disk) => {
                row(ui, 170.0, "dsk", &format!("{:.1}%", disk.pct), true);
                tui::meter(
                    ui,
                    w::at(p, meter_x, 175.0, meter_w, 10.0),
                    disk.pct / 100.0,
                    c.blue,
                );
                caption(
                    ui,
                    192.0,
                    &format!(
                        "{}{} free of {} · inodes {}",
                        details
                            .map(|d| format!("{} {} · ", d.disk_device, d.disk_format))
                            .unwrap_or_default(),
                        traffic_bytes(disk.available),
                        traffic_bytes(disk.total),
                        details.map(|d| d.inode_pct.as_str()).unwrap_or("—"),
                    ),
                );
            }
            None => {
                row(ui, 170.0, "dsk", "—", false);
                tui::meter(ui, w::at(p, meter_x, 175.0, meter_w, 10.0), 0.0, c.blue);
                caption(ui, 192.0, "Disk usage unavailable");
            }
        }
    }
}
