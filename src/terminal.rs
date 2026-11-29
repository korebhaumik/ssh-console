use crate::ssh::Command;
use eframe::egui::{
    self, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2, emath::GuiRounding,
};
use tokio::sync::mpsc;

#[derive(Default)]
struct Replies(Vec<u8>);
impl vt100::Callbacks for Replies {
    fn unhandled_csi(
        &mut self,
        screen: &mut vt100::Screen,
        i1: Option<u8>,
        _: Option<u8>,
        params: &[&[u16]],
        c: char,
    ) {
        let n = params.first().and_then(|p| p.first()).copied().unwrap_or(0);
        match (c, n, i1) {
            ('n', 5, None) => self.0.extend_from_slice(b"\x1b[0n"),
            ('n', 6, None) => {
                let (r, c) = screen.cursor_position();
                self.0
                    .extend_from_slice(format!("\x1b[{};{}R", r + 1, c + 1).as_bytes());
            }
            ('c', _, None) => self.0.extend_from_slice(b"\x1b[?1;2c"),
            ('c', _, Some(b'>')) => self.0.extend_from_slice(b"\x1b[>0;1;0c"),
            _ => {}
        }
    }
}
pub struct Terminal {
    pub id: u64,
    pub title: String,
    pub container: Option<String>,
    parser: vt100::Parser<Replies>,
    pub closed: bool,
    opened: bool,
    received_output: bool,
    selection: Option<((u16, u16), (u16, u16))>,
    focus_next: bool,
}
impl Terminal {
    pub fn new(id: u64, title: String, container: Option<String>) -> Self {
        Self {
            id,
            title,
            container,
            parser: vt100::Parser::new_with_callbacks(
                24.try_into().unwrap(),
                80.try_into().unwrap(),
                5000,
                Replies::default(),
            ),
            closed: false,
            opened: false,
            received_output: false,
            selection: None,
            focus_next: true,
        }
    }
    #[cfg(any(test, feature = "qa"))]
    pub fn qa_opening(&mut self) {
        self.opened = true;
    }

    pub fn feed(&mut self, bytes: &[u8], tx: Option<&mpsc::UnboundedSender<Command>>) {
        self.received_output |= !bytes.is_empty();
        self.parser.process(bytes);
        let replies = std::mem::take(&mut self.parser.callbacks_mut().0);
        if !replies.is_empty()
            && let Some(tx) = tx
        {
            let _ = tx.send(Command::Input(self.id, replies));
        }
    }
    pub fn close(&mut self, reason: &str) {
        self.closed = true;
        self.parser
            .process(format!("\r\n\x1b[90m— {reason} —\x1b[0m\r\n").as_bytes());
    }
    /// Current grid as (columns, rows).
    pub fn grid_size(&self) -> (u16, u16) {
        let (rows, cols) = self.parser.screen().size();
        (cols.get(), rows.get())
    }
    pub fn focus(&mut self) {
        self.focus_next = true;
    }
    pub fn selected_text(&self) -> String {
        if let Some((start, end)) = self.selection {
            let (a, b) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            self.parser
                .screen()
                .contents_between(a.0, a.1, b.0, b.1.saturating_add(1))
        } else {
            self.parser.screen().contents()
        }
    }
    pub fn ui(&mut self, ui: &mut egui::Ui, tx: Option<&mpsc::UnboundedSender<Command>>) {
        let dark = ui.visuals().dark_mode;
        let bg = if dark {
            Color32::from_rgb(5, 7, 11)
        } else {
            Color32::WHITE
        };
        let fg = if dark {
            Color32::from_rgb(203, 213, 225)
        } else {
            Color32::from_rgb(39, 39, 42)
        };
        let font = crate::ui::workspace::font(12.0);
        let glyph = ui
            .painter()
            .layout_no_wrap("M".into(), font.clone(), fg)
            .size();
        let cell_width = glyph.x;
        let cell_height = crate::ui::workspace::px(19.5);
        // Cells are taller than the font's row, so text and the caret share one
        // vertically centered glyph band instead of hugging the cell top.
        let text_top = ((cell_height - glyph.y) / 2.0).max(0.0);
        let (rect, response) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::splat(1.0)),
            Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, bg);
        let inner = rect.shrink(crate::ui::workspace::px(16.0));
        let cols = (inner.width() / cell_width).floor().clamp(2.0, 500.0) as u16;
        let rows = (inner.height() / cell_height).floor().clamp(1.0, 200.0) as u16;
        let size = (rows.try_into().unwrap(), cols.try_into().unwrap());
        if self.parser.screen().size() != size {
            self.parser.set_size(size.0, size.1);
            self.selection = None;
            if self.opened
                && let Some(tx) = tx
            {
                let _ = tx.send(Command::Resize(self.id, cols, rows));
            }
        }
        if !self.opened
            && !self.closed
            && let Some(tx) = tx
        {
            let _ = tx.send(Command::Open {
                id: self.id,
                container: self.container.clone(),
                cols,
                rows,
            });
            self.opened = true;
        }
        if self.opened && !self.received_output && !self.closed {
            crate::ui::loading::status(
                ui,
                Rect::from_min_size(inner.min, Vec2::new(inner.width(), 24.0)),
                "Opening shell",
                crate::ui::workspace::font(11.0),
                crate::ui::palette(ui).blue,
            );
        }
        if response.clicked() || self.focus_next {
            response.request_focus();
            self.focus_next = false;
        }
        let cell_at = |p: Pos2| -> (u16, u16) {
            (
                ((p.y - inner.min.y) / cell_height)
                    .floor()
                    .clamp(0.0, (rows - 1) as f32) as u16,
                ((p.x - inner.min.x) / cell_width)
                    .floor()
                    .clamp(0.0, (cols - 1) as f32) as u16,
            )
        };
        let mouse = self.parser.screen().mouse_protocol_mode() != vt100::MouseProtocolMode::None
            && !ui.input(|i| i.modifiers.shift);
        let mut input = Vec::new();
        if mouse && response.hovered() {
            let mode = self.parser.screen().mouse_protocol_mode();
            let encoding = self.parser.screen().mouse_protocol_encoding();
            // Borrow this frame's events instead of copying them; the body only
            // encodes bytes and never re-enters the context.
            ui.input(|i| {
                let down = i.pointer.primary_down();
                for event in &i.events {
                    match *event {
                        egui::Event::PointerButton {
                            pos,
                            button,
                            pressed,
                            modifiers,
                        } => {
                            let (r, c) = cell_at(pos);
                            let code = match button {
                                egui::PointerButton::Primary => 0,
                                egui::PointerButton::Middle => 1,
                                _ => 2,
                            };
                            if pressed || mode != vt100::MouseProtocolMode::Press {
                                input.extend(mouse_bytes(
                                    code + if modifiers.ctrl { 16 } else { 0 },
                                    c + 1,
                                    r + 1,
                                    pressed,
                                    encoding,
                                ));
                            }
                        }
                        egui::Event::PointerMoved(pos)
                            if mode == vt100::MouseProtocolMode::AnyMotion
                                || (mode == vt100::MouseProtocolMode::ButtonMotion && down) =>
                        {
                            let (r, c) = cell_at(pos);
                            input.extend(mouse_bytes(
                                if down { 32 } else { 35 },
                                c + 1,
                                r + 1,
                                true,
                                encoding,
                            ));
                        }
                        _ => {}
                    }
                }
            });
        } else {
            if response.drag_started()
                && let Some(pos) = ui.input(|i| i.pointer.press_origin())
            {
                let cell = cell_at(pos);
                self.selection = Some((cell, cell));
            }
            if response.dragged()
                && let Some(pos) = response.interact_pointer_pos()
                && let Some(selection) = &mut self.selection
            {
                selection.1 = cell_at(pos);
            }
            if response.clicked() {
                self.selection = None;
            }
            if response.double_clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                let (r, _) = cell_at(pos);
                self.selection = Some(((r, 0), (r, cols - 1)));
            }
        }
        if response.hovered() {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll.abs() > 0.1 {
                if mouse {
                    let (r, c) = cell_at(ui.input(|i| i.pointer.hover_pos()).unwrap_or(inner.min));
                    for _ in 0..(scroll.abs() / 15.0).ceil().clamp(1.0, 8.0) as usize {
                        input.extend(mouse_bytes(
                            if scroll > 0.0 { 64 } else { 65 },
                            c + 1,
                            r + 1,
                            true,
                            self.parser.screen().mouse_protocol_encoding(),
                        ));
                    }
                } else {
                    let current = self.parser.screen().scrollback() as isize;
                    self.parser.screen_mut().set_scrollback(
                        (current + (scroll / cell_height).round() as isize).max(0) as usize,
                    );
                    self.selection = None;
                }
            }
        }
        if response.has_focus() && ui.is_enabled() {
            for event in ui.input(|i| i.events.clone()) {
                match event {
                    egui::Event::Text(text) => input.extend(text.as_bytes()),
                    egui::Event::Paste(text) => {
                        if self.parser.screen().bracketed_paste() {
                            input.extend_from_slice(b"\x1b[200~");
                        }
                        input.extend(text.replace("\r\n", "\n").replace('\n', "\r").as_bytes());
                        if self.parser.screen().bracketed_paste() {
                            input.extend_from_slice(b"\x1b[201~");
                        }
                    }
                    egui::Event::Copy => ui.ctx().copy_text(self.selected_text()),
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        if modifiers.shift && matches!(key, Key::PageUp | Key::PageDown) {
                            let current = self.parser.screen().scrollback();
                            self.parser
                                .screen_mut()
                                .set_scrollback(if key == Key::PageUp {
                                    current + rows as usize
                                } else {
                                    current.saturating_sub(rows as usize)
                                });
                        } else {
                            input.extend(key_bytes(
                                key,
                                modifiers,
                                self.parser.screen().application_cursor(),
                            ));
                        }
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(text)) => input.extend(text.as_bytes()),
                    _ => {}
                }
            }
        }
        if !input.is_empty() && !self.closed {
            self.parser.screen_mut().set_scrollback(0);
            self.selection = None;
            if let Some(tx) = tx {
                let _ = tx.send(Command::Input(self.id, input));
            }
        }
        response.context_menu(|ui| {
            if ui.button("Copy selection / screen   ⌘C").clicked() {
                ui.ctx().copy_text(self.selected_text());
                ui.close();
            }
            ui.label("Paste with ⌘V · Shift + drag to select");
            if ui.button("Scroll to latest").clicked() {
                self.parser.screen_mut().set_scrollback(0);
                ui.close();
            }
        });
        let screen = self.parser.screen();
        let selection = self
            .selection
            .map(|(a, b)| if a <= b { (a, b) } else { (b, a) });
        // Text is painted as runs of same-style ASCII cells: one galley per run
        // instead of one per cell. The font is monospace and `cell_width` is its
        // advance, so ASCII runs stay on the grid. Other characters (wide, box
        // drawing, fallback glyphs) are still placed cell by cell.
        let mut run = Run::default();
        for row in 0..rows {
            let y = inner.min.y + row as f32 * cell_height;
            for col in 0..cols {
                let Some(cell) = screen.cell(row, col) else {
                    run.flush(&painter, &font);
                    continue;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let pos = Pos2::new(inner.min.x + col as f32 * cell_width, y);
                let cell_rect = Rect::from_min_size(
                    pos,
                    Vec2::new(
                        cell_width * if cell.is_wide() { 2.0 } else { 1.0 },
                        cell_height,
                    ),
                );
                let (mut foreground, mut background) =
                    (color(cell.fgcolor(), fg), color(cell.bgcolor(), bg));
                if cell.inverse() {
                    std::mem::swap(&mut foreground, &mut background);
                }
                if background != bg {
                    painter.rect_filled(cell_rect, 0.0, background);
                }
                if selection.is_some_and(|(a, b)| (row, col) >= a && (row, col) <= b) {
                    painter.rect_filled(
                        cell_rect,
                        0.0,
                        Color32::from_rgba_unmultiplied(76, 115, 236, 95),
                    );
                }
                // Written spaces and never-written cells are both blank.
                let contents = match cell.contents() {
                    " " => "",
                    contents => contents,
                };
                if cell.has_contents() && cell.underline() {
                    painter.line_segment(
                        [cell_rect.left_bottom(), cell_rect.right_bottom()],
                        Stroke::new(1.0_f32, foreground),
                    );
                }
                let ascii = !cell.is_wide()
                    && (contents.is_empty()
                        || (contents.len() == 1 && contents.as_bytes()[0].is_ascii_graphic()));
                let text_pos = pos + Vec2::new(0.0, text_top);
                if ascii {
                    run.push(text_pos, contents, foreground, cell.bold(), &painter, &font);
                } else {
                    run.flush(&painter, &font);
                    paint_text(&painter, text_pos, contents, &font, foreground, cell.bold());
                }
            }
            run.flush(&painter, &font);
        }
        let blinking = response.has_focus()
            && (!self.opened || self.received_output)
            && !screen.hide_cursor()
            && screen.scrollback() == 0
            && !self.closed;
        let phase = ui.input(|i| i.time % 1.0) as f32;
        if blinking {
            // Wake only at the next blink edge; output and input repaint on their own.
            let edge = if phase < CURSOR_ON { CURSOR_ON } else { 1.0 };
            ui.ctx().request_repaint_after_secs(edge - phase);
        }
        if blinking && phase < CURSOR_ON {
            let (r, c) = screen.cursor_position();
            // A thin bar spanning the glyph band, nudged over the cell edge so it
            // sits against the previous glyph rather than past its side bearing.
            let cursor = Rect::from_min_size(
                inner.min
                    + Vec2::new(
                        c as f32 * cell_width - CURSOR_WIDTH / 3.0,
                        r as f32 * cell_height + text_top,
                    ),
                Vec2::new(CURSOR_WIDTH, glyph.y),
            )
            .round_to_pixels(painter.pixels_per_point());
            painter.rect_filled(cursor, 0.0, Color32::from_rgb(76, 115, 236));
        }
        if screen.scrollback() > 0 {
            painter.text(
                rect.right_top() + Vec2::new(-10.0, 8.0),
                egui::Align2::RIGHT_TOP,
                format!("↑ {} lines", screen.scrollback()),
                FontId::monospace(10.0),
                Color32::from_rgb(76, 115, 236),
            );
        }
    }
}

/// A horizontal run of same-style ASCII cells painted as one galley.
#[derive(Default)]
struct Run {
    start: Pos2,
    text: String,
    color: Color32,
    bold: bool,
}
impl Run {
    /// Appends one cell (empty cells are spaces), flushing first on a style change.
    fn push(
        &mut self,
        pos: Pos2,
        contents: &str,
        color: Color32,
        bold: bool,
        painter: &egui::Painter,
        font: &FontId,
    ) {
        if contents.is_empty() {
            // Blank cells only extend a run in progress; leading blanks paint nothing.
            if !self.text.is_empty() {
                self.text.push(' ');
            }
            return;
        }
        if !self.text.is_empty() && (self.color != color || self.bold != bold) {
            self.flush(painter, font);
        }
        if self.text.is_empty() {
            (self.start, self.color, self.bold) = (pos, color, bold);
        }
        self.text.push_str(contents);
    }
    fn flush(&mut self, painter: &egui::Painter, font: &FontId) {
        let text = self.text.trim_end();
        if !text.is_empty() {
            paint_text(painter, self.start, text, font, self.color, self.bold);
        }
        self.text.clear();
    }
}

fn paint_text(
    painter: &egui::Painter,
    pos: Pos2,
    text: &str,
    font: &FontId,
    color: Color32,
    bold: bool,
) {
    if text.is_empty() {
        return;
    }
    painter.text(pos, egui::Align2::LEFT_TOP, text, font.clone(), color);
    if bold {
        painter.text(
            pos + Vec2::new(0.4, 0.0),
            egui::Align2::LEFT_TOP,
            text,
            font.clone(),
            color,
        );
    }
}

/// Fraction of each one-second blink period during which the cursor is drawn.
const CURSOR_ON: f32 = 0.55;
/// Width of the bar caret in points.
const CURSOR_WIDTH: f32 = 1.5;

fn mouse_bytes(
    code: u16,
    col: u16,
    row: u16,
    pressed: bool,
    encoding: vt100::MouseProtocolEncoding,
) -> Vec<u8> {
    if encoding == vt100::MouseProtocolEncoding::Sgr {
        format!(
            "\x1b[<{code};{col};{row}{}",
            if pressed { 'M' } else { 'm' }
        )
        .into_bytes()
    } else {
        vec![
            27,
            b'[',
            b'M',
            (if pressed { code } else { 3 } + 32) as u8,
            (col + 32).min(255) as u8,
            (row + 32).min(255) as u8,
        ]
    }
}
pub fn key_bytes(key: Key, modifiers: egui::Modifiers, application: bool) -> Vec<u8> {
    if modifiers.mac_cmd {
        return vec![];
    }
    if modifiers.ctrl {
        let name = key.name();
        if name.len() == 1 {
            let c = name.as_bytes()[0].to_ascii_uppercase();
            if (b'@'..=b'_').contains(&c) {
                return vec![c & 0x1f];
            }
        }
        if key == Key::Space {
            return vec![0];
        }
    }
    let base = match key {
        Key::Enter => "\r",
        Key::Backspace => "\x7f",
        Key::Escape => "\x1b",
        Key::Tab => {
            if modifiers.shift {
                "\x1b[Z"
            } else {
                "\t"
            }
        }
        Key::ArrowUp => {
            if application {
                "\x1bOA"
            } else {
                "\x1b[A"
            }
        }
        Key::ArrowDown => {
            if application {
                "\x1bOB"
            } else {
                "\x1b[B"
            }
        }
        Key::ArrowRight => {
            if application {
                "\x1bOC"
            } else {
                "\x1b[C"
            }
        }
        Key::ArrowLeft => {
            if application {
                "\x1bOD"
            } else {
                "\x1b[D"
            }
        }
        Key::Home => "\x1b[H",
        Key::End => "\x1b[F",
        Key::Delete => "\x1b[3~",
        Key::Insert => "\x1b[2~",
        Key::PageUp => "\x1b[5~",
        Key::PageDown => "\x1b[6~",
        Key::F1 => "\x1bOP",
        Key::F2 => "\x1bOQ",
        Key::F3 => "\x1bOR",
        Key::F4 => "\x1bOS",
        Key::F5 => "\x1b[15~",
        Key::F6 => "\x1b[17~",
        Key::F7 => "\x1b[18~",
        Key::F8 => "\x1b[19~",
        Key::F9 => "\x1b[20~",
        Key::F10 => "\x1b[21~",
        Key::F11 => "\x1b[23~",
        Key::F12 => "\x1b[24~",
        _ => "",
    };
    if matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::ArrowRight | Key::ArrowLeft | Key::Home | Key::End
    ) && (modifiers.ctrl || modifiers.alt || modifiers.shift)
    {
        let modifier = 1
            + u8::from(modifiers.shift)
            + 2 * u8::from(modifiers.alt)
            + 4 * u8::from(modifiers.ctrl);
        return format!("\x1b[1;{modifier}{}", base.chars().last().unwrap()).into_bytes();
    }
    base.as_bytes().to_vec()
}

pub fn color(c: vt100::Color, default: Color32) -> Color32 {
    match c {
        vt100::Color::Default => default,
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        vt100::Color::Idx(i) => {
            let colors = [
                [39, 39, 42],
                [239, 68, 68],
                [52, 211, 153],
                [251, 191, 36],
                [96, 165, 250],
                [192, 132, 252],
                [34, 211, 238],
                [212, 212, 216],
                [113, 113, 122],
                [248, 113, 113],
                [110, 231, 183],
                [253, 230, 138],
                [147, 197, 253],
                [216, 180, 254],
                [103, 232, 249],
                [250, 250, 250],
            ];
            let [r, g, b] = if i < 16 {
                colors[i as usize]
            } else if i >= 232 {
                [8 + (i - 232) * 10; 3]
            } else {
                let i = i - 16;
                let v = |x: u8| if x == 0 { 0 } else { 55 + x * 40 };
                [v(i / 36), v(i / 6 % 6), v(i % 6)]
            };
            Color32::from_rgb(r, g, b)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_loader_stops_after_first_output_or_close() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let mut terminal = Terminal::new(7, "fixture".into(), None);
        terminal.qa_opening();
        let frame = |terminal: &mut Terminal| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| terminal.ui(ui, None));
                },
            )
        };
        let loading = |output: egui::FullOutput| {
            output.shapes.iter().any(
                |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Opening shell"),
            )
        };
        let _ = frame(&mut terminal);
        assert!(loading(frame(&mut terminal)));
        terminal.feed(b"", None);
        assert!(loading(frame(&mut terminal)));
        terminal.feed(b"ready", None);
        assert!(!loading(frame(&mut terminal)));
        let mut closed = Terminal::new(8, "closed".into(), None);
        closed.qa_opening();
        closed.close("fixture");
        assert!(!loading(frame(&mut closed)));
    }
    #[test]
    fn text_paints_as_style_runs_on_the_cell_grid() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let mut terminal = Terminal::new(9, "runs".into(), None);
        terminal.feed(
            b"hello world\r\n\x1b[31mred\x1b[0m plain \xe7\x95\x8c!",
            None,
        );
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| terminal.ui(ui, None));
            },
        );
        let texts: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((t.pos.x, t.galley.text().to_owned())),
                _ => None,
            })
            .collect();
        let labels: Vec<_> = texts.iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(labels, ["hello world", "red", "plain", "界", "!"]);
        // "plain" starts four cells after "red"; "!" follows the two-cell "界".
        let cell = (texts[2].0 - texts[1].0) / 4.0;
        assert!(cell > 0.0);
        assert!((texts[4].0 - texts[3].0 - 2.0 * cell).abs() < 0.01);
    }
    #[test]
    fn caret_matches_text_band_and_meets_previous_glyph() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let mut terminal = Terminal::new(10, "caret".into(), None);
        terminal.feed(b"~$ ls", None);
        let pos = Pos2::new(300.0, 200.0);
        let mut output = None;
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![],
        ] {
            output = Some(ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
                    time: Some(0.0),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| terminal.ui(ui, None));
                },
            ));
        }
        let shapes = output.unwrap().shapes;
        let text = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "~$ ls" => Some(t),
                _ => None,
            })
            .expect("prompt text");
        let caret = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == Color32::from_rgb(76, 115, 236) => Some(r.rect),
                _ => None,
            })
            .expect("caret");
        let band = text.galley.rect.translate(text.pos.to_vec2());
        // Same height as the glyph row and vertically aligned with it.
        assert!(
            (caret.top() - band.top()).abs() <= 0.5,
            "{caret:?} {band:?}"
        );
        assert!(
            (caret.height() - band.height()).abs() <= 0.5,
            "{caret:?} {band:?}"
        );
        // Starts at (or just over) the end of the last glyph, not a cell beyond it.
        assert!(
            (caret.left() - band.right()).abs() <= 1.0,
            "{caret:?} {band:?}"
        );
    }
    #[test]
    fn mouse_reporting_encodes_clicks_from_borrowed_events() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut terminal = Terminal::new(4, "mouse".into(), None);
        terminal.feed(b"\x1b[?1000h\x1b[?1006h", None);
        let pos = Pos2::new(100.0, 100.0);
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| terminal.ui(ui, Some(&tx)));
                },
            );
        }
        let mut sent = vec![];
        while let Ok(command) = rx.try_recv() {
            if let Command::Input(4, bytes) = command {
                sent.extend(bytes);
            }
        }
        let sent = String::from_utf8(sent).unwrap();
        assert!(
            sent.starts_with("\x1b[<0;") && sent.ends_with('M'),
            "{sent:?}"
        );
    }
    #[test]
    fn input_controls_and_application_cursors() {
        assert_eq!(key_bytes(Key::C, egui::Modifiers::CTRL, false), b"\x03");
        assert_eq!(
            key_bytes(Key::ArrowUp, egui::Modifiers::NONE, true),
            b"\x1bOA"
        );
        assert_eq!(
            key_bytes(Key::ArrowLeft, egui::Modifiers::CTRL, false),
            b"\x1b[1;5D"
        );
    }
    #[test]
    fn ansi_split_utf8_and_alternate_screen() {
        let mut t = Terminal::new(1, "test".into(), None);
        t.feed(b"\x1b[31mred\x1b[0m ", None);
        let utf8 = "界".as_bytes();
        t.feed(&utf8[..1], None);
        t.feed(&utf8[1..], None);
        assert!(t.parser.screen().contents().contains("red 界"));
        assert_eq!(
            t.parser.screen().cell(0, 0).unwrap().fgcolor(),
            vt100::Color::Idx(1)
        );
        t.feed(b"\x1b[?1049h\x1b[2Jalternate", None);
        assert!(t.parser.screen().alternate_screen());
        t.feed(b"\x1b[?1049l", None);
        assert!(t.parser.screen().contents().contains("red"));
    }
}
