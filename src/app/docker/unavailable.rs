//! Explains why containers could not be listed and offers the next step.
//! The cause comes from `DockerIssue::classify`; raw remote output is already
//! bounded by the SSH layer and is shown only when it adds information.
use super::*;
use crate::model::DockerIssue;
use design::docker::{self as d, at};
use design::tui;

/// Output lines kept in the card; the full text remains available on hover.
const OUTPUT_LINES: usize = 6;

impl Console {
    pub(super) fn docker_unavailable(
        &mut self,
        ui: &mut egui::Ui,
        left: f32,
        width: f32,
        error: &str,
    ) {
        let c = d::colors(ui);
        let issue = DockerIssue::classify(error);
        let tint = design::tone(
            ui,
            if issue == DockerIssue::Other {
                design::RED
            } else {
                Color32::from_rgb(251, 191, 36)
            },
        );
        let origin = egui::pos2(left, ui.cursor().top());
        let background = ui.painter().add(egui::Shape::Noop);
        let text_x = 80.0;
        let text_width = (width - text_x - 24.0).max(120.0);

        let icon = at(origin, 24.0, 24.0, 40.0, 40.0);
        d::panel(
            ui,
            icon,
            tint.gamma_multiply(0.1),
            tint.gamma_multiply(0.3),
            0.0,
        );
        d::glyph(ui, icon, Icon::Alert, 18.0, tint);
        d::label(
            ui,
            at(origin, text_x, 22.0, text_width, 24.0),
            issue.title(),
            16.0,
            d::SEMIBOLD,
            c.white,
        );
        let mut y = 50.0;
        y += wrapped(
            ui,
            at(origin, text_x, y, text_width, 0.0),
            issue.summary(),
            d::font(12.0, d::SANS),
            c.muted,
        ) + 18.0;

        if let Some(command) = issue.fix() {
            caption(ui, at(origin, text_x, y, text_width, 14.0), "SUGGESTED FIX");
            y += 20.0;
            let strip = at(origin, text_x, y, text_width, 36.0);
            d::panel(ui, strip, c.recessed, c.card_border, 0.0);
            d::label(
                ui,
                at(strip.min, 12.0, 0.0, strip.width() - 52.0, 36.0),
                format!("$ {command}"),
                12.0,
                d::MONO,
                c.text,
            )
            .on_hover_text(command);
            if d::button(
                ui,
                at(strip.min, strip.width() - 34.0, 4.0, 28.0, 28.0),
                "docker-fix-copy",
                Some(Icon::Copy),
                "",
                d::Button::Ghost,
            )
            .on_hover_text("Copy command")
            .clicked()
            {
                ui.ctx().copy_text(command.into());
            }
            y += 36.0 + 18.0;
        }

        let output = error.trim();
        if issue.shows_output() && !output.is_empty() {
            caption(ui, at(origin, text_x, y, text_width, 14.0), "DOCKER OUTPUT");
            y += 20.0;
            let mut excerpt = output
                .lines()
                .take(OUTPUT_LINES)
                .collect::<Vec<_>>()
                .join("\n");
            if output.lines().count() > OUTPUT_LINES {
                excerpt.push_str("\n…");
            }
            let block = at(origin, text_x, y, text_width, 0.0);
            let galley = ui.painter().layout(
                excerpt,
                d::font(11.0, d::MONO),
                c.faint,
                (block.width() - 24.0).max(1.0),
            );
            let block = at(origin, text_x, y, text_width, galley.size().y + 20.0);
            d::panel(ui, block, c.recessed, c.card_border, 0.0);
            ui.painter()
                .with_clip_rect(block.shrink(1.0).intersect(ui.clip_rect()))
                .galley(block.min + egui::vec2(12.0, 10.0), galley, c.faint);
            ui.interact(block, ui.id().with("docker-output"), egui::Sense::hover())
                .on_hover_text(output);
            y += block.height() + 18.0;
        }

        let retry_width = tui::button_width(ui, Some("⌘R"), "retry", 12.0);
        let retry = ui
            .add_enabled_ui(!self.docker_refreshing, |ui| {
                tui::button(
                    ui,
                    at(origin, text_x, y, retry_width, 32.0),
                    "docker-retry",
                    Some("⌘R"),
                    "retry",
                    tui::Tone::Accent,
                    12.0,
                )
            })
            .inner;
        if retry.clicked() {
            self.refresh_docker();
        }
        let shell_width = tui::button_width(ui, Some("⌘T"), "open host shell", 12.0);
        if tui::button(
            ui,
            at(origin, text_x + retry_width + 8.0, y, shell_width, 32.0),
            "docker-open-shell",
            Some("⌘T"),
            "open host shell",
            tui::Tone::Plain,
            12.0,
        )
        .on_hover_text("Open a terminal on this host to investigate")
        .clicked()
        {
            self.new_terminal(None);
        }
        y += 32.0 + 24.0;

        let card = at(origin, 0.0, 0.0, width, y);
        ui.painter().set(
            background,
            egui::epaint::RectShape::new(
                card,
                0.0,
                c.surface,
                Stroke::new(1.0_f32, c.card_border),
                egui::StrokeKind::Inside,
            ),
        );
        ui.allocate_rect(card, egui::Sense::hover());
    }
}

fn caption(ui: &mut egui::Ui, rect: egui::Rect, text: &str) {
    let c = d::colors(ui);
    d::label(ui, rect, text, 10.0, d::MEDIUM, c.faint);
}

/// Paints wrapped text from `rect.min` within `rect.width()` and returns its height.
fn wrapped(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    text: &str,
    font: egui::FontId,
    color: Color32,
) -> f32 {
    let galley = ui
        .painter()
        .layout(text.to_owned(), font, color, rect.width().max(1.0));
    let height = galley.size().y;
    ui.painter().galley(rect.min, galley, color);
    let response = ui.interact(
        egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), height)),
        ui.id()
            .with(("wrapped", rect.min.x.to_bits(), rect.min.y.to_bits())),
        egui::Sense::hover(),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), text));
    height
}
