//! Shared native UI tokens and controls. Keep technical content in monospace,
//! with readable system typography and a single set of interaction states.
use eframe::egui::{self, Color32, FontId, Frame, Response, RichText, Sense, Stroke, Vec2};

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

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (path, name, family) in [
        (
            "/System/Library/Fonts/SFNS.ttf",
            "System",
            egui::FontFamily::Proportional,
        ),
        (
            "/System/Library/Fonts/Menlo.ttc",
            "Menlo",
            egui::FontFamily::Monospace,
        ),
    ] {
        if let Ok(data) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.into(), egui::FontData::from_owned(data).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, name.into());
        }
    }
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
pub fn inset(ui: &egui::Ui) -> Frame {
    let p = palette(ui);
    Frame::new()
        .fill(p.input)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(8.0)
        .inner_margin(12.0)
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
pub fn field<'a>(value: &'a mut String, hint: &'a str) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(value)
        .font(FontId::monospace(12.0))
        .hint_text(hint)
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
    Refresh,
    Copy,
    Download,
    Settings,
    Arrow,
    Check,
    Grid,
    List,
    Alert,
    Folder,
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
pub fn primary(ui: &mut egui::Ui, symbol: Icon, label: &str, width: f32) -> Response {
    control(ui, symbol, label, Kind::Primary, 40.0, Some(width))
}
pub fn segment(
    ui: &mut egui::Ui,
    symbol: Icon,
    label: &str,
    selected: bool,
    width: f32,
) -> Response {
    control(
        ui,
        symbol,
        label,
        if selected {
            Kind::Selected
        } else {
            Kind::Ghost
        },
        32.0,
        Some(width),
    )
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
    let galley = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(12.0), color);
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
    painter.rect(rect, 7.0, fill, border, egui::StrokeKind::Inside);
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
    let stroke = Stroke::new(1.6_f32, color);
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
        Icon::Terminal => {
            line(&[(4.0, 6.0), (10.0, 12.0), (4.0, 18.0)]);
            line(&[(13.0, 18.0), (21.0, 18.0)]);
        }
        Icon::Server => {
            rect(3.0, 21.0);
            line(&[(3.0, 12.0), (21.0, 12.0)]);
            p.circle_filled(at(7.0, 8.0), s, color);
            p.circle_filled(at(7.0, 16.0), s, color);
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
            p.circle_stroke(at(8.0, 8.0), 5.0 * s, stroke);
            line(&[(12.0, 12.0), (21.0, 21.0)]);
            line(&[(16.0, 16.0), (19.0, 13.0)]);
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
        Icon::Chart => {
            line(&[(3.0, 19.0), (3.0, 5.0)]);
            line(&[(3.0, 19.0), (22.0, 19.0)]);
            line(&[(5.0, 14.0), (10.0, 9.0), (14.0, 12.0), (20.0, 5.0)]);
        }
        Icon::Refresh => {
            line(&[
                (20.0, 9.0),
                (17.0, 4.0),
                (10.0, 3.0),
                (5.0, 7.0),
                (3.0, 13.0),
                (6.0, 19.0),
                (13.0, 21.0),
                (19.0, 17.0),
            ]);
            line(&[(20.0, 3.0), (20.0, 9.0), (14.0, 9.0)]);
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
        Icon::Settings => {
            p.circle_stroke(center, 7.0 * s, stroke);
            p.circle_stroke(center, 2.5 * s, stroke);
            for (x, y) in [(0.0, 9.0), (9.0, 0.0), (0.0, -9.0), (-9.0, 0.0)] {
                line(&[
                    (12.0 + x * 0.7, 12.0 + y * 0.7),
                    (12.0 + x * 1.15, 12.0 + y * 1.15),
                ]);
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;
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
