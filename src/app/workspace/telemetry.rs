use super::*;
impl Console {
    pub(super) fn host_matrix(&self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let p = rect.min;
        let width = rect.width() / w::SCALE;
        d::panel(ui, rect, c.surface, c.border, w::px(6.0));
        ui.painter()
            .circle_filled(p + Vec2::new(w::px(18.0), w::px(23.0)), w::px(4.0), c.blue);
        w::strong(
            ui,
            w::at(p, 30.0, 12.0, 200.0, 22.0),
            "HOST TELEMETRY",
            11.0,
            c.text,
        );
        let stale = self.metrics_error.is_some()
            || (self.metrics.is_some() && self.host_details_error.is_some());
        let (status, color) = if stale {
            (
                if self.metrics.is_some() {
                    "Stale"
                } else {
                    "Unavailable"
                },
                design::tone(ui, RED),
            )
        } else if self.metrics.is_some() {
            ("Healthy", c.green)
        } else {
            ("Syncing", c.blue)
        };
        let pending = self.metrics.is_none() && !stale;
        let badge_width = if pending || status == "Unavailable" {
            90.0
        } else {
            60.0
        };
        let badge = w::at(p, width - badge_width - 14.0, 22.0, badge_width, 20.0);
        d::panel(
            ui,
            badge,
            color.gamma_multiply(0.08),
            color.gamma_multiply(0.25),
            w::px(3.0),
        );
        if pending {
            design::loading::status(
                ui,
                badge.shrink2(Vec2::new(w::px(6.0), 0.0)),
                status,
                w::font(10.0),
                c.blue,
            );
        } else {
            w::label(
                ui,
                badge.shrink2(Vec2::new(w::px(8.0), 0.0)),
                status,
                10.0,
                color,
            )
            .on_hover_text(
                self.metrics_error
                    .as_deref()
                    .or(self.host_details_error.as_deref())
                    .unwrap_or("Host sampling every 3 seconds"),
            );
        }
        let details = self.host_details.as_ref().map(|(d, _)| d);
        let subtitle = self
            .metrics
            .as_ref()
            .map(|m| {
                format!(
                    "up {} • {}{}",
                    uptime(m.uptime),
                    m.hostname,
                    details
                        .map(|d| format!(" • {}", d.kernel))
                        .unwrap_or_default()
                )
            })
            .unwrap_or_else(|| {
                if self.metrics_error.is_some() {
                    "Unable to read host metrics"
                } else {
                    "Collecting the first host snapshot"
                }
                .into()
            });
        w::label(
            ui,
            w::at(p, 14.0, 34.0, width - 100.0, 18.0),
            subtitle,
            11.0,
            c.muted,
        );
        let gap = 10.0;
        let cw = (width - 28.0 - gap) / 2.0;
        let cpu = w::at(p, 14.0, 62.0, cw, 168.0);
        let memory = w::at(p, 24.0 + cw, 62.0, cw, 168.0);
        w::panel(ui, cpu, c.recessed);
        w::panel(ui, memory, c.recessed);
        let Some(m) = &self.metrics else {
            super::loading::metrics(ui, rect, self.metrics_error.as_deref());
            return;
        };
        w::label(
            ui,
            w::at(cpu.min, 12.0, 10.0, cw - 40.0, 20.0),
            format!(
                "CPU • {} {}",
                m.cpus,
                if m.cpus == 1 { "CORE" } else { "CORES" }
            ),
            10.0,
            c.muted,
        );
        w::glyph(
            ui,
            w::at(cpu.min, cw - 28.0, 10.0, 16.0, 20.0),
            Icon::Cpu,
            14.0,
            c.blue,
        );
        w::strong(
            ui,
            w::at(cpu.min, 12.0, 33.0, cw - 24.0, 28.0),
            format!("{:.1}%", m.cpu),
            20.0,
            c.white,
        );
        let chart = w::at(cpu.min, 12.0, 80.0, cw - 24.0, 22.0);
        let points: Vec<_> = self
            .cpu_history
            .iter()
            .enumerate()
            .map(|(i, n)| {
                egui::pos2(
                    chart.left() + i as f32 * chart.width() / 39.0,
                    chart.bottom() - (*n as f32 / 100.0).clamp(0.0, 1.0) * chart.height(),
                )
            })
            .collect();
        if points.len() > 1 {
            ui.painter().add(egui::Shape::line(
                points.clone(),
                Stroke::new(w::px(1.7), c.blue),
            ));
            // A thin translucent band anchors the sparkline without masking the trace.
            ui.painter().rect_filled(
                Rect::from_min_max(
                    chart.left_bottom() - Vec2::new(0.0, w::px(2.0)),
                    chart.right_bottom(),
                ),
                0.0,
                c.blue.gamma_multiply(0.08),
            );
        }
        let inner = w::at(cpu.min, 12.0, 0.0, cw - 24.0, 168.0);
        w::line(ui, inner, 114.0);
        let col = (cw - 24.0) / 3.0;
        for (i, name) in ["1M", "5M", "15M"].into_iter().enumerate() {
            w::label(
                ui,
                w::at(cpu.min, 12.0 + i as f32 * col, 121.0, col, 18.0),
                name,
                10.0,
                c.faint,
            );
            w::label(
                ui,
                w::at(cpu.min, 12.0 + i as f32 * col, 138.0, col, 18.0),
                format!("{:.2}", m.load[i]),
                10.0,
                c.text,
            );
        }
        w::label(
            ui,
            w::at(memory.min, 12.0, 10.0, cw - 40.0, 20.0),
            "MEMORY",
            10.0,
            c.muted,
        );
        w::glyph(
            ui,
            w::at(memory.min, cw - 28.0, 10.0, 16.0, 20.0),
            Icon::MemoryStick,
            14.0,
            c.green,
        );
        w::strong(
            ui,
            w::at(memory.min, 12.0, 33.0, cw - 24.0, 28.0),
            m.mem
                .as_ref()
                .map(|m| format!("{:.1}%", m.pct))
                .unwrap_or_else(|| "—".into()),
            20.0,
            c.white,
        );
        let bar = w::at(memory.min, 12.0, 72.0, cw - 24.0, 8.0);
        let cache = details.and_then(|d| d.cache_bytes);
        if let Some(mem) = &m.mem {
            w::bar(ui, bar, mem.used / mem.total, c.blue);
            if let Some(cache) = cache
                && mem.total > 0.0
                && mem.total.is_finite()
                && mem.used.is_finite()
            {
                let start = (mem.used / mem.total).clamp(0.0, 1.0) as f32;
                let frac = (cache / mem.total).clamp(0.0, 1.0 - start as f64) as f32;
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        bar.min + Vec2::new(bar.width() * start, 0.0),
                        Vec2::new(bar.width() * frac, bar.height()),
                    ),
                    0.0,
                    Color32::from_rgb(30, 113, 145),
                );
            }
            w::label(
                ui,
                w::at(memory.min, 12.0, 121.0, cw - 24.0, 18.0),
                format!("{} used", bytes(mem.used)),
                10.0,
                c.text,
            );
            w::label(
                ui,
                w::at(memory.min, 12.0, 138.0, cw - 24.0, 18.0),
                format!("of {} • {} free", bytes(mem.total), bytes(mem.available)),
                10.0,
                c.faint,
            );
        } else {
            w::bar(ui, bar, 0.0, c.blue);
        }
        w::label(
            ui,
            w::at(memory.min, 12.0, 85.0, 50.0, 20.0),
            "● Used",
            10.0,
            c.blue,
        );
        w::label(
            ui,
            w::at(memory.min, 78.0, 85.0, 60.0, 20.0),
            "● Cache",
            10.0,
            c.muted,
        );
        let swap = details
            .and_then(|d| d.swap_pct)
            .map(|n| format!("Swap {n:.0}%"))
            .unwrap_or_else(|| "Swap —".into());
        w::label(
            ui,
            w::at(memory.min, cw - 68.0, 85.0, 58.0, 20.0),
            swap,
            10.0,
            c.green,
        );
        w::line(ui, w::at(memory.min, 12.0, 0.0, cw - 24.0, 168.0), 114.0);
        let disk = w::at(p, 14.0, 242.0, width - 28.0, 83.0);
        w::panel(ui, disk, c.recessed);
        let device = details
            .map(|d| format!("DISK {}  {}", d.disk_device, d.disk_format))
            .unwrap_or_else(|| "DISK /".into());
        w::label(
            ui,
            w::at(disk.min, 12.0, 10.0, width - 126.0, 22.0),
            device,
            10.0,
            c.blue,
        );
        w::strong(
            ui,
            w::at(disk.min, width - 82.0, 10.0, 42.0, 22.0),
            m.disk
                .as_ref()
                .map(|d| format!("{:.1}%", d.pct))
                .unwrap_or_else(|| "—".into()),
            14.0,
            c.text,
        );
        w::bar(
            ui,
            w::at(disk.min, 12.0, 41.0, width - 52.0, 6.0),
            m.disk.as_ref().map(|d| d.pct / 100.0).unwrap_or(0.0),
            c.blue,
        );
        let value = m
            .disk
            .as_ref()
            .map(|d| {
                format!(
                    "{} used • {} free of {}",
                    traffic_bytes(d.used),
                    traffic_bytes(d.available),
                    traffic_bytes(d.total)
                )
            })
            .unwrap_or_else(|| "Disk usage unavailable".into());
        w::label(
            ui,
            w::at(disk.min, 12.0, 53.0, width - 150.0, 20.0),
            value,
            10.0,
            c.muted,
        );
        w::label(
            ui,
            w::at(disk.min, width - 120.0, 53.0, 80.0, 20.0),
            format!(
                "inodes: {}",
                details.map(|d| d.inode_pct.as_str()).unwrap_or("—")
            ),
            10.0,
            c.faint,
        );
    }
}
