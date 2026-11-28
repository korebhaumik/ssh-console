//! Docker skeletons mirror the resource tiles and current grid/list layout.
use super::*;
use d::at;
use design::{docker as d, loading as l, tui};

pub(super) fn dashboard(
    ui: &mut egui::Ui,
    left: f32,
    width: f32,
    viewport_width: f32,
    table: bool,
) {
    let c = d::colors(ui);
    ui.add_space(22.0);
    let origin = egui::pos2(left, ui.cursor().top());
    let (columns, tile_height, tile_width) = super::dashboard::tile_layout(viewport_width, width);
    let rows = super::dashboard::total_rows(columns);
    for (i, label) in ["total", "running", "exited", "cpu total", "images", "ports"]
        .into_iter()
        .enumerate()
    {
        let rect = at(
            origin,
            (i % columns) as f32 * (tile_width + 12.0),
            (i / columns) as f32 * (tile_height + 12.0),
            tile_width,
            tile_height,
        );
        let frame = at(rect.min, 0.0, 8.0, tile_width, tile_height - 8.0);
        tui::frame(ui, frame, c.kpi, c.card_border);
        tui::title(
            ui,
            frame,
            tui::Edge::Left,
            8.0,
            &[(label, c.faint)],
            tui::mono(11.0),
            c.canvas,
        );
        l::skeleton(ui, at(frame.min, 12.0, 16.0, 52.0, 14.0));
    }
    ui.allocate_rect(
        at(
            origin,
            0.0,
            0.0,
            width,
            rows as f32 * tile_height + (rows - 1) as f32 * 12.0,
        ),
        egui::Sense::hover(),
    );
    ui.add_space(16.0);
    let origin = egui::pos2(left, ui.cursor().top());
    let toolbar = at(
        origin,
        0.0,
        0.0,
        width,
        if width < 1040.0 { 82.0 } else { 46.0 },
    );
    tui::frame(ui, toolbar, c.toolbar, c.border);
    l::status(
        ui,
        at(origin, 12.0, 9.0, width - 24.0, 28.0),
        "Discovering containers",
        d::font(12.0, d::MONO),
        c.blue,
    );
    ui.allocate_rect(toolbar, egui::Sense::hover());
    ui.add_space(44.0);
    let origin = egui::pos2(left, ui.cursor().top());
    let columns = if table {
        1
    } else if viewport_width >= 1280.0 {
        3
    } else if viewport_width >= 768.0 {
        2
    } else {
        1
    };
    let card_width = (width - (columns - 1) as f32 * 16.0) / columns as f32;
    if table {
        for i in 0..3 {
            let rect = at(origin, 0.0, i as f32 * 76.0, width, 64.0);
            tui::frame(ui, rect, c.surface, c.card_border);
            l::skeleton(ui, at(rect.min, 18.0, 17.0, width * 0.2, 10.0));
            l::skeleton(ui, at(rect.min, 18.0, 39.0, width * 0.35, 7.0));
            l::skeleton(ui, at(rect.min, width - 140.0, 25.0, 120.0, 10.0));
        }
        ui.allocate_rect(at(origin, 0.0, 0.0, width, 216.0), egui::Sense::hover());
    } else {
        let height = super::cards::CARD_HEIGHT;
        for i in 0..columns {
            let rect = at(
                origin,
                i as f32 * (card_width + 16.0),
                0.0,
                card_width,
                height,
            );
            let frame = at(rect.min, 0.0, 9.0, card_width, height - 9.0);
            tui::frame(ui, frame, c.surface, c.card_border);
            l::skeleton(ui, at(rect.min, 16.0, 4.0, card_width * 0.35, 10.0));
            // Key/value rows wait in the same slots the card fills.
            for (row, key) in ["id", "image", "cpu", "mem", "up", "ports"]
                .into_iter()
                .enumerate()
            {
                let y = 30.0 + row as f32 * 22.0;
                tui::text(
                    ui,
                    at(rect.min, 16.0, y, 52.0, 20.0),
                    key,
                    tui::mono(12.0),
                    c.faint,
                    false,
                );
                l::skeleton(
                    ui,
                    at(
                        rect.min,
                        72.0,
                        y + 6.0,
                        (card_width - 88.0) * if row % 2 == 0 { 0.5 } else { 0.7 },
                        8.0,
                    ),
                );
            }
            for x in [16.0, 70.0, 140.0] {
                l::skeleton(ui, at(rect.min, x, 194.0, 48.0, 14.0));
            }
        }
        ui.allocate_rect(at(origin, 0.0, 0.0, width, height), egui::Sense::hover());
    }
}
