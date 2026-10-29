//! Console-native loading: prompt cursors and indeterminate character cells.
use super::{console as c, docker as d, *};
use std::time::Duration;

fn tick(ui: &egui::Ui) -> usize {
    ui.ctx().request_repaint_after(Duration::from_millis(120));
    (ui.input(|input| input.time) / 0.12).rem_euclid(24.0) as usize
}

/// A shell prompt with a blinking block cursor, also used inside compact buttons.
pub fn indicator(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    if !ui.is_rect_visible(rect) || !rect.is_positive() {
        return;
    }
    let tick = tick(ui);
    let side = rect.width().min(rect.height()).min(18.0);
    let origin = rect.center() - Vec2::splat(side / 2.0);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.add(egui::Shape::line(
        vec![
            origin + Vec2::new(side * 0.08, side * 0.28),
            origin + Vec2::new(side * 0.36, side * 0.5),
            origin + Vec2::new(side * 0.08, side * 0.72),
        ],
        Stroke::new((side * 0.09).max(1.0), color),
    ));
    let cursor = egui::Rect::from_min_size(
        origin + Vec2::new(side * 0.56, side * 0.23),
        Vec2::new(side * 0.32, side * 0.56),
    );
    painter.rect_filled(
        cursor,
        0.0,
        color.gamma_multiply(if tick % 8 < 5 { 0.9 } else { 0.18 }),
    );
}

/// Character cells replace soft shimmer; a travelling cursor never implies a percentage.
pub fn skeleton(ui: &egui::Ui, rect: egui::Rect) {
    if !ui.is_rect_visible(rect) || !rect.is_positive() {
        return;
    }
    let tick = tick(ui);
    let colors = d::colors(ui);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let height = (rect.height() * 0.7).clamp(1.0, 12.0);
    let tall = rect.height() >= 12.0 && rect.width() >= 32.0;
    let inset = if tall { 5.0 } else { 0.0 };
    let content = rect.shrink2(Vec2::new(inset, 0.0));
    let count = (content.width() / ((height * 0.6).clamp(3.0, 7.0) + 2.0))
        .floor()
        .clamp(1.0, 48.0) as usize;
    let pitch = content.width() / count as f32;
    let cell_width = (pitch - 2.0).clamp(1.0, 7.0).min(content.width());
    let top = rect.center().y - height / 2.0;
    let active = tick * count / 24;
    let dim = colors
        .muted
        .gamma_multiply(if ui.visuals().dark_mode { 0.2 } else { 0.24 });
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(count * 4);
    mesh.indices.reserve(count * 6);
    for i in 0..count {
        let distance = (i + count - active) % count;
        let color = match distance {
            0 => colors.blue.gamma_multiply(0.68),
            1 => colors.blue.gamma_multiply(0.32),
            _ => dim,
        };
        let cell = egui::Rect::from_min_size(
            egui::pos2(content.left() + i as f32 * pitch, top),
            Vec2::new(cell_width, height),
        );
        mesh.add_colored_rect(cell, color);
    }
    painter.add(egui::Shape::mesh(mesh));
    if tall {
        let stroke = Stroke::new(1.0_f32, colors.faint.gamma_multiply(0.65));
        for (x, direction) in [(rect.left() + 2.0, 1.0), (rect.right() - 2.0, -1.0)] {
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(x + 2.0 * direction, top - 1.0),
                    egui::pos2(x, top - 1.0),
                    egui::pos2(x, top + height + 1.0),
                    egui::pos2(x + 2.0 * direction, top + height + 1.0),
                ],
                stroke,
            ));
        }
    }
}

/// Descriptive progress is exposed once; decorative cells stay silent.
pub fn status(ui: &mut egui::Ui, rect: egui::Rect, label: &str, font: FontId, color: Color32) {
    let size = font.size;
    let icon = egui::Rect::from_min_size(rect.min, Vec2::new(size * 1.4, rect.height()));
    indicator(ui, icon, color);
    let text_rect = egui::Rect::from_min_max(rect.min + Vec2::new(size * 2.0, 0.0), rect.max);
    let family = match &font.family {
        egui::FontFamily::Name(name) => name.as_ref(),
        egui::FontFamily::Monospace => d::MONO,
        egui::FontFamily::Proportional => d::SANS,
    };
    d::label(ui, text_rect, label, size, family, color);
}

/// A recessed console buffer with a prompt header and indented placeholder rows.
pub fn panel(ui: &mut egui::Ui, rect: egui::Rect, title: &str, subtitle: &str) {
    let colors = c::colors(ui);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 2.0, colors.viewport);
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0_f32, colors.border),
        egui::StrokeKind::Inside,
    );
    let header = d::at(
        rect.min,
        1.0,
        1.0,
        rect.width() - 2.0,
        34.0_f32.min(rect.height() - 2.0),
    );
    painter.rect_filled(header, 0.0, colors.header);
    painter.hline(
        header.x_range(),
        header.bottom(),
        Stroke::new(1.0_f32, colors.border),
    );
    status(
        ui,
        d::at(rect.min, 14.0, 6.0, rect.width() - 28.0, 24.0),
        title,
        d::font(12.0, d::MONO),
        colors.blue,
    );
    d::label(
        ui,
        d::at(rect.min, 16.0, 41.0, rect.width() - 32.0, 20.0),
        format!("// {subtitle}"),
        11.0,
        d::MONO,
        colors.faint,
    );
    let bottom = (rect.bottom() - 14.0).min(rect.top() + 133.0);
    if bottom > rect.top() + 77.0 {
        painter.vline(
            rect.left() + 19.0,
            rect.top() + 77.0..=bottom,
            Stroke::new(1.0_f32, colors.border),
        );
    }
    for (i, fraction) in [0.82, 0.62, 0.72].into_iter().enumerate() {
        let y = 78.0 + i as f32 * 22.0;
        if y + 7.0 < rect.height() - 12.0 {
            skeleton(
                ui,
                d::at(rect.min, 30.0, y, (rect.width() - 46.0) * fraction, 7.0),
            );
        }
    }
}
