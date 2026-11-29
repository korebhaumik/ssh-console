//! Readable container configuration with bounded, selectable values.
use crate::ui::{self as design, Icon};
use eframe::egui::{self, RichText};
use serde_json::Value;

pub(super) fn show(ui: &mut egui::Ui, value: &Value, filter: &mut String) {
    section(ui, Icon::Inspect, "Identity", |ui| {
        for (label, field) in [
            ("Container ID", "Id"),
            ("Created", "Created"),
            ("Image ID", "Image"),
        ] {
            property(ui, label, value[field].as_str().unwrap_or("Not reported"));
        }
        property(
            ui,
            "Image",
            value
                .pointer("/Config/Image")
                .and_then(Value::as_str)
                .unwrap_or("Not reported"),
        );
    });
    section(ui, Icon::Terminal, "Startup command", |ui| {
        for (label, field) in [("Entrypoint", "Entrypoint"), ("Command", "Cmd")] {
            property(ui, label, &command_label(&value["Config"][field]));
        }
    });
    section(ui, Icon::Key, "Environment", |ui| {
        ui.add(
            design::field(ui, filter, "Filter keys or values…").desired_width(ui.available_width()),
        );
        let query = filter.to_lowercase();
        let env: Vec<_> = value
            .pointer("/Config/Env")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|s| query.is_empty() || s.to_lowercase().contains(&query))
            .collect();
        design::hint(ui, &format!("{} variables", env.len()));
        if env.is_empty() {
            design::hint(
                ui,
                if query.is_empty() {
                    "No environment variables configured."
                } else {
                    "No variables match this filter."
                },
            );
        }
        for entry in env {
            let (key, val) = entry.split_once('=').unwrap_or((entry, ""));
            property(ui, key, val);
        }
    });
    section(ui, Icon::Folder, "Mounts & volumes", |ui| {
        let mounts = value["Mounts"].as_array();
        if mounts.is_none_or(Vec::is_empty) {
            design::hint(ui, "No mounts or volumes attached.");
        }
        for mount in mounts.into_iter().flatten() {
            ui.horizontal(|ui| {
                design::badge(
                    ui,
                    mount["Type"].as_str().unwrap_or("volume"),
                    design::palette(ui).blue,
                );
                design::badge(
                    ui,
                    if mount["RW"].as_bool().unwrap_or(false) {
                        "Read / write"
                    } else {
                        "Read only"
                    },
                    design::palette(ui).muted,
                );
            });
            property(ui, "Source", mount["Source"].as_str().unwrap_or("—"));
            property(
                ui,
                "Destination",
                mount["Destination"].as_str().unwrap_or("—"),
            );
        }
    });
    section(ui, Icon::Network, "Networks", |ui| {
        let networks = value
            .pointer("/NetworkSettings/Networks")
            .and_then(Value::as_object);
        if networks.is_none_or(serde_json::Map::is_empty) {
            design::hint(ui, "No networks attached.");
        }
        for (name, network) in networks.into_iter().flatten() {
            ui.label(RichText::new(name).strong().color(design::palette(ui).blue));
            for (label, field) in [
                ("IP address", "IPAddress"),
                ("Gateway", "Gateway"),
                ("MAC address", "MacAddress"),
            ] {
                property(
                    ui,
                    label,
                    network[field]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .unwrap_or("Not assigned"),
                );
            }
        }
    });
    design::card(ui)
        .corner_radius(0.0)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.collapsing("Raw inspect JSON", |ui| {
                let json = serde_json::to_string_pretty(value).unwrap_or_default();
                design::copy_button(ui, "Copy JSON", &json);
                ui.add(
                    egui::Label::new(RichText::new(json).monospace().size(11.0))
                        .wrap()
                        .selectable(true),
                );
            });
        });
}

fn section(ui: &mut egui::Ui, icon: Icon, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    design::card(ui).inner_margin(14.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Console modals zero the item spacing; sections restore a readable rhythm so
        // icons, titles and mount chips do not touch.
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
        ui.horizontal(|ui| {
            design::icon(ui, icon, design::palette(ui).blue, 16.0);
            ui.label(RichText::new(title).strong().size(13.0));
        });
        ui.add_space(4.0);
        body(ui);
    });
    ui.add_space(4.0);
}

fn property(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal_top(|ui| {
        let key_width = (ui.available_width() * 0.25).clamp(100.0, 190.0);
        // Match the value's first monospace row so key and value share a baseline.
        let row = ui.fonts_mut(|fonts| fonts.row_height(&egui::FontId::monospace(11.0)));
        design::truncated_label(
            ui,
            egui::vec2(key_width, row),
            RichText::new(label).size(11.0).weak(),
        )
        .on_hover_text(label);
        ui.add(
            egui::Label::new(RichText::new(value).monospace().size(11.0))
                .wrap()
                .selectable(true),
        );
    });
}

fn command_label(value: &Value) -> String {
    match value {
        Value::Array(args) if !args.is_empty() => args
            .iter()
            .map(|arg| match arg.as_str() {
                Some(s) if !s.is_empty() && !s.chars().any(char::is_whitespace) => s.to_owned(),
                _ => arg.to_string(),
            })
            .collect::<Vec<_>>()
            .join(" "),
        Value::String(s) if !s.is_empty() => s.clone(),
        _ => "Not configured".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_arguments_remain_readable_without_losing_boundaries() {
        assert_eq!(
            command_label(&serde_json::json!(["sh", "-c", "echo hello"])),
            "sh -c \"echo hello\""
        );
        assert_eq!(command_label(&Value::Null), "Not configured");
        assert_eq!(command_label(&serde_json::json!([])), "Not configured");
        assert_eq!(command_label(&serde_json::json!(["", "x"])), "\"\" x");
    }
}
