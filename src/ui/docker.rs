//! Tokens and measured controls for the supplied Docker reference design.
use super::*;

pub const SANS: &str = "Docker Inter";
pub const MEDIUM: &str = "Docker Inter Medium";
pub const SEMIBOLD: &str = "Docker Inter Semibold";
pub const MONO: &str = "Docker JetBrains Mono";

/// Rectangle relative to a measured component origin, in logical pixels.
pub fn at(origin: egui::Pos2, x: f32, y: f32, width: f32, height: f32) -> egui::Rect {
    egui::Rect::from_min_size(
        origin + Vec2::new(x, y),
        Vec2::new(width.max(0.0), height.max(0.0)),
    )
}

pub fn font(size: f32, family: &str) -> FontId {
    FontId::new(size, egui::FontFamily::Name(family.into()))
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub canvas: Color32,
    pub header: Color32,
    pub footer: Color32,
    pub surface: Color32,
    pub kpi: Color32,
    pub toolbar: Color32,
    pub recessed: Color32,
    pub elevated: Color32,
    pub border: Color32,
    pub card_border: Color32,
    pub text: Color32,
    pub white: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub dim: Color32,
    pub blue: Color32,
    pub green: Color32,
    pub selected: Color32,
    pub selected_border: Color32,
    pub selected_text: Color32,
}
impl Colors {
    pub fn new(dark: bool) -> Self {
        let rgb = Color32::from_rgb;
        if dark {
            Self {
                canvas: rgb(7, 9, 14),
                header: rgb(9, 12, 18),
                footer: rgb(8, 11, 17),
                surface: rgb(15, 19, 28),
                kpi: rgb(13, 17, 26),
                toolbar: rgb(11, 14, 22),
                recessed: rgb(7, 10, 16),
                elevated: rgb(19, 24, 36),
                border: rgb(26, 34, 50),
                card_border: rgb(30, 38, 56),
                text: rgb(226, 232, 240),
                white: rgb(241, 245, 249),
                muted: rgb(148, 163, 184),
                faint: rgb(100, 116, 139),
                dim: rgb(71, 85, 105),
                blue: rgb(96, 165, 250),
                green: rgb(52, 211, 153),
                selected: rgb(20, 36, 68),
                selected_border: rgb(38, 74, 137),
                selected_text: rgb(147, 197, 253),
            }
        } else {
            let p = Palette::new(false);
            Self {
                canvas: p.canvas,
                header: p.surface,
                footer: p.surface,
                surface: p.surface,
                kpi: p.surface,
                toolbar: p.input,
                recessed: p.input,
                elevated: p.raised,
                border: p.border,
                card_border: p.border,
                text: p.text,
                white: p.text,
                muted: p.muted,
                faint: p.faint,
                dim: p.faint,
                blue: p.blue,
                green: tone_color(GREEN),
                selected: rgb(226, 234, 252),
                selected_border: rgb(158, 183, 238),
                selected_text: p.blue,
            }
        }
    }
}
fn tone_color(c: Color32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 * 0.65) as u8,
        (c.g() as f32 * 0.65) as u8,
        (c.b() as f32 * 0.65) as u8,
    )
}
pub fn colors(ui: &egui::Ui) -> Colors {
    Colors::new(ui.visuals().dark_mode)
}

pub fn style(ui: &mut egui::Ui) {
    let c = colors(ui);
    let style = ui.style_mut();
    style.spacing.item_spacing = Vec2::new(8.0, 0.0);
    style.spacing.interact_size.y = 28.0;
    style
        .text_styles
        .insert(egui::TextStyle::Body, font(12.0, SANS));
    style
        .text_styles
        .insert(egui::TextStyle::Button, font(12.0, MEDIUM));
    style
        .text_styles
        .insert(egui::TextStyle::Small, font(11.0, SANS));
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, font(11.0, MONO));
    style.visuals.override_text_color = Some(c.text);
    style.visuals.text_edit_bg_color = Some(c.recessed);
    style.visuals.selection.bg_fill = c.selected;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, c.selected_text);
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.spacing.scroll.bar_width = 6.0;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, c.card_border);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, c.selected_border);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, c.blue);
}

pub fn panel(ui: &egui::Ui, rect: egui::Rect, fill: Color32, border: Color32, radius: f32) {
    ui.painter().rect(
        rect,
        radius,
        fill,
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
}

pub fn label(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: impl Into<String>,
    size: f32,
    family: &str,
    color: Color32,
) -> Response {
    let text = text.into();
    let mut job =
        egui::text::LayoutJob::simple(text.clone(), font(size, family), color, rect.width());
    job.wrap.max_rows = 1;
    if family == MEDIUM
        && size <= 11.0
        && text.chars().any(char::is_uppercase)
        && !text.chars().any(char::is_lowercase)
    {
        job.sections[0].format.extra_letter_spacing = size * 0.05;
    }
    paint_label(ui, rect, text, job)
}

/// Repository/tag and used/limit pairs share a bright value and muted suffix.
pub fn suffix_label(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: (&str, &str),
    size: f32,
    family: &str,
) -> Response {
    let colors = colors(ui);
    let mut job = egui::text::LayoutJob::default();
    for (text, color) in [(text.0, colors.text), (text.1, colors.faint)] {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: font(size, family),
                color,
                ..Default::default()
            },
        );
    }
    job.wrap.max_width = rect.width();
    job.wrap.max_rows = 1;
    paint_label(ui, rect, format!("{}{}", text.0, text.1), job)
}

fn paint_label(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: String,
    job: egui::text::LayoutJob,
) -> Response {
    let color = colors(ui).text;
    let galley = ui.painter().layout_job(job);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(
            egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    let response = ui.interact(
        rect,
        ui.id()
            .with(("text", rect.min.x.to_bits(), rect.min.y.to_bits())),
        Sense::hover(),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), &text));
    response
}

pub fn glyph(ui: &egui::Ui, rect: egui::Rect, symbol: Icon, size: f32, color: Color32) {
    paint_icon(ui.painter(), symbol, rect.center(), color, size);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Default,
    Raised,
    Ghost,
    Selected,
    Reveal,
}

pub fn button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    symbol: Option<Icon>,
    text: &str,
    kind: Button,
) -> Response {
    let c = colors(ui);
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    let hover = response.hovered() || response.has_focus();
    if kind == Button::Reveal && !hover {
        return response;
    }
    let (fill, border, color) = match kind {
        Button::Selected => (c.selected, c.selected_border, c.selected_text),
        Button::Raised => (c.elevated, c.card_border, c.text),
        Button::Ghost if !hover => (Color32::TRANSPARENT, Color32::TRANSPARENT, c.muted),
        _ => (
            if hover { c.elevated } else { c.surface },
            c.card_border,
            c.text,
        ),
    };
    panel(
        ui,
        rect,
        fill,
        if response.has_focus() {
            c.selected_text
        } else {
            border
        },
        7.0,
    );
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), font(12.0, MEDIUM), color);
    let content_width = galley.size().x
        + if symbol.is_some() && !text.is_empty() {
            20.0
        } else {
            0.0
        };
    let x = rect.center().x - content_width / 2.0;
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
            if kind == Button::Selected {
                color
            } else {
                c.muted
            },
            14.0,
        );
    }
    if !text.is_empty() {
        let x = x + if symbol.is_some() { 20.0 } else { 0.0 };
        ui.painter().with_clip_rect(rect.shrink(4.0)).galley(
            egui::pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn state_badge(ui: &mut egui::Ui, rect: egui::Rect, running: bool, dot: bool) {
    let c = colors(ui);
    let color = if running { c.green } else { c.muted };
    panel(
        ui,
        rect,
        if running {
            c.green.gamma_multiply(0.10)
        } else {
            c.elevated
        },
        if running {
            c.green.gamma_multiply(0.28)
        } else {
            c.card_border
        },
        4.0,
    );
    if running && dot {
        ui.painter().circle_filled(
            egui::pos2(rect.left() + 13.0, rect.center().y),
            2.5,
            c.green.gamma_multiply(0.65),
        );
    }
    label(
        ui,
        egui::Rect::from_min_max(
            rect.min + Vec2::new(if dot && running { 23.0 } else { 8.0 }, 0.0),
            rect.max,
        ),
        if running { "Running" } else { "Exited" },
        if dot { 11.0 } else { 10.0 },
        MEDIUM,
        color,
    );
}

/// The shared native dropdown, sized and colored to the Docker toolbar.
pub fn sort_dropdown(ui: &mut egui::Ui, current: &mut String) {
    let c = colors(ui);
    let theme = super::select::DropdownTheme {
        palette: Palette {
            canvas: c.canvas,
            surface: c.surface,
            raised: c.elevated,
            input: c.surface,
            border: c.card_border,
            text: c.text,
            muted: c.muted,
            faint: c.faint,
            blue: c.blue,
        },
        height: 30.0,
        radius: 8,
        icon_spacing: 10.0,
    };
    super::select::dropdown_themed(
        ui,
        "docker_sort",
        124.0,
        RichText::new(format!("Sort: {current}"))
            .font(font(12.0, SANS))
            .color(c.text),
        theme,
        |ui| {
            for sort in ["status", "name", "cpu", "memory", "image"] {
                super::dropdown_value(ui, current, sort.into(), format!("Sort: {sort}"));
            }
        },
    );
}
