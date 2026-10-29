//! Skeletons occupy the same slots as their eventual host values.
use super::*;
use design::loading as l;

pub(super) fn metrics(ui: &mut egui::Ui, rect: Rect, error: Option<&str>) {
    let c = w::colors(ui);
    let width = rect.width() / w::SCALE;
    let cw = (width - 38.0) / 2.0;
    for (x, label, icon) in [
        (14.0, "CPU", Icon::Cpu),
        (24.0 + cw, "MEMORY", Icon::MemoryStick),
    ] {
        let card = w::at(rect.min, x, 62.0, cw, 168.0);
        w::label(
            ui,
            w::at(card.min, 12.0, 10.0, cw - 40.0, 20.0),
            label,
            10.0,
            c.muted,
        );
        w::glyph(
            ui,
            w::at(card.min, cw - 28.0, 10.0, 16.0, 20.0),
            icon,
            14.0,
            c.blue,
        );
        if error.is_some() {
            w::strong(
                ui,
                w::at(card.min, 12.0, 36.0, cw - 24.0, 28.0),
                "—",
                20.0,
                c.faint,
            );
            w::label(
                ui,
                w::at(card.min, 12.0, 82.0, cw - 24.0, 30.0),
                "No data available",
                10.0,
                c.muted,
            );
        } else {
            l::skeleton(ui, w::at(card.min, 12.0, 38.0, 74.0, 20.0));
            for (i, fraction) in [1.0, 0.8, 0.6].into_iter().enumerate() {
                l::skeleton(
                    ui,
                    w::at(
                        card.min,
                        12.0,
                        80.0 + i as f32 * 8.0,
                        (cw - 24.0) * fraction,
                        3.0,
                    ),
                );
            }
            w::line(ui, w::at(card.min, 12.0, 0.0, cw - 24.0, 168.0), 114.0);
            for (i, fraction) in [0.75, 0.45].into_iter().enumerate() {
                l::skeleton(
                    ui,
                    w::at(
                        card.min,
                        12.0,
                        126.0 + i as f32 * 18.0,
                        (cw - 24.0) * fraction,
                        6.0,
                    ),
                );
            }
        }
    }
    let disk = w::at(rect.min, 14.0, 242.0, width - 28.0, 83.0);
    w::panel(ui, disk, c.recessed);
    w::label(
        ui,
        w::at(disk.min, 12.0, 10.0, 80.0, 22.0),
        "DISK /",
        10.0,
        c.muted,
    );
    if let Some(error) = error {
        w::label(
            ui,
            w::at(disk.min, 12.0, 43.0, width - 52.0, 22.0),
            "Host telemetry unavailable",
            11.0,
            c.muted,
        )
        .on_hover_text(error);
    } else {
        l::skeleton(ui, w::at(disk.min, width - 96.0, 14.0, 56.0, 14.0));
        l::skeleton(ui, w::at(disk.min, 12.0, 41.0, width - 52.0, 6.0));
        l::skeleton(ui, w::at(disk.min, 12.0, 60.0, (width - 52.0) * 0.58, 6.0));
    }
}

pub(super) fn socket_rows(ui: &mut egui::Ui, p: Pos2, width: f32) {
    let c = w::colors(ui);
    l::status(
        ui,
        w::at(p, 0.0, 112.0, width, 22.0),
        "Discovering listening sockets",
        w::font(10.0),
        c.muted,
    );
    let table = w::at(p, 0.0, 144.0, width, 116.0);
    w::panel(ui, table, c.recessed);
    for i in 0..4 {
        let y = 154.0 + i as f32 * 29.0;
        l::skeleton(ui, w::at(p, 10.0, y, 30.0, 10.0));
        l::skeleton(ui, w::at(p, 54.0, y, width * 0.25, 7.0));
        l::skeleton(ui, w::at(p, width * 0.64, y, width * 0.29, 7.0));
        if i > 0 {
            w::line(ui, table, i as f32 * 29.0);
        }
    }
}

pub(super) fn process_rows(ui: &mut egui::Ui, p: Pos2, width: f32) {
    l::status(
        ui,
        w::at(p, 0.0, 28.0, width, 22.0),
        "Collecting process snapshot",
        w::font(10.0),
        w::colors(ui).muted,
    );
    for i in 0..3 {
        let rect = w::at(p, 0.0, 62.0 + i as f32 * 56.0, width, 50.0);
        w::panel(ui, rect, w::colors(ui).recessed);
        l::skeleton(ui, w::at(rect.min, 10.0, 12.0, width * 0.32, 9.0));
        l::skeleton(ui, w::at(rect.min, 10.0, 32.0, width * 0.2, 6.0));
        l::skeleton(ui, w::at(rect.min, width - 82.0, 12.0, 72.0, 8.0));
        l::skeleton(ui, w::at(rect.min, width - 66.0, 32.0, 56.0, 6.0));
    }
}
