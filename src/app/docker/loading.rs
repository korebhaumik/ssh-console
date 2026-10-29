//! Docker skeletons mirror the resource tiles and current grid/list layout.
use super::*;
use d::at;
use design::{docker as d, loading as l};

pub(super) fn dashboard(
    ui: &mut egui::Ui,
    left: f32,
    width: f32,
    viewport_width: f32,
    table: bool,
) {
    let c = d::colors(ui);
    ui.add_space(20.0);
    let origin = egui::pos2(left, ui.cursor().top());
    let columns = if viewport_width >= 1024.0 { 6 } else { 3 };
    let tile_height = if columns == 6 { 86.5 } else { 62.0 };
    let tile_width = (width - (columns - 1) as f32 * 12.0) / columns as f32;
    let tile_area = if columns == 6 {
        tile_height
    } else {
        tile_height * 2.0 + 12.0
    };
    for (i, label) in ["TOTAL", "RUNNING", "EXITED", "CPU TOTAL", "IMAGES", "PORTS"]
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
        d::panel(ui, rect, c.kpi, c.border, 12.0);
        d::label(
            ui,
            at(
                rect.min,
                16.0,
                if columns == 6 { 14.0 } else { 8.0 },
                tile_width - 32.0,
                17.0,
            ),
            label,
            11.0,
            d::MEDIUM,
            c.muted,
        );
        l::skeleton(
            ui,
            at(
                rect.min,
                16.0,
                if columns == 6 { 45.0 } else { 33.0 },
                52.0,
                if columns == 6 { 18.0 } else { 14.0 },
            ),
        );
    }
    ui.allocate_rect(at(origin, 0.0, 0.0, width, tile_area), egui::Sense::hover());
    ui.add_space(16.0);
    let origin = egui::pos2(left, ui.cursor().top());
    let toolbar = at(
        origin,
        0.0,
        0.0,
        width,
        if width < 1040.0 { 90.0 } else { 54.0 },
    );
    d::panel(ui, toolbar, c.toolbar, c.border, 12.0);
    l::status(
        ui,
        at(origin, 16.0, 12.0, width - 32.0, 28.0),
        "Discovering containers",
        d::font(12.0, d::MONO),
        c.blue,
    );
    if width < 1040.0 {
        l::skeleton(ui, at(origin, 16.0, 59.0, width * 0.35, 7.0));
    }
    ui.allocate_rect(toolbar, egui::Sense::hover());
    ui.add_space(42.0);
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
            d::panel(ui, rect, c.surface, c.card_border, 10.0);
            l::skeleton(ui, at(rect.min, 18.0, 17.0, width * 0.2, 10.0));
            l::skeleton(ui, at(rect.min, 18.0, 39.0, width * 0.35, 7.0));
            l::skeleton(ui, at(rect.min, width - 140.0, 25.0, 120.0, 10.0));
        }
        ui.allocate_rect(at(origin, 0.0, 0.0, width, 216.0), egui::Sense::hover());
    } else {
        for i in 0..columns {
            let rect = at(
                origin,
                i as f32 * (card_width + 16.0),
                0.0,
                card_width,
                332.0,
            );
            d::panel(ui, rect, c.surface, c.card_border, 12.0);
            l::skeleton(ui, at(rect.min, 16.0, 23.0, card_width * 0.45, 12.0));
            l::skeleton(ui, at(rect.min, 16.0, 52.0, card_width * 0.29, 7.0));
            l::skeleton(ui, at(rect.min, 16.0, 80.0, card_width - 32.0, 28.0));
            let resource = at(rect.min, 16.0, 124.0, card_width - 32.0, 112.0);
            d::panel(ui, resource, c.recessed, c.border, 12.0);
            for x in [30.0, card_width * 0.54] {
                l::skeleton(ui, at(rect.min, x, 144.0, 56.0, 7.0));
                l::skeleton(ui, at(rect.min, x, 169.0, 72.0, 17.0));
                l::skeleton(ui, at(rect.min, x, 207.0, card_width * 0.34, 5.0));
            }
            l::skeleton(ui, at(rect.min, 16.0, 256.0, card_width * 0.58, 7.0));
            for x in [16.0, 93.0, 181.0] {
                l::skeleton(ui, at(rect.min, x, 287.0, 64.0, 28.0));
            }
        }
        ui.allocate_rect(at(origin, 0.0, 0.0, width, 332.0), egui::Sense::hover());
    }
}
