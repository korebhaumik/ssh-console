//! Logical-pixel tokens and controls for the supplied connection-screen reference.
use super::{console as c, docker as d, *};

#[derive(Clone, Copy)]
pub struct Colors {
    pub canvas: Color32,
    pub panel: Color32,
    pub sidebar: Color32,
    pub input: Color32,
    pub border: Color32,
    pub input_border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub blue: Color32,
}
pub fn colors(ui: &egui::Ui) -> Colors {
    if ui.visuals().dark_mode {
        Colors {
            canvas: Color32::from_rgb(8, 11, 16),
            panel: Color32::from_rgb(11, 15, 23),
            sidebar: Color32::from_rgb(8, 11, 17),
            input: Color32::from_rgb(6, 9, 14),
            border: Color32::from_rgb(28, 38, 56),
            input_border: Color32::from_rgb(28, 37, 54),
            text: Color32::from_rgb(226, 232, 240),
            muted: Color32::from_rgb(148, 163, 184),
            faint: Color32::from_rgb(100, 116, 139),
            blue: Color32::from_rgb(96, 165, 250),
        }
    } else {
        let p = Palette::new(false);
        Colors {
            canvas: p.canvas,
            panel: p.surface,
            sidebar: p.input,
            input: Color32::WHITE,
            border: p.border,
            input_border: p.border,
            text: p.text,
            muted: p.muted,
            faint: p.faint,
            blue: p.blue,
        }
    }
}
pub fn style(ui: &mut egui::Ui) {
    c::style(ui);
    let p = colors(ui);
    ui.style_mut().visuals.selection.bg_fill = p.blue.gamma_multiply(0.25);
    ui.style_mut().visuals.widgets.inactive.bg_fill = p.input;
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.input_border);
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.blue);
}
pub fn caption(ui: &mut egui::Ui, rect: egui::Rect, text: &str) {
    let p = colors(ui);
    let font = if text == "SAVED CONNECTIONS" {
        d::font(10.0, c::SEMIBOLD)
    } else {
        c::font(10.0)
    };
    let mut job = egui::text::LayoutJob::simple(text.into(), font, p.muted, rect.width());
    job.sections[0].format.extra_letter_spacing = 0.5;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(rect.min, galley, p.muted);
}
pub fn field(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    value: &mut String,
    hint: &str,
    id: &str,
    secret: bool,
) -> Response {
    let p = colors(ui);
    let shape = ui.painter().add(egui::Shape::Noop);
    let response = c::slot(ui, rect.shrink2(Vec2::new(1.0, 0.0)), id, |ui| {
        ui.add_sized(
            ui.available_size(),
            egui::TextEdit::singleline(value)
                .id_salt(id)
                .font(c::font(12.0))
                .frame(false)
                .margin(egui::vec2(11.0, 8.0))
                .password(secret)
                .hint_text(RichText::new(hint).color(p.faint)),
        )
    });
    ui.painter()
        .set(shape, egui::Shape::rect_filled(rect, 3.0, p.input));
    ui.painter().rect_stroke(
        rect,
        3.0,
        Stroke::new(
            1.0_f32,
            if response.has_focus() {
                p.blue
            } else {
                p.input_border
            },
        ),
        egui::StrokeKind::Inside,
    );
    #[cfg(test)]
    ui.data_mut(|data| data.insert_temp(egui::Id::new(("login-field", id)), rect));
    response
}
pub fn port(ui: &mut egui::Ui, rect: egui::Rect, value: &mut String) {
    if field(ui, rect, value, "22", "connect_port", false).changed() {
        value.retain(|ch| ch.is_ascii_digit());
        value.truncate(5);
    }
    for (index, icon) in [Icon::ChevronUp, Icon::ChevronDown].into_iter().enumerate() {
        if c::button(
            ui,
            d::at(
                rect.min,
                rect.width() - 25.0,
                3.0 + index as f32 * 14.0,
                18.0,
                14.0,
            ),
            ("port-step", index),
            Some(icon),
            "",
            Kind::Ghost,
        )
        .clicked()
        {
            let current = value.parse::<u16>().unwrap_or(22);
            *value = if index == 0 {
                current.saturating_add(1).max(1)
            } else {
                current.saturating_sub(1).max(1)
            }
            .to_string();
        }
    }
}
pub fn secret(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    value: &mut String,
    reveal: &mut bool,
    hint: &str,
    id: &str,
) {
    let p = colors(ui);
    let shape = ui.painter().add(egui::Shape::Noop);
    let input = egui::Rect::from_min_max(
        rect.min + Vec2::new(1.0, 0.0),
        rect.max - Vec2::new(32.0, 0.0),
    );
    let response = c::slot(ui, input, id, |ui| {
        ui.add_sized(
            ui.available_size(),
            egui::TextEdit::singleline(value)
                .id_salt(id)
                .font(c::font(12.0))
                .frame(false)
                .margin(egui::vec2(11.0, 8.0))
                .password(!*reveal)
                .hint_text(RichText::new(hint).color(p.faint)),
        )
    });
    ui.painter()
        .set(shape, egui::Shape::rect_filled(rect, 3.0, p.input));
    ui.painter().rect_stroke(
        rect,
        3.0,
        Stroke::new(
            1.0_f32,
            if response.has_focus() {
                p.blue
            } else {
                p.input_border
            },
        ),
        egui::StrokeKind::Inside,
    );
    #[cfg(test)]
    ui.data_mut(|data| data.insert_temp(egui::Id::new(("login-field", id)), rect));
    if c::button(
        ui,
        d::at(rect.min, rect.width() - 29.0, 4.0, 24.0, 26.0),
        (id, "reveal"),
        Some(if *reveal { Icon::EyeOff } else { Icon::Eye }),
        "",
        Kind::Ghost,
    )
    .on_hover_text(if *reveal {
        "Hide secret"
    } else {
        "Show secret"
    })
    .clicked()
    {
        *reveal = !*reveal;
    }
}
pub fn checkbox(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    value: &mut bool,
    label: &str,
    id: &str,
) -> Response {
    let p = colors(ui);
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    if response.clicked() {
        *value = !*value;
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, label)
    });
    let box_rect = d::at(rect.min, 0.0, (rect.height() - 14.0) / 2.0, 14.0, 14.0);
    d::panel(
        ui,
        box_rect,
        if *value {
            Color32::from_rgb(0, 122, 255)
        } else {
            p.input
        },
        if response.has_focus() {
            p.blue
        } else {
            p.border
        },
        3.0,
    );
    if *value {
        d::glyph(ui, box_rect, Icon::Check, 12.0, Color32::WHITE);
    }
    d::label(
        ui,
        d::at(rect.min, 22.0, 0.0, rect.width() - 22.0, rect.height()),
        label,
        12.0,
        d::SANS,
        p.text,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
pub fn connect(ui: &mut egui::Ui, rect: egui::Rect, enabled: bool, connecting: bool) -> Response {
    let response = ui
        .add_enabled_ui(enabled, |ui| {
            ui.interact(rect, ui.id().with("connect-session"), Sense::click())
        })
        .inner;
    let hover = response.hovered() || response.has_focus();
    let top = if hover {
        Color32::from_rgb(59, 130, 246)
    } else {
        Color32::from_rgb(37, 99, 235)
    };
    let bottom = if hover {
        Color32::from_rgb(37, 99, 235)
    } else {
        Color32::from_rgb(29, 78, 216)
    };
    let opacity = if enabled || connecting { 1.0 } else { 0.45 };
    ui.painter().add(
        egui::epaint::Shadow {
            offset: [0, 4],
            blur: 20,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(
                37,
                99,
                235,
                if enabled || connecting { 100 } else { 20 },
            ),
        }
        .as_shape(rect, 6.0),
    );
    ui.painter()
        .rect_filled(rect, 5.0, bottom.gamma_multiply(opacity));
    // Thin horizontal bands keep rounded corners while reproducing the CSS gradient.
    for y in 1..rect.height() as usize - 1 {
        let t = y as f32 / rect.height();
        let mix = |a: u8, b: u8| (a as f32 * (1.0 - t) + b as f32 * t) as u8;
        let color = Color32::from_rgb(
            mix(top.r(), bottom.r()),
            mix(top.g(), bottom.g()),
            mix(top.b(), bottom.b()),
        )
        .gamma_multiply(opacity);
        let inset = if !(4.0..rect.height() - 4.0).contains(&(y as f32)) {
            3.0
        } else {
            1.0
        };
        ui.painter().hline(
            rect.left() + inset..=rect.right() - inset,
            rect.top() + y as f32,
            Stroke::new(1.0_f32, color),
        );
    }
    ui.painter().rect_stroke(
        rect,
        5.0,
        Stroke::new(
            1.0_f32,
            Color32::from_rgb(59, 130, 246).gamma_multiply(opacity),
        ),
        egui::StrokeKind::Inside,
    );
    let text = if connecting {
        "Connecting to host…"
    } else {
        "Connect session"
    };
    let color = Color32::from_rgb(248, 250, 252).gamma_multiply(opacity);
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), d::font(12.0, d::MEDIUM), color);
    let left = rect.center().x - (galley.size().x + 26.0) / 2.0;
    let icon = d::at(rect.min, left - rect.left(), 0.0, 16.0, rect.height());
    if connecting {
        super::loading::indicator(ui, icon, color);
    } else {
        d::glyph(ui, icon, Icon::Arrow, 16.0, color);
    }
    ui.painter().galley(
        egui::pos2(left + 26.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    #[cfg(test)]
    ui.data_mut(|data| data.insert_temp(egui::Id::new("login-connect"), rect));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn canvas(ui: &egui::Ui, rect: egui::Rect) {
    let p = colors(ui);
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, p.canvas);
    if rect.height() > 100.0 {
        let center = egui::pos2(rect.center().x, rect.top());
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(
            center,
            Color32::from_rgba_unmultiplied(
                37,
                99,
                235,
                if ui.visuals().dark_mode { 25 } else { 8 },
            ),
        );
        for index in 0..=64 {
            let angle = std::f32::consts::TAU * index as f32 / 64.0;
            mesh.colored_vertex(
                center
                    + egui::vec2(
                        angle.cos() * rect.width() * 0.6,
                        angle.sin() * rect.height() * 0.65,
                    ),
                Color32::TRANSPARENT,
            );
            if index > 0 {
                mesh.add_triangle(0, index, index + 1);
            }
        }
        painter.add(mesh);
    }
    let dot = if ui.visuals().dark_mode {
        Color32::from_white_alpha(10)
    } else {
        Color32::from_black_alpha(12)
    };
    for x in (12..rect.width() as usize).step_by(24) {
        for y in (12..rect.height() as usize).step_by(24) {
            painter.circle_filled(rect.min + Vec2::new(x as f32, y as f32), 0.7, dot);
        }
    }
}
