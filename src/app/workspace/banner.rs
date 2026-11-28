//! One-line host identity above a single host shell. Load, memory and disk live
//! in the telemetry panel, so the banner stays compact to leave rows for the PTY.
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
            w::at(rect.min, 12.0, 11.0, width - 164.0, 18.0),
            system,
            11.0,
            c.blue,
        );
        let hostname = w::at(rect.min, width - 140.0, 11.0, 128.0, 18.0);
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
    }
}
