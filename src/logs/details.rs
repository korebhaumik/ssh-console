//! Bounded structured-event details, aligned with the message column.
use super::*;

pub(super) fn show(ui: &mut egui::Ui, value: &Value) {
    use crate::ui::{console as c, docker::at};
    let colors = c::colors(ui);
    let json = serde_json::to_string_pretty(value).unwrap_or_default();
    let response = egui::Frame::new()
        .fill(colors.details)
        .stroke(egui::Stroke::new(1.0_f32, colors.border))
        .corner_radius(3.0)
        .inner_margin(0.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (header, _) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 34.0), egui::Sense::hover());
            c::surface(ui, header, colors.details_header);
            c::label(
                ui,
                at(header.min, 14.0, 0.0, header.width() - 130.0, 34.0),
                format!(
                    "JSON • {} fields",
                    value.as_object().map_or(0, serde_json::Map::len)
                ),
                11.0,
                colors.muted,
            );
            c::copy(
                ui,
                at(header.min, header.width() - 108.0, 6.0, 94.0, 22.0),
                "Copy JSON",
                &json,
                Kind::Ghost,
            );
            egui::Frame::new().inner_margin(14.0).show(ui, |ui| {
                egui::ScrollArea::both()
                    .id_salt("json-detail-code")
                    .max_height(360.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(highlight(ui, &json))
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .selectable(true),
                        );
                    });
            });
        });
    #[cfg(test)]
    ui.data_mut(|data| data.insert_temp(egui::Id::new("json-detail-rect"), response.response.rect));
    #[cfg(not(test))]
    let _ = response;
}

pub(super) fn highlight(ui: &egui::Ui, json: &str) -> egui::text::LayoutJob {
    let p = design::console::colors(ui);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    let bytes = json.as_bytes();
    let mut start = 0;
    while start < bytes.len() {
        let mut end = start + 1;
        let color = match bytes[start] {
            b'"' => {
                while end < bytes.len() {
                    match bytes[end] {
                        b'\\' => end += 2,
                        b'"' => {
                            end += 1;
                            break;
                        }
                        _ => end += 1,
                    }
                }
                if json[end..].trim_start().starts_with(':') {
                    p.blue
                } else {
                    design::tone(ui, crate::ui::GREEN)
                }
            }
            b'-' | b'0'..=b'9' => {
                while end < bytes.len()
                    && (bytes[end].is_ascii_digit() || b".eE+-".contains(&bytes[end]))
                {
                    end += 1;
                }
                design::tone(ui, Color32::from_rgb(251, 191, 36))
            }
            b't' | b'f' | b'n' => {
                while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                    end += 1;
                }
                design::tone(ui, Color32::from_rgb(192, 132, 252))
            }
            _ => {
                end = start + json[start..].chars().next().map_or(1, char::len_utf8);
                p.text
            }
        };
        job.append(
            &json[start..end],
            0.0,
            egui::TextFormat {
                font_id: design::console::font(12.0),
                line_height: Some(18.0),
                color,
                ..Default::default()
            },
        );
        start = end;
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn highlighting_preserves_nested_unicode_escaped_and_numeric_json() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let value = serde_json::json!({"event":"resources", "msg":"quote: \"界\"\nnewline", "nested":{"ok":true,"missing":null,"load":-12.5e4}, "items":[1,2,3]});
        let text = serde_json::to_string_pretty(&value).unwrap();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let job = highlight(ui, &text);
                assert_eq!(job.text, text);
                let colors: HashSet<_> = job.sections.iter().map(|s| s.format.color).collect();
                assert!(colors.len() >= 4);
            });
        });
    }
}
