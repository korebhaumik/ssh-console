//! Shared native UI tokens and controls. Keep technical content in monospace,
//! with readable system typography and a single set of interaction states.
use eframe::egui::{self, Color32, FontId, Frame, Response, RichText, Sense, Stroke, Vec2};

pub mod console;
pub mod docker;
pub mod loading;
pub mod login;
mod select;
pub mod tui;
pub mod workspace;
pub use select::{dropdown, dropdown_value};

pub const ACCENT: Color32 = Color32::from_rgb(76, 115, 236);
pub const GREEN: Color32 = Color32::from_rgb(52, 211, 153);
pub const RED: Color32 = Color32::from_rgb(248, 113, 113);

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub input: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub blue: Color32,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                canvas: Color32::from_rgb(11, 13, 17),
                surface: Color32::from_rgb(16, 19, 25),
                raised: Color32::from_rgb(23, 28, 37),
                input: Color32::from_rgb(12, 15, 20),
                border: Color32::from_rgb(40, 47, 61),
                text: Color32::from_rgb(232, 237, 246),
                muted: Color32::from_rgb(153, 164, 183),
                faint: Color32::from_rgb(112, 125, 147),
                blue: Color32::from_rgb(140, 166, 255),
            }
        } else {
            Self {
                canvas: Color32::from_rgb(243, 245, 249),
                surface: Color32::WHITE,
                raised: Color32::from_rgb(240, 243, 249),
                input: Color32::from_rgb(249, 250, 253),
                border: Color32::from_rgb(218, 225, 237),
                text: Color32::from_rgb(30, 39, 55),
                muted: Color32::from_rgb(91, 106, 128),
                faint: Color32::from_rgb(112, 126, 148),
                blue: Color32::from_rgb(57, 88, 196),
            }
        }
    }
}
pub fn palette(ui: &egui::Ui) -> Palette {
    Palette::new(ui.visuals().dark_mode)
}

/// Bound the font atlas to 4096² texels rather than the driver's 16384² limit.
/// Glyphs still rasterize at the native Retina scale; egui grows/recycles its
/// atlas normally. Never advertise more than the renderer actually supports.
pub fn limit_texture_size(input: &mut egui::RawInput) {
    if let Some(limit) = &mut input.max_texture_side {
        *limit = (*limit).min(4096);
    }
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // egui clones owned font bytes into each parser. Pin these two immutable
    // system files once so parsers can borrow them, just like embedded fonts.
    // This is a fixed process-lifetime cache, never one allocation per window.
    static SYSTEM_FONTS: std::sync::LazyLock<[Option<&'static [u8]>; 2]> =
        std::sync::LazyLock::new(|| {
            [
                "/System/Library/Fonts/SFNS.ttf",
                "/System/Library/Fonts/Menlo.ttc",
            ]
            .map(|path| {
                std::fs::read(path)
                    .ok()
                    .map(|bytes| &*Box::leak(bytes.into_boxed_slice()))
            })
        });
    for ((name, family), bytes) in [
        ("System", egui::FontFamily::Proportional),
        ("Menlo", egui::FontFamily::Monospace),
    ]
    .into_iter()
    .zip(SYSTEM_FONTS.iter())
    {
        if let Some(data) = bytes {
            fonts
                .font_data
                .insert(name.into(), egui::FontData::from_static(data).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, name.into());
        }
    }
    for (name, bytes) in [
        (
            docker::SANS,
            include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice(),
        ),
        (
            docker::MEDIUM,
            include_bytes!("../assets/fonts/Inter-Medium.ttf").as_slice(),
        ),
        (
            docker::SEMIBOLD,
            include_bytes!("../assets/fonts/Inter-Semibold.ttf").as_slice(),
        ),
        (
            docker::MONO,
            include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        let fallback = if name == docker::MONO {
            egui::FontFamily::Monospace
        } else {
            egui::FontFamily::Proportional
        };
        let mut family = vec![name.to_owned()];
        family.extend(fonts.families[&fallback].iter().cloned());
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), family);
    }
    fonts.font_data.insert(
        console::SEMIBOLD.into(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Semibold.ttf"))
            .into(),
    );
    let mut semibold = vec![console::SEMIBOLD.to_owned()];
    semibold.extend(
        fonts.families[&egui::FontFamily::Name(docker::MONO.into())]
            .iter()
            .cloned(),
    );
    fonts
        .families
        .insert(egui::FontFamily::Name(console::SEMIBOLD.into()), semibold);
    ctx.set_fonts(fonts);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let p = Palette::new(theme == egui::Theme::Dark);
        let mut s = (*ctx.style_of(theme)).clone();
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.0));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(12.0));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.0));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(12.0));
        s.text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(23.0));
        s.spacing.item_spacing = Vec2::new(8.0, 9.0);
        s.spacing.button_padding = Vec2::new(12.0, 8.0);
        s.spacing.interact_size = Vec2::new(32.0, 32.0);
        s.spacing.menu_margin = egui::Margin::same(8);
        s.spacing.window_margin = egui::Margin::same(20);
        s.spacing.combo_height = 250.0;
        s.spacing.indent = 20.0;
        s.spacing.indent_ends_with_horizontal_line = false;
        s.visuals.indent_has_left_vline = false;
        s.visuals.panel_fill = p.canvas;
        s.visuals.window_fill = p.surface;
        s.visuals.extreme_bg_color = p.input;
        s.visuals.faint_bg_color = p.raised.gamma_multiply(0.5);
        s.visuals.text_edit_bg_color = Some(p.input);
        s.visuals.override_text_color = None;
        s.visuals.weak_text_color = Some(p.muted);
        s.visuals.hyperlink_color = p.blue;
        s.visuals.window_stroke = Stroke::new(1.0_f32, p.border);
        s.visuals.window_corner_radius = 14.into();
        s.visuals.menu_corner_radius = 10.into();
        s.visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(if theme == egui::Theme::Dark { 110 } else { 28 }),
        };
        s.visuals.popup_shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 22,
            spread: 0,
            color: Color32::from_black_alpha(70),
        };
        s.visuals.selection.bg_fill = ACCENT.gamma_multiply(if theme == egui::Theme::Dark {
            0.24
        } else {
            0.12
        });
        s.visuals.selection.stroke = Stroke::new(1.0_f32, p.blue);
        s.visuals.text_cursor.stroke = Stroke::new(1.5_f32, ACCENT);
        s.visuals.disabled_alpha = 0.45;
        s.visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
        s.visuals.widgets.noninteractive.bg_fill = p.surface;
        s.visuals.widgets.noninteractive.weak_bg_fill = p.surface;
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
        s.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
        for (state, fill, border, fg) in [
            (&mut s.visuals.widgets.inactive, p.raised, p.border, p.text),
            (
                &mut s.visuals.widgets.hovered,
                p.raised.lerp_to_gamma(ACCENT, 0.10),
                p.faint,
                p.text,
            ),
            (
                &mut s.visuals.widgets.active,
                p.raised.lerp_to_gamma(ACCENT, 0.18),
                ACCENT,
                p.text,
            ),
            (&mut s.visuals.widgets.open, p.raised, ACCENT, p.blue),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0_f32, border);
            state.fg_stroke = Stroke::new(1.3_f32, fg);
            state.corner_radius = 7.into();
            state.expansion = 0.0;
        }
        ctx.set_style_of(theme, s);
    }
}

pub fn card(ui: &egui::Ui) -> Frame {
    let p = palette(ui);
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(12.0)
}
pub fn caption(ui: &mut egui::Ui, label: &str) {
    ui.label(
        RichText::new(label.trim_start_matches("# "))
            .size(10.0)
            .strong()
            .color(palette(ui).muted),
    );
}
pub fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).color(palette(ui).muted));
}
/// `Ui::add_sized` centers its contents. Text columns need a stable left edge.
pub fn truncated_label(
    ui: &mut egui::Ui,
    size: Vec2,
    text: impl Into<egui::WidgetText>,
) -> Response {
    ui.allocate_ui_with_layout(
        size,
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_size(size);
            ui.add(egui::Label::new(text).truncate())
        },
    )
    .inner
}
pub fn field<'a>(ui: &egui::Ui, value: &'a mut String, hint: &str) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(value)
        .font(FontId::monospace(12.0))
        // An explicit color keeps hints faint inside styles that override text color.
        .hint_text(RichText::new(hint).color(palette(ui).faint))
        .margin(egui::Margin::symmetric(11, 9))
        .min_size(Vec2::new(0.0, 36.0))
}
pub fn tone(ui: &egui::Ui, c: Color32) -> Color32 {
    if ui.visuals().dark_mode {
        c
    } else {
        Color32::from_rgb(
            (c.r() as f32 * 0.65) as u8,
            (c.g() as f32 * 0.65) as u8,
            (c.b() as f32 * 0.65) as u8,
        )
    }
}
pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let color = tone(ui, color);
    Frame::new()
        .fill(color.gamma_multiply(0.10))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.24)))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(7, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.0).strong().color(color));
        });
}
pub fn message(ui: &mut egui::Ui, text: &str, error: bool) {
    let color = if error { RED } else { GREEN };
    Frame::new()
        .fill(color.gamma_multiply(0.07))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.25)))
        .corner_radius(8.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                icon(
                    ui,
                    if error { Icon::Alert } else { Icon::Check },
                    color,
                    16.0,
                );
                ui.add(
                    egui::Label::new(RichText::new(text).size(12.0).color(palette(ui).text)).wrap(),
                );
            });
        });
}

#[derive(Clone, Copy)]
pub enum Icon {
    Terminal,
    Server,
    Shield,
    Import,
    Container,
    Key,
    Lock,
    Eye,
    EyeOff,
    Search,
    Close,
    Plus,
    Columns,
    Rows,
    Single,
    Maximize,
    Chart,
    Activity,
    Zap,
    MemoryStick,
    Refresh,
    Copy,
    Download,
    Sliders,
    Arrow,
    Check,
    Grid,
    List,
    Alert,
    Folder,
    Logs,
    Inspect,
    Cpu,
    Memory,
    Network,
    More,
    Stop,
    Pause,
    Play,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Layers,
    Image,
    Clock,
    Plug,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Default,
    Primary,
    Ghost,
    Selected,
    Danger,
}

pub fn button(ui: &mut egui::Ui, symbol: Icon, label: &str, kind: Kind) -> Response {
    control(ui, symbol, label, kind, 32.0, None)
}
pub fn compact_button(ui: &mut egui::Ui, symbol: Icon, label: &str, kind: Kind) -> Response {
    control(ui, symbol, label, kind, 25.0, None)
}
pub fn icon_button(ui: &mut egui::Ui, symbol: Icon, tooltip: &str, selected: bool) -> Response {
    let response = control(
        ui,
        symbol,
        "",
        if selected {
            Kind::Selected
        } else {
            Kind::Ghost
        },
        28.0,
        None,
    )
    .on_hover_text(tooltip);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tooltip)
    });
    response
}
fn control(
    ui: &mut egui::Ui,
    symbol: Icon,
    label: &str,
    kind: Kind,
    height: f32,
    width: Option<f32>,
) -> Response {
    let p = palette(ui);
    let color = match kind {
        Kind::Primary => Color32::WHITE,
        Kind::Selected => p.blue,
        Kind::Danger => RED,
        _ => p.text,
    };
    let galley = ui.painter().layout_no_wrap(
        label.into(),
        egui::TextStyle::Button.resolve(ui.style()),
        color,
    );
    let w = width.unwrap_or(if label.is_empty() {
        height
    } else {
        16.0 + galley.size().x + 28.0
    });
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    let hovered = response.hovered() || response.has_focus();
    let fill = match kind {
        Kind::Primary => {
            if response.is_pointer_button_down_on() {
                Color32::from_rgb(57, 88, 205)
            } else if hovered {
                Color32::from_rgb(91, 129, 250)
            } else {
                ACCENT
            }
        }
        Kind::Selected => ACCENT.gamma_multiply(0.17),
        Kind::Danger => RED.gamma_multiply(if hovered { 0.16 } else { 0.08 }),
        Kind::Ghost if !hovered => Color32::TRANSPARENT,
        _ if hovered => p.raised.lerp_to_gamma(ACCENT, 0.10),
        _ => p.raised,
    };
    let border = match kind {
        Kind::Primary => Stroke::NONE,
        Kind::Selected => Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.5)),
        Kind::Ghost if !hovered => Stroke::NONE,
        Kind::Danger => Stroke::new(1.0_f32, RED.gamma_multiply(0.3)),
        _ => Stroke::new(
            1.0_f32,
            if response.has_focus() {
                ACCENT
            } else {
                p.border
            },
        ),
    };
    let painter = ui.painter().clone();
    painter.rect(
        rect,
        if height <= 25.0 { 3.0 } else { 7.0 },
        fill,
        border,
        egui::StrokeKind::Inside,
    );
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            9.0,
            Stroke::new(1.5_f32, p.blue),
            egui::StrokeKind::Inside,
        );
    }
    let content_left = if kind == Kind::Primary && width.is_some() {
        rect.center().x - (galley.size().x + 24.0) / 2.0
    } else {
        rect.left() + 9.5
    };
    let center = if label.is_empty() {
        rect.center()
    } else {
        egui::pos2(content_left + 7.5, rect.center().y)
    };
    paint_icon(&painter, symbol, center, color, 15.0);
    if !label.is_empty() {
        painter.galley(
            egui::pos2(content_left + 22.0, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
pub fn icon(ui: &mut egui::Ui, symbol: Icon, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui.painter(), symbol, rect.center(), color, size);
}
fn paint_icon(p: &egui::Painter, icon: Icon, center: egui::Pos2, color: Color32, size: f32) {
    let s = size / 24.0;
    let at = |x: f32, y: f32| center + Vec2::new(x - 12.0, y - 12.0) * s;
    let stroke = Stroke::new((1.8 * s).clamp(1.0, 2.0), color);
    let line = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    let rect = |a, b| {
        p.rect_stroke(
            egui::Rect::from_min_max(at(a, 4.0), at(b, 20.0)),
            2.0,
            stroke,
            egui::StrokeKind::Inside,
        );
    };
    match icon {
        Icon::Shield => {
            line(&[
                (12.0, 2.0),
                (21.0, 6.0),
                (20.0, 15.0),
                (17.0, 19.0),
                (12.0, 22.0),
                (7.0, 19.0),
                (4.0, 15.0),
                (3.0, 6.0),
                (12.0, 2.0),
            ]);
            line(&[(8.0, 11.0), (11.0, 14.0), (16.0, 9.0)]);
        }
        Icon::Import => {
            line(&[
                (3.0, 8.0),
                (3.0, 4.0),
                (10.0, 4.0),
                (13.0, 7.0),
                (22.0, 7.0),
                (22.0, 21.0),
                (3.0, 21.0),
                (3.0, 16.0),
            ]);
            line(&[(2.0, 12.0), (13.0, 12.0), (9.0, 8.0)]);
            line(&[(13.0, 12.0), (9.0, 16.0)]);
        }
        Icon::Layers => {
            line(&[
                (12.0, 3.0),
                (22.0, 8.0),
                (12.0, 13.0),
                (2.0, 8.0),
                (12.0, 3.0),
            ]);
            line(&[(2.0, 12.0), (12.0, 17.0), (22.0, 12.0)]);
            line(&[(2.0, 16.0), (12.0, 21.0), (22.0, 16.0)]);
        }
        Icon::Image => {
            p.circle_stroke(at(12.0, 12.0), 10.0 * s, stroke);
            p.circle_stroke(at(12.0, 12.0), 2.0 * s, stroke);
        }
        Icon::Clock => {
            p.circle_stroke(at(12.0, 12.0), 10.0 * s, stroke);
            line(&[(12.0, 6.0), (12.0, 12.0), (16.0, 14.0)]);
        }
        Icon::Plug => {
            line(&[(12.0, 5.0), (9.0, 8.0), (16.0, 15.0), (19.0, 12.0)]);
            line(&[
                (7.0, 9.0),
                (4.0, 12.0),
                (4.0, 16.0),
                (8.0, 20.0),
                (12.0, 20.0),
                (15.0, 17.0),
            ]);
            line(&[(2.0, 22.0), (5.0, 19.0)]);
            line(&[(17.0, 4.0), (22.0, 4.0), (19.0, 8.0), (23.0, 8.0)]);
        }
        Icon::Terminal => {
            line(&[(4.0, 6.0), (10.0, 12.0), (4.0, 18.0)]);
            line(&[(13.0, 18.0), (21.0, 18.0)]);
        }
        Icon::Server => {
            for y in [3.0, 14.0] {
                p.rect_stroke(
                    egui::Rect::from_min_max(at(2.0, y), at(22.0, y + 7.0)),
                    s,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                p.circle_filled(at(6.0, y + 3.5), s, color);
            }
        }
        Icon::Container => {
            line(&[
                (12.0, 2.0),
                (22.0, 7.0),
                (22.0, 17.0),
                (12.0, 22.0),
                (2.0, 17.0),
                (2.0, 7.0),
                (12.0, 2.0),
            ]);
            line(&[(2.0, 7.0), (12.0, 12.0), (22.0, 7.0)]);
            line(&[(12.0, 12.0), (12.0, 22.0)]);
        }
        Icon::Key => {
            p.circle_stroke(at(16.0, 8.0), 5.0 * s, stroke);
            line(&[
                (12.0, 12.0),
                (3.0, 21.0),
                (7.0, 21.0),
                (7.0, 17.0),
                (11.0, 17.0),
                (11.0, 13.0),
            ]);
        }
        Icon::Lock => {
            p.rect_stroke(
                egui::Rect::from_min_max(at(5.0, 10.0), at(19.0, 21.0)),
                2.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[
                (8.0, 10.0),
                (8.0, 5.0),
                (12.0, 2.0),
                (16.0, 5.0),
                (16.0, 10.0),
            ]);
        }
        Icon::Eye | Icon::EyeOff => {
            line(&[
                (2.0, 12.0),
                (6.0, 7.0),
                (12.0, 5.0),
                (18.0, 7.0),
                (22.0, 12.0),
                (18.0, 17.0),
                (12.0, 19.0),
                (6.0, 17.0),
                (2.0, 12.0),
            ]);
            p.circle_stroke(at(12.0, 12.0), 3.0 * s, stroke);
            if matches!(icon, Icon::EyeOff) {
                line(&[(3.0, 3.0), (21.0, 21.0)]);
            }
        }
        Icon::Search => {
            p.circle_stroke(at(10.0, 10.0), 6.0 * s, stroke);
            line(&[(15.0, 15.0), (21.0, 21.0)]);
        }
        Icon::Close => {
            line(&[(6.0, 6.0), (18.0, 18.0)]);
            line(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Columns | Icon::Rows | Icon::Single => {
            rect(3.0, 21.0);
            if matches!(icon, Icon::Columns) {
                line(&[(12.0, 4.0), (12.0, 20.0)]);
            }
            if matches!(icon, Icon::Rows) {
                line(&[(3.0, 12.0), (21.0, 12.0)]);
            }
        }
        Icon::Maximize => {
            line(&[(4.0, 9.0), (4.0, 4.0), (9.0, 4.0)]);
            line(&[(15.0, 4.0), (20.0, 4.0), (20.0, 9.0)]);
            line(&[(4.0, 15.0), (4.0, 20.0), (9.0, 20.0)]);
            line(&[(15.0, 20.0), (20.0, 20.0), (20.0, 15.0)]);
        }
        Icon::Activity => line(&[
            (2.0, 12.0),
            (6.0, 12.0),
            (9.0, 3.0),
            (14.0, 21.0),
            (17.0, 12.0),
            (22.0, 12.0),
        ]),
        Icon::Zap => line(&[
            (13.0, 2.0),
            (3.0, 14.0),
            (11.0, 14.0),
            (10.0, 22.0),
            (21.0, 9.0),
            (13.0, 9.0),
            (13.0, 2.0),
        ]),
        Icon::MemoryStick => {
            p.rect_stroke(
                egui::Rect::from_min_max(at(2.0, 6.0), at(22.0, 17.0)),
                2.0 * s,
                stroke,
                egui::StrokeKind::Inside,
            );
            for x in [6.0, 10.0, 14.0, 18.0] {
                line(&[(x, 10.0), (x, 13.0)]);
                line(&[(x, 17.0), (x, 20.0)]);
            }
        }
        Icon::Chart => {
            line(&[(3.0, 19.0), (3.0, 5.0)]);
            line(&[(3.0, 19.0), (22.0, 19.0)]);
            line(&[(5.0, 14.0), (10.0, 9.0), (14.0, 12.0), (20.0, 5.0)]);
        }
        Icon::Refresh => {
            let points: Vec<_> = (0..=40)
                .map(|i| {
                    let angle = i as f32 / 40.0 * std::f32::consts::PI * 1.75;
                    at(12.0 + angle.cos() * 9.0, 12.0 + angle.sin() * 9.0)
                })
                .collect();
            p.add(egui::Shape::line(points, stroke));
            line(&[(18.36, 5.64), (21.0, 8.0)]);
            line(&[(16.0, 8.0), (21.0, 8.0), (21.0, 3.0)]);
        }
        Icon::Copy => {
            p.rect_stroke(
                egui::Rect::from_min_max(at(8.0, 8.0), at(21.0, 21.0)),
                2.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[
                (16.0, 5.0),
                (16.0, 3.0),
                (3.0, 3.0),
                (3.0, 16.0),
                (5.0, 16.0),
            ]);
        }
        Icon::Download => {
            line(&[(12.0, 3.0), (12.0, 15.0)]);
            line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
            line(&[(3.0, 16.0), (3.0, 21.0), (21.0, 21.0), (21.0, 16.0)]);
        }
        Icon::Arrow => {
            line(&[(4.0, 12.0), (20.0, 12.0)]);
            line(&[(14.0, 6.0), (20.0, 12.0), (14.0, 18.0)]);
        }
        Icon::Check => line(&[(4.0, 12.0), (9.0, 17.0), (20.0, 6.0)]),
        Icon::List => {
            for y in [5.0, 12.0, 19.0] {
                line(&[(8.0, y), (21.0, y)]);
                p.circle_filled(at(3.0, y), s, color);
            }
        }
        Icon::Grid => {
            for x in [3.0, 14.0] {
                for y in [3.0, 14.0] {
                    p.rect_stroke(
                        egui::Rect::from_min_max(at(x, y), at(x + 7.0, y + 7.0)),
                        1.0,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        Icon::Alert => {
            line(&[(12.0, 3.0), (22.0, 21.0), (2.0, 21.0), (12.0, 3.0)]);
            line(&[(12.0, 9.0), (12.0, 14.0)]);
            p.circle_filled(at(12.0, 17.0), s, color);
        }
        Icon::Folder => {
            line(&[
                (2.0, 6.0),
                (9.0, 6.0),
                (12.0, 9.0),
                (22.0, 9.0),
                (22.0, 21.0),
                (2.0, 21.0),
                (2.0, 6.0),
            ]);
        }
        Icon::Sliders => {
            line(&[(3.0, 7.0), (12.0, 7.0)]);
            line(&[(18.0, 7.0), (21.0, 7.0)]);
            p.circle_stroke(at(15.0, 7.0), 3.0 * s, stroke);
            line(&[(3.0, 17.0), (6.0, 17.0)]);
            line(&[(12.0, 17.0), (21.0, 17.0)]);
            p.circle_stroke(at(9.0, 17.0), 3.0 * s, stroke);
        }
        Icon::Logs => {
            line(&[
                (14.0, 2.0),
                (5.0, 2.0),
                (4.0, 3.0),
                (4.0, 21.0),
                (5.0, 22.0),
                (19.0, 22.0),
                (20.0, 21.0),
                (20.0, 8.0),
                (14.0, 2.0),
            ]);
            line(&[(14.0, 2.0), (14.0, 8.0), (20.0, 8.0)]);
            line(&[(8.0, 13.0), (16.0, 13.0)]);
            line(&[(8.0, 17.0), (16.0, 17.0)]);
            line(&[(8.0, 9.0), (9.0, 9.0)]);
        }
        Icon::Inspect => {
            line(&[(7.0, 3.0), (3.0, 3.0), (3.0, 9.0)]);
            line(&[(17.0, 3.0), (21.0, 3.0), (21.0, 9.0)]);
            line(&[(3.0, 15.0), (3.0, 21.0), (9.0, 21.0)]);
            p.circle_stroke(at(12.0, 11.0), 4.5 * s, stroke);
            line(&[(15.5, 14.5), (21.0, 20.0)]);
        }
        Icon::Cpu => {
            p.rect_stroke(
                egui::Rect::from_min_max(at(4.0, 4.0), at(20.0, 20.0)),
                2.0 * s,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                egui::Rect::from_min_max(at(9.0, 9.0), at(15.0, 15.0)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            for n in [9.0, 15.0] {
                line(&[(n, 1.0), (n, 4.0)]);
                line(&[(n, 20.0), (n, 23.0)]);
                line(&[(1.0, n), (4.0, n)]);
                line(&[(20.0, n), (23.0, n)]);
            }
        }
        Icon::Memory => {
            line(&[
                (5.0, 4.0),
                (19.0, 4.0),
                (22.0, 12.0),
                (22.0, 19.0),
                (2.0, 19.0),
                (2.0, 12.0),
                (5.0, 4.0),
            ]);
            line(&[(2.0, 12.0), (22.0, 12.0)]);
            p.circle_filled(at(6.0, 16.0), s, color);
            p.circle_filled(at(10.0, 16.0), s, color);
        }
        Icon::Network => {
            for (x, y) in [(9.0, 2.0), (3.0, 16.0), (15.0, 16.0)] {
                p.rect_stroke(
                    egui::Rect::from_min_max(at(x, y), at(x + 6.0, y + 6.0)),
                    s,
                    stroke,
                    egui::StrokeKind::Middle,
                );
            }
            line(&[(12.0, 8.0), (12.0, 12.0)]);
            line(&[(6.0, 16.0), (6.0, 12.0), (18.0, 12.0), (18.0, 16.0)]);
        }
        Icon::More => {
            for x in [5.0, 12.0, 19.0] {
                p.circle_filled(at(x, 12.0), 1.5 * s, color);
            }
        }
        Icon::Stop => {
            p.rect_stroke(
                egui::Rect::from_min_max(at(5.0, 5.0), at(19.0, 19.0)),
                2.0 * s,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Pause => {
            line(&[(8.0, 5.0), (8.0, 19.0)]);
            line(&[(16.0, 5.0), (16.0, 19.0)]);
        }
        Icon::Play => line(&[(7.0, 4.0), (20.0, 12.0), (7.0, 20.0), (7.0, 4.0)]),
        Icon::ChevronRight => line(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]),
        Icon::ChevronDown => line(&[(5.0, 9.0), (12.0, 16.0), (19.0, 9.0)]),
        Icon::ChevronUp => line(&[(5.0, 15.0), (12.0, 8.0), (19.0, 15.0)]),
    }
}

pub fn copy_button(ui: &mut egui::Ui, label: &str, text: &str) {
    let id = ui.make_persistent_id(("copied", label, text));
    let time = ui.input(|i| i.time);
    let copied = ui
        .data(|d| d.get_temp::<f64>(id))
        .is_some_and(|at| time - at < 1.5);
    if button(
        ui,
        if copied { Icon::Check } else { Icon::Copy },
        if copied { "Copied" } else { label },
        Kind::Ghost,
    )
    .clicked()
    {
        ui.ctx().copy_text(text.into());
        ui.data_mut(|d| d.insert_temp(id, time));
    }
}

/// Reserve the reference's titlebar height while retaining native macOS traffic lights.
pub fn native_titlebar(ctx: &egui::Context) {
    native_titlebar_height(ctx, 36.0);
}
pub fn native_titlebar_height(ctx: &egui::Context, height: f32) {
    let c = docker::Colors::new(ctx.style().visuals.dark_mode);
    egui::TopBottomPanel::top("native-titlebar")
        .exact_height(height)
        .frame(Frame::new().fill(c.toolbar))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let drag = ui.interact(rect, ui.id().with("title-drag"), Sense::click_and_drag());
            if drag.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0_f32, c.border),
            );
            docker::label(
                ui,
                egui::Rect::from_min_size(
                    rect.min + Vec2::new(84.0, 0.0),
                    Vec2::new(300.0, height),
                ),
                "Console — SSH & Docker",
                12.0,
                docker::SEMIBOLD,
                c.muted,
            );
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atlas_budget_respects_renderer_limits_and_native_text_scale() {
        for renderer_limit in [2048, 16384] {
            let ctx = egui::Context::default();
            install(&ctx);
            ctx.set_pixels_per_point(2.0);
            let mut input = egui::RawInput {
                max_texture_side: Some(renderer_limit),
                ..Default::default()
            };
            limit_texture_size(&mut input);
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.label("Retina • café → λ 🐳");
                });
                ctx.fonts(|fonts| {
                    assert_eq!(fonts.max_texture_side(), renderer_limit.min(4096));
                    assert!(fonts.font_image_size()[0] <= 4096);
                });
                assert_eq!(ctx.pixels_per_point(), 2.0);
            });
        }
    }
    #[test]
    fn system_fonts_share_immutable_bytes_across_contexts() {
        let backing = || {
            let ctx = egui::Context::default();
            install(&ctx);
            let mut fonts = Vec::new();
            let _ = ctx.run(Default::default(), |ctx| {
                fonts = ctx.fonts(|view| {
                    ["System", "Menlo"]
                        .iter()
                        .filter_map(|name| view.definitions().font_data.get(*name))
                        .map(|data| match &data.font {
                            std::borrow::Cow::Borrowed(bytes) => {
                                (bytes.as_ptr() as usize, bytes.len())
                            }
                            std::borrow::Cow::Owned(_) => {
                                panic!("System font bytes would be copied into each parser")
                            }
                        })
                        .collect()
                });
            });
            fonts
        };
        assert_eq!(backing(), backing());
    }
    #[test]
    fn controls_support_keyboard_activation_and_disabled_states() {
        let ctx = egui::Context::default();
        install(&ctx);
        let draw = |events, enabled, focus| {
            let mut clicked = false;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(500.0, 300.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.add_enabled_ui(enabled, |ui| {
                            let r = button(ui, Icon::Check, "Apply", Kind::Selected);
                            if focus {
                                r.request_focus();
                            }
                            clicked = r.clicked();
                        });
                    });
                },
            );
            clicked
        };
        assert!(!draw(vec![], true, true));
        let enter = |pressed| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert!(draw(vec![enter(true)], true, false));
        assert!(!draw(vec![enter(false)], false, false));
        assert!(!draw(vec![enter(true)], false, false));
    }
}
