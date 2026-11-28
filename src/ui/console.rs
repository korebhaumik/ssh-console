//! Console modal tokens and controls, measured from the supplied logs reference.
use super::docker as d;
use super::*;

pub const SEMIBOLD: &str = "Console JetBrains Mono Semibold";

pub fn font(size: f32) -> FontId {
    d::font(size, d::MONO)
}
#[derive(Clone, Copy)]
pub struct Colors {
    pub modal: Color32,
    pub header: Color32,
    pub strip: Color32,
    pub viewport: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub blue: Color32,
    pub green: Color32,
    pub button: Color32,
    pub button_border: Color32,
    pub raised: Color32,
    pub details: Color32,
    pub details_header: Color32,
}
pub fn colors(ui: &egui::Ui) -> Colors {
    theme(ui.visuals().dark_mode)
}
pub fn theme(dark: bool) -> Colors {
    let rgb = Color32::from_rgb;
    if dark {
        Colors {
            modal: rgb(11, 15, 23),
            header: rgb(13, 18, 28),
            strip: rgb(8, 11, 17),
            viewport: rgb(5, 7, 11),
            border: rgb(26, 34, 50),
            text: rgb(226, 232, 240),
            muted: rgb(148, 163, 184),
            faint: rgb(100, 116, 139),
            blue: rgb(96, 165, 250),
            green: rgb(52, 211, 153),
            button: rgb(16, 22, 34),
            button_border: rgb(30, 40, 58),
            raised: rgb(9, 14, 25),
            details: rgb(9, 13, 21),
            details_header: rgb(12, 17, 27),
        }
    } else {
        let p = Palette::new(false);
        Colors {
            modal: p.surface,
            header: p.raised,
            strip: p.input,
            viewport: Color32::WHITE,
            border: p.border,
            text: p.text,
            muted: p.muted,
            faint: p.faint,
            blue: p.blue,
            green: Color32::from_rgb(24, 133, 96),
            button: p.raised,
            button_border: p.border,
            raised: p.input,
            details: p.input,
            details_header: p.raised,
        }
    }
}
pub fn style(ui: &mut egui::Ui) {
    let c = colors(ui);
    let style = ui.style_mut();
    for text in [
        egui::TextStyle::Body,
        egui::TextStyle::Button,
        egui::TextStyle::Monospace,
    ] {
        style.text_styles.insert(text, font(12.0));
    }
    style.text_styles.insert(egui::TextStyle::Small, font(11.0));
    style.spacing.item_spacing = Vec2::ZERO;
    style.spacing.interact_size.y = 26.0;
    style.visuals.override_text_color = Some(c.text);
    style.visuals.text_edit_bg_color = Some(c.viewport);
    style.visuals.selection.bg_fill = c.blue.gamma_multiply(0.2);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, c.blue);
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 6.0,
        floating_width: 6.0,
        floating_allocated_width: 6.0,
        foreground_color: false,
        dormant_handle_opacity: 1.0,
        active_handle_opacity: 1.0,
        interact_handle_opacity: 1.0,
        ..egui::style::ScrollStyle::thin()
    };
    style.visuals.widgets.inactive.bg_fill = c.border;
    style.visuals.widgets.hovered.bg_fill = c.button_border;
}
pub fn label(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: impl Into<String>,
    size: f32,
    color: Color32,
) -> Response {
    d::label(ui, rect, text, size, d::MONO, color)
}
/// Single-line label whose text ends at `rect.right()`, for trailing hints and
/// metadata that must line up with the edge of the control above them.
pub fn trailing_label(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: &str,
    size: f32,
    color: Color32,
) -> Response {
    let width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), d::font(size, d::MONO), color)
        .size()
        .x;
    let width = (width + 1.0).min(rect.width());
    let rect = egui::Rect::from_min_max(egui::pos2(rect.right() - width, rect.top()), rect.max);
    label(ui, rect, text, size, color)
}
pub fn surface(ui: &egui::Ui, rect: egui::Rect, fill: Color32) {
    ui.painter().rect_filled(rect, 0.0, fill);
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0_f32, colors(ui).border),
    );
}
pub fn button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    symbol: Option<Icon>,
    text: &str,
    kind: Kind,
) -> Response {
    let c = colors(ui);
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    let hover = response.hovered() || response.has_focus();
    let (mut fill, mut border, mut color) = match kind {
        Kind::Selected | Kind::Primary => (
            if ui.visuals().dark_mode {
                Color32::from_rgba_unmultiplied(37, 99, 235, if hover { 77 } else { 56 })
            } else {
                c.blue.gamma_multiply(if hover { 0.3 } else { 0.22 })
            },
            if ui.visuals().dark_mode {
                Color32::from_rgba_unmultiplied(59, 130, 246, 133)
            } else {
                c.blue.gamma_multiply(0.52)
            },
            if ui.visuals().dark_mode {
                Color32::from_rgb(147, 197, 253)
            } else {
                c.blue
            },
        ),
        Kind::Ghost if !hover => (Color32::TRANSPARENT, Color32::TRANSPARENT, c.muted),
        Kind::Danger => (RED.gamma_multiply(0.1), RED.gamma_multiply(0.3), RED),
        _ => (
            if hover && ui.visuals().dark_mode {
                Color32::from_rgb(22, 30, 46)
            } else if hover {
                c.header
            } else {
                c.button
            },
            if hover && ui.visuals().dark_mode {
                Color32::from_rgb(44, 58, 84)
            } else {
                c.button_border
            },
            if ui.visuals().dark_mode {
                Color32::from_rgb(203, 213, 225)
            } else {
                c.text
            },
        ),
    };
    if !ui.is_enabled() {
        fill = fill.gamma_multiply(0.45);
        border = border.gamma_multiply(0.45);
        color = color.gamma_multiply(0.45);
    }
    ui.painter().rect(
        rect,
        3.0,
        fill,
        Stroke::new(1.0_f32, if response.has_focus() { c.blue } else { border }),
        egui::StrokeKind::Inside,
    );
    let galley = ui.painter().layout_no_wrap(
        text.into(),
        font(if rect.height() <= 22.0 { 11.0 } else { 12.0 }),
        color,
    );
    let width = galley.size().x
        + if symbol.is_some() && !text.is_empty() {
            20.0
        } else {
            0.0
        };
    let x = rect.center().x - width / 2.0;
    if let Some(symbol) = symbol {
        let center = if text.is_empty() {
            rect.center()
        } else {
            egui::pos2(x + 7.0, rect.center().y)
        };
        paint_icon(
            ui.painter(),
            symbol,
            center,
            if kind == Kind::Selected {
                color
            } else {
                c.muted
            },
            14.0,
        );
    }
    if !text.is_empty() {
        ui.painter().with_clip_rect(rect.shrink(3.0)).galley(
            egui::pos2(
                x + if symbol.is_some() { 20.0 } else { 0.0 },
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            color,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
pub fn copy(ui: &mut egui::Ui, rect: egui::Rect, label: &str, text: &str, kind: Kind) {
    let id = ui.id().with(("copy", label));
    let now = ui.input(|i| i.time);
    let copied = ui
        .data(|data| data.get_temp::<f64>(id))
        .is_some_and(|at| now - at < 1.5);
    if button(
        ui,
        rect,
        id,
        Some(if copied { Icon::Check } else { Icon::Copy }),
        if copied && !label.is_empty() {
            "Copied"
        } else {
            label
        },
        kind,
    )
    .on_hover_text(if label.is_empty() {
        "Copy command"
    } else {
        label
    })
    .clicked()
    {
        ui.ctx().copy_text(text.into());
        ui.data_mut(|data| data.insert_temp(id, now));
    }
}
pub fn dropdown<R>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    width: f32,
    text: impl Into<egui::WidgetText>,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let c = colors(ui);
    super::select::dropdown_themed(
        ui,
        id,
        width,
        text,
        super::select::DropdownTheme {
            palette: Palette {
                canvas: c.viewport,
                surface: c.modal,
                raised: c.header,
                input: c.button,
                border: c.button_border,
                text: c.text,
                muted: c.muted,
                faint: c.faint,
                blue: c.blue,
            },
            height: 26.0,
            radius: 3,
            icon_spacing: 6.0,
        },
        contents,
    )
}
pub fn slot<R>(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_width(rect.width());
    contents(&mut child)
}
