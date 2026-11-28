//! Skeletons occupy the same slots as their eventual host values.
use super::*;
use design::loading as l;

pub(super) fn metrics(ui: &mut egui::Ui, rect: Rect, error: Option<&str>) {
    let c = w::colors(ui);
    let p = rect.min;
    let width = rect.width() / w::SCALE;
    let meter_w = width - 50.0 - 64.0 - 24.0;
    if let Some(error) = error {
        w::label(
            ui,
            w::at(p, 14.0, 22.0, width - 28.0, 20.0),
            "No data available",
            10.0,
            c.muted,
        )
        .on_hover_text(error);
    } else {
        l::status(
            ui,
            w::at(p, 14.0, 22.0, width - 28.0, 20.0),
            "Collecting the first host snapshot",
            w::font(10.0),
            c.blue,
        );
    }
    // Rows keep their names; values and meters wait in their real slots.
    for (y, name) in [(50.0, "cpu"), (98.0, "mem"), (144.0, "swp"), (170.0, "dsk")] {
        w::label(ui, w::at(p, 14.0, y, 36.0, 20.0), name, 12.0, c.muted);
        if error.is_some() {
            w::label(
                ui,
                w::at(p, width - 78.0, y, 64.0, 20.0),
                "—",
                12.0,
                c.faint,
            );
        } else {
            l::skeleton(ui, w::at(p, 50.0, y + 5.0, meter_w, 10.0));
            l::skeleton(ui, w::at(p, width - 60.0, y + 5.0, 46.0, 10.0));
        }
    }
}
pub(super) fn socket_rows(ui: &mut egui::Ui, p: Pos2, width: f32) {
    let c = w::colors(ui);
    l::status(
        ui,
        w::at(p, 0.0, 102.0, width, 18.0),
        "Discovering listening sockets",
        w::font(10.0),
        c.muted,
    );
    for i in 0..4 {
        let y = 130.0 + i as f32 * 22.0;
        l::skeleton(ui, w::at(p, 0.0, y, 28.0, 8.0));
        l::skeleton(ui, w::at(p, 48.0, y, 34.0, 8.0));
        l::skeleton(ui, w::at(p, 102.0, y, width * 0.3, 8.0));
        l::skeleton(ui, w::at(p, width - 84.0, y, 84.0, 8.0));
    }
}

pub(super) fn process_rows(ui: &mut egui::Ui, p: Pos2, width: f32) {
    l::status(
        ui,
        w::at(p, 0.0, 26.0, width, 18.0),
        "Collecting process snapshot",
        w::font(10.0),
        w::colors(ui).muted,
    );
    for i in 0..4 {
        let y = 54.0 + i as f32 * 22.0;
        l::skeleton(ui, w::at(p, 0.0, y, 40.0, 8.0));
        l::skeleton(ui, w::at(p, 64.0, y, 40.0, 8.0));
        l::skeleton(ui, w::at(p, 132.0, y, width * 0.28, 8.0));
        l::skeleton(ui, w::at(p, width - 110.0, y, 40.0, 8.0));
        l::skeleton(ui, w::at(p, width - 50.0, y, 50.0, 8.0));
    }
}
