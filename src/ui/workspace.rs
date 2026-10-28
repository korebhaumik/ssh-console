//! Terminal reference uses a 1440×900 design canvas at 1280×800 native points.
use super::{docker as d, *};
pub const SCALE: f32 = 8.0 / 9.0;
pub fn px(value: f32) -> f32 {
    value * SCALE
}
pub fn at(origin: egui::Pos2, x: f32, y: f32, width: f32, height: f32) -> egui::Rect {
    d::at(origin, px(x), px(y), px(width), px(height))
}
pub fn font(size: f32) -> FontId {
    d::font(px(size), d::MONO)
}
pub fn colors(ui: &egui::Ui) -> d::Colors {
    let mut c = d::colors(ui);
    if ui.visuals().dark_mode {
        c.canvas = Color32::from_rgb(6, 8, 12);
        c.surface = Color32::from_rgb(10, 14, 23);
        c.recessed = Color32::from_rgb(7, 10, 16);
        c.toolbar = Color32::from_rgb(10, 14, 22);
        c.card_border = Color32::from_rgb(24, 34, 52);
        c.border = Color32::from_rgb(22, 31, 48);
    }
    c
}
pub fn style(ui: &mut egui::Ui) {
    d::style(ui);
    for name in [
        egui::TextStyle::Body,
        egui::TextStyle::Button,
        egui::TextStyle::Monospace,
    ] {
        ui.style_mut().text_styles.insert(name, font(12.0));
    }
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    ui.spacing_mut().interact_size.y = px(26.0);
}
pub fn label(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: impl Into<String>,
    size: f32,
    color: Color32,
) -> Response {
    d::label(ui, rect, text, px(size), d::MONO, color)
}
pub fn strong(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: impl Into<String>,
    size: f32,
    color: Color32,
) {
    d::label(ui, rect, text, px(size), super::console::SEMIBOLD, color);
}
pub fn glyph(ui: &egui::Ui, rect: egui::Rect, icon: Icon, size: f32, color: Color32) {
    d::glyph(ui, rect, icon, px(size), color);
}
pub fn panel(ui: &egui::Ui, rect: egui::Rect, fill: Color32) {
    d::panel(ui, rect, fill, colors(ui).border, px(4.0));
}
pub fn line(ui: &egui::Ui, rect: egui::Rect, y: f32) {
    ui.painter().hline(
        rect.x_range(),
        rect.top() + px(y),
        Stroke::new(px(1.0), colors(ui).border),
    );
}
pub fn button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    icon: Option<Icon>,
    text: &str,
    kind: Kind,
) -> Response {
    let c = colors(ui);
    let r = ui.interact(rect, ui.id().with(id), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    let hot = r.hovered() || r.has_focus();
    let selected = matches!(kind, Kind::Primary | Kind::Selected);
    let (fill, border, color) = if selected {
        (c.selected, c.selected_border, c.selected_text)
    } else if hot {
        (c.elevated, c.card_border, c.text)
    } else if matches!(kind, Kind::Ghost) {
        (Color32::TRANSPARENT, Color32::TRANSPARENT, c.muted)
    } else {
        (c.elevated, c.card_border, c.text)
    };
    d::panel(ui, rect, fill, border, px(3.0));
    button_content(ui, rect, icon, text, color);
    r
}
pub fn tab(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: u64,
    icon: Icon,
    text: &str,
    selected: bool,
) -> Response {
    let c = colors(ui);
    let r = ui.interact(rect, ui.id().with(("tab", id)), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    if !selected && (r.hovered() || r.has_focus()) {
        ui.painter().rect_filled(rect, px(3.0), c.elevated);
    }
    button_content(
        ui,
        rect,
        Some(icon),
        text,
        if selected { c.selected_text } else { c.muted },
    );
    r
}
fn button_content(ui: &egui::Ui, rect: egui::Rect, icon: Option<Icon>, text: &str, color: Color32) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let size = if rect.height() < px(24.0) { 11.0 } else { 12.0 };
    let galley = painter.layout_no_wrap(text.into(), font(size), color);
    let gap = if icon.is_some() && !text.is_empty() {
        px(6.0)
    } else {
        0.0
    };
    let icon_width = if icon.is_some() { px(14.0) } else { 0.0 };
    let x =
        (rect.center().x - (galley.size().x + gap + icon_width) / 2.0).max(rect.left() + px(4.0));
    if let Some(icon) = icon {
        glyph(
            ui,
            egui::Rect::from_min_size(
                egui::pos2(x, rect.top()),
                Vec2::new(icon_width, rect.height()),
            ),
            icon,
            14.0,
            color,
        );
    }
    painter.galley(
        egui::pos2(
            x + icon_width + gap,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color,
    );
}

pub fn bar(ui: &egui::Ui, rect: egui::Rect, fraction: f64, color: Color32) {
    ui.painter().rect_filled(rect, px(2.0), colors(ui).elevated);
    if fraction.is_finite() && fraction > 0.0 {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                rect.min,
                Vec2::new(
                    rect.width() * fraction.clamp(0.0, 1.0) as f32,
                    rect.height(),
                ),
            ),
            px(2.0),
            color,
        );
    }
}
