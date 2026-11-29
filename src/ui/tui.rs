//! Terminal-UI language shared by the connected screens: square frames whose
//! titles sit in the top border (tmux/btop style), inverse-video selection,
//! bracketed key hints and character-cell meters. All sizes are logical pixels;
//! callers on the scaled workspace canvas convert with `workspace::px` first.
use super::{console, docker as d, *};

/// Monospace font used by every TUI control.
pub fn mono(size: f32) -> FontId {
    d::font(size, d::MONO)
}
/// Bold monospace, for titles and the selected tab.
pub fn bold(size: f32) -> FontId {
    d::font(size, console::SEMIBOLD)
}

/// One coloured run of text inside a border title or key hint.
pub type Part<'a> = (&'a str, Color32);

/// Square 1px frame. Titles are cut into its top edge with [`title`].
pub fn frame(ui: &egui::Ui, rect: egui::Rect, fill: Color32, border: Color32) {
    ui.painter().rect(
        rect,
        0.0,
        fill,
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
}

/// Which end of a frame's top edge a title starts from.
#[derive(Clone, Copy, PartialEq)]
pub enum Edge {
    Left,
    Right,
}

/// Paints coloured `parts` over a frame's top edge, masking the border behind
/// them with `background` (the colour outside the frame). Returns the label's
/// rect so callers can make it interactive or place the next title beside it.
pub fn title(
    ui: &egui::Ui,
    frame: egui::Rect,
    edge: Edge,
    offset: f32,
    parts: &[Part<'_>],
    font: FontId,
    background: Color32,
) -> egui::Rect {
    let galleys: Vec<_> = parts
        .iter()
        .map(|(text, color)| {
            ui.painter()
                .layout_no_wrap((*text).to_owned(), font.clone(), *color)
        })
        .collect();
    let width: f32 = galleys.iter().map(|g| g.size().x).sum::<f32>() + 12.0;
    let height = galleys.iter().map(|g| g.size().y).fold(font.size, f32::max);
    let left = match edge {
        Edge::Left => frame.left() + offset,
        Edge::Right => frame.right() - offset - width,
    };
    let rect = egui::Rect::from_min_size(
        egui::pos2(left, frame.top() - height / 2.0),
        Vec2::new(width, height),
    );
    ui.painter().rect_filled(rect, 0.0, background);
    let mut x = rect.left() + 6.0;
    for (galley, (_, color)) in galleys.into_iter().zip(parts) {
        let advance = galley.size().x;
        ui.painter().galley(
            egui::pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            *color,
        );
        x += advance;
    }
    rect
}

/// Colours for inverse-video selection: a solid accent block with dark text.
pub fn inverse(ui: &egui::Ui) -> (Color32, Color32) {
    let c = d::colors(ui);
    if ui.visuals().dark_mode {
        (c.blue, c.canvas)
    } else {
        (c.blue, Color32::WHITE)
    }
}

/// A tab drawn as plain text, or as an inverse block when selected.
pub fn tab(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    text: &str,
    selected: bool,
    size: f32,
) -> Response {
    let muted = d::colors(ui).muted;
    tab_colored(ui, rect, id, text, selected, size, muted)
}

/// [`tab`] with an explicit colour for its unselected text, such as a log level.
pub fn tab_colored(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    text: &str,
    selected: bool,
    size: f32,
    idle: Color32,
) -> Response {
    let c = d::colors(ui);
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, text)
    });
    let (fill, color, font) = if selected {
        let (fill, text) = inverse(ui);
        (fill, text, bold(size))
    } else if response.hovered() || response.has_focus() {
        (c.elevated, c.text, mono(size))
    } else {
        (Color32::TRANSPARENT, idle, mono(size))
    };
    ui.painter().rect_filled(rect, 0.0, fill);
    if response.has_focus() && !selected {
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0_f32, c.blue),
            egui::StrokeKind::Inside,
        );
    }
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// How a bracketed button is coloured.
#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    /// Bordered text; the key hint is accent-coloured.
    Plain,
    /// The view's primary action, drawn in the selection colours.
    Accent,
    /// Destructive or session-ending actions; the key hint and hover are red.
    Danger,
}

/// A square bordered button. `key` is a real shortcut shown as `[key]` before
/// the label; pass `None` when the action has no shortcut.
pub fn button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: impl std::hash::Hash,
    key: Option<&str>,
    label: &str,
    tone: Tone,
    size: f32,
) -> Response {
    let c = d::colors(ui);
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    let hot = (response.hovered() || response.has_focus()) && ui.is_enabled();
    let (fill, border, text) = match tone {
        Tone::Accent => (c.selected, c.selected_border, c.selected_text),
        Tone::Danger if hot => (
            super::RED.gamma_multiply(0.12),
            super::RED.gamma_multiply(0.5),
            c.text,
        ),
        _ if hot => (c.elevated, c.card_border, c.text),
        _ => (Color32::TRANSPARENT, c.card_border, c.muted),
    };
    let dim = |color: Color32| {
        if ui.is_enabled() {
            color
        } else {
            color.gamma_multiply(0.45)
        }
    };
    ui.painter().rect(
        rect,
        0.0,
        dim(fill),
        Stroke::new(
            1.0_f32,
            if response.has_focus() {
                c.blue
            } else {
                dim(border)
            },
        ),
        egui::StrokeKind::Inside,
    );
    let key_color = match tone {
        Tone::Danger => super::RED,
        Tone::Accent => c.selected_text,
        Tone::Plain => c.blue,
    };
    let mut parts: Vec<Part<'_>> = vec![];
    if let Some(key) = key {
        parts.extend([("[", text), (key, key_color), ("] ", text)]);
    }
    parts.push((label, text));
    let font = if tone == Tone::Accent {
        bold(size)
    } else {
        mono(size)
    };
    let galleys: Vec<_> = parts
        .iter()
        .map(|(t, color)| {
            ui.painter()
                .layout_no_wrap((*t).to_owned(), font.clone(), dim(*color))
        })
        .collect();
    let width: f32 = galleys.iter().map(|g| g.size().x).sum();
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let mut x = (rect.center().x - width / 2.0).max(rect.left() + 6.0);
    for galley in galleys {
        let advance = galley.size().x;
        painter.galley(
            egui::pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            text,
        );
        x += advance;
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Width a button needs for its key hint and label at `size`.
pub fn button_width(ui: &egui::Ui, key: Option<&str>, label: &str, size: f32) -> f32 {
    let text = match key {
        Some(key) => format!("[{key}] {label}"),
        None => label.to_owned(),
    };
    ui.painter()
        .layout_no_wrap(text, mono(size), Color32::WHITE)
        .size()
        .x
        + 18.0
}

/// Pitch of one meter or sparkline cell, including its 1px gap.
pub const CELL: f32 = 4.0;

/// Number of whole cells that fit across `width`.
pub fn cells(width: f32) -> usize {
    (width / CELL).floor().max(0.0) as usize
}

/// Filled cells for `fraction` of `total`. Any non-zero share shows at least one
/// cell, so a small but real value never reads as empty.
pub fn filled(fraction: f64, total: usize) -> usize {
    if !fraction.is_finite() || fraction <= 0.0 || total == 0 {
        return 0;
    }
    ((fraction.min(1.0) * total as f64).round() as usize).clamp(1, total)
}

/// A horizontal meter made of discrete cells, like `███░░░` in a terminal.
pub fn meter(ui: &egui::Ui, rect: egui::Rect, fraction: f64, color: Color32) {
    meter_segments(ui, rect, &[(fraction, color)]);
}

/// A cell meter with stacked segments (for example used and cached memory).
pub fn meter_segments(ui: &egui::Ui, rect: egui::Rect, segments: &[(f64, Color32)]) {
    let total = cells(rect.width());
    let track = d::colors(ui).border;
    let mut colors = vec![track; total];
    let mut start = 0;
    for (fraction, color) in segments {
        let count = filled(*fraction, total).min(total - start);
        for cell in &mut colors[start..start + count] {
            *cell = *color;
        }
        start += count;
    }
    for (index, color) in colors.into_iter().enumerate() {
        let x = rect.left() + index as f32 * CELL;
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(x, rect.top()),
                Vec2::new(CELL - 1.0, rect.height()),
            ),
            0.0,
            color,
        );
    }
}

/// Quantises a 0–1 value to one of eight cell heights (`▁` to `█`); zero stays
/// empty and any positive value shows at least the lowest step.
pub fn spark_level(value: f32) -> usize {
    if !value.is_finite() || value <= 0.0 {
        0
    } else {
        ((value.min(1.0) * 8.0).ceil() as usize).clamp(1, 8)
    }
}

/// A sparkline of column cells, newest value on the right, like `▁▂▅▇`.
pub fn spark(ui: &egui::Ui, rect: egui::Rect, values: &[f32], color: Color32) {
    let columns = cells(rect.width());
    let track = d::colors(ui).border;
    let shown = &values[values.len().saturating_sub(columns)..];
    let first = columns - shown.len();
    for column in 0..columns {
        let x = rect.left() + column as f32 * CELL;
        let base = egui::Rect::from_min_size(
            egui::pos2(x, rect.bottom() - 1.0),
            Vec2::new(CELL - 1.0, 1.0),
        );
        ui.painter().rect_filled(base, 0.0, track);
        if column < first {
            continue;
        }
        let level = spark_level(shown[column - first]);
        if level > 0 {
            let height = rect.height() * level as f32 / 8.0;
            ui.painter().rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x, rect.bottom() - height),
                    egui::pos2(x + CELL - 1.0, rect.bottom()),
                ),
                0.0,
                color,
            );
        }
    }
}

/// A solid status-bar block such as `SSH` or the clock.
pub fn block(
    ui: &egui::Ui,
    rect: egui::Rect,
    text: &str,
    fill: Color32,
    color: Color32,
    size: f32,
) {
    ui.painter().rect_filled(rect, 0.0, fill);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), bold(size), color);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
}

/// One line of text clipped to `rect`, aligned left or right and vertically
/// centred. Long values are elided and keep their full text on hover.
pub fn text(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: &str,
    font: FontId,
    color: Color32,
    right: bool,
) -> Response {
    let mut job =
        egui::text::LayoutJob::simple(text.to_owned(), font, color, rect.width().max(1.0));
    job.wrap.max_rows = 1;
    let galley = ui.painter().layout_job(job);
    let x = if right {
        rect.right() - galley.size().x
    } else {
        rect.left()
    };
    let truncated = galley.elided;
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(
            egui::pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    let response = ui.interact(
        rect,
        ui.id()
            .with(("tui-text", rect.min.x.to_bits(), rect.min.y.to_bits())),
        Sense::hover(),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), text));
    if truncated {
        response.on_hover_text(text)
    } else {
        response
    }
}

/// Paints coloured `parts` on one line starting at `left`, vertically centred
/// on `center_y`, clipped to `clip`. Returns the painted width.
pub fn parts(
    ui: &egui::Ui,
    left: f32,
    center_y: f32,
    parts: &[Part<'_>],
    font: FontId,
    clip: egui::Rect,
) -> f32 {
    let painter = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
    let mut x = left;
    for (text, color) in parts {
        let galley = painter.layout_no_wrap((*text).to_owned(), font.clone(), *color);
        let advance = galley.size().x;
        painter.galley(
            egui::pos2(x, center_y - galley.size().y / 2.0),
            galley,
            *color,
        );
        x += advance;
    }
    x - left
}

/// Width of `text` in the monospace font at `size`.
pub fn text_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), mono(size), Color32::WHITE)
        .size()
        .x
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meters_never_hide_small_values_or_overflow() {
        assert_eq!(filled(0.0, 20), 0);
        assert_eq!(filled(0.001, 20), 1);
        assert_eq!(filled(0.5, 20), 10);
        assert_eq!(filled(3.0, 20), 20);
        assert_eq!(filled(f64::NAN, 20), 0);
        assert_eq!(filled(0.5, 0), 0);
        assert_eq!(cells(41.0), 10);
    }
    #[test]
    fn spark_levels_cover_eight_steps() {
        assert_eq!(spark_level(0.0), 0);
        assert_eq!(spark_level(0.01), 1);
        assert_eq!(spark_level(0.5), 4);
        assert_eq!(spark_level(1.0), 8);
        assert_eq!(spark_level(7.0), 8);
        assert_eq!(spark_level(f32::NAN), 0);
    }
}
