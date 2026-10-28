use super::*;
impl Console {
    pub(super) fn host_banner(&self, ui: &mut egui::Ui, rect: Rect) {
        let c = w::colors(ui);
        let Some(m) = &self.metrics else {
            return;
        };
        let details = self.host_details.as_ref().map(|(d, _)| d);
        w::panel(
            ui,
            rect,
            if ui.visuals().dark_mode {
                Color32::from_rgb(9, 13, 22)
            } else {
                c.surface
            },
        );
        let width = rect.width() / w::SCALE;
        let system = details
            .map(|d| format!("{} ({})", d.distribution, d.kernel))
            .unwrap_or_else(|| "Connected Linux host".into());
        w::strong(
            ui,
            w::at(rect.min, 12.0, 10.0, width - 150.0, 18.0),
            system,
            11.0,
            c.blue,
        );
        let hostname = w::at(rect.min, width - 140.0, 12.0, 128.0, 18.0);
        d::panel(
            ui,
            hostname,
            c.green.gamma_multiply(0.08),
            c.green.gamma_multiply(0.25),
            w::px(3.0),
        );
        w::label(
            ui,
            hostname.shrink2(Vec2::new(w::px(6.0), 0.0)),
            &m.hostname,
            10.0,
            c.green,
        );
        let memory = m
            .mem
            .as_ref()
            .map(|mem| {
                format!(
                    "Memory: {:.1}% ({:.0}M/{:.0}M)",
                    mem.pct,
                    mem.used / 1048576.0,
                    mem.total / 1048576.0
                )
            })
            .unwrap_or_else(|| "Memory: —".into());
        let disk = m
            .disk
            .as_ref()
            .map(|disk| format!("Disk /: {:.1}% of {:.1}GB", disk.pct, disk.total / 1e9))
            .unwrap_or_else(|| "Disk /: —".into());
        let texts = [
            format!("Load: {:.2}, {:.2}, {:.2}", m.load[0], m.load[1], m.load[2]),
            memory,
            disk,
        ];
        let column = (width - 24.0) / 3.0;
        for (i, text) in texts.into_iter().enumerate() {
            w::label(
                ui,
                w::at(rect.min, 12.0 + i as f32 * column, 38.0, column - 8.0, 20.0),
                text,
                11.0,
                c.muted,
            );
        }
        w::label(
            ui,
            w::at(rect.min, 12.0, 68.0, width - 24.0, 18.0),
            "Type a command, or click a Quick Exec snippet below.",
            10.0,
            c.faint,
        );
    }
}
