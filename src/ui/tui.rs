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
        (Color32::TRANSPARENT, c.muted, mono(size))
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

/// Width of `text` in the monospace font at `size`.
pub fn text_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), mono(size), Color32::WHITE)
        .size()
        .x
}
