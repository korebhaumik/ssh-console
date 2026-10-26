use crate::ui::{self as design, Icon, Kind};
use crate::{
    model::LogsOptions,
    ssh::{Backend, Command},
    terminal,
};
use eframe::egui::{self, Color32, FontId, RichText};
use regex::Regex;
use serde_json::Value;
use std::{
    collections::HashSet,
    sync::LazyLock,
    time::{Duration, Instant},
};

static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]").unwrap());
static TIMESTAMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2}))\s+(.*)$")
        .unwrap()
});
static LEVEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|\s|\[|\()(error|err|fatal|panic|crit|critical|exception|failed|failure|warn|warning|info|notice|debug|trace|verbose|ready|success|listening|ok)(?:\]|\)|:|\s|$)").unwrap()
});

#[derive(Clone, Debug)]
struct Line {
    raw: String,
    timestamp: String,
    message: String,
    level: &'static str,
    json: Option<Value>,
}
fn parse_line(raw: &str) -> Line {
    let (timestamp, message) = if let Some(c) = TIMESTAMP.captures(raw) {
        (c[1].to_string(), c[2].to_string())
    } else {
        (String::new(), raw.into())
    };
    let clean = ANSI.replace_all(&message, "");
    let json = serde_json::from_str::<Value>(&clean)
        .ok()
        .filter(Value::is_object);
    let from_json = json
        .as_ref()
        .and_then(|v| v.get("level").or(v.get("severity")).or(v.get("log_level")))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_lowercase();
    let detected = LEVEL
        .captures(&clean)
        .map(|c| c[1].to_lowercase())
        .unwrap_or_default();
    let l = if from_json.is_empty() {
        &detected
    } else {
        &from_json
    };
    let level = if ["err", "fatal", "panic", "crit", "fail", "exception"]
        .iter()
        .any(|s| l.contains(s))
    {
        "error"
    } else if l.contains("warn") {
        "warn"
    } else if l.contains("info") || l.contains("notice") {
        "info"
    } else if ["debug", "trace", "verb"].iter().any(|s| l.contains(s)) {
        "debug"
    } else if ["ready", "success", "listening", "ok"].contains(&l.as_str()) {
        "success"
    } else {
        "unknown"
    };
    Line {
        raw: raw.into(),
        timestamp,
        message,
        level,
        json,
    }
}
fn level_color(level: &str) -> Color32 {
    match level {
        "error" => Color32::from_rgb(248, 113, 113),
        "warn" => Color32::from_rgb(251, 191, 36),
        "info" => Color32::from_rgb(96, 165, 250),
        "debug" => Color32::from_rgb(192, 132, 252),
        "success" => Color32::from_rgb(52, 211, 153),
        _ => Color32::from_gray(150),
    }
}

pub struct Logs {
    container: String,
    text: String,
    lines: Vec<Line>,
    error: Option<String>,
    options: LogsOptions,
    query: String,
    level: String,
    live: bool,
    autoscroll: bool,
    wrap: bool,
    numbers: bool,
    time_preset: String,
    draft_since: String,
    draft_until: String,
    expanded: HashSet<usize>,
    pub request: u64,
    loading: bool,
    dirty: bool,
    last_poll: Instant,
    visible: Vec<usize>,
    filter_key: Option<(String, String)>,
    level_counts: [usize; 4],
}
impl Logs {
    pub fn container(&self) -> &str {
        &self.container
    }

    pub fn new(container: String) -> Self {
        Self {
            container,
            text: String::new(),
            lines: vec![],
            error: None,
            options: LogsOptions {
                tail: 500,
                timestamps: true,
                ..Default::default()
            },
            query: String::new(),
            level: "all".into(),
            live: true,
            autoscroll: true,
            wrap: false,
            numbers: true,
            time_preset: "all".into(),
            draft_since: String::new(),
            draft_until: String::new(),
            expanded: HashSet::new(),
            request: 0,
            loading: false,
            dirty: true,
            last_poll: Instant::now(),
            visible: vec![],
            filter_key: None,
            level_counts: [0; 4],
        }
    }
    pub fn receive(&mut self, result: Result<String, String>) {
        self.loading = false;
        match result {
            Ok(text) => {
                // Docker returns a complete tail on each refresh, often unchanged.
                if self.text != text {
                    self.lines = text.lines().map(parse_line).collect();
                    self.level_counts = ["error", "warn", "info", "debug"]
                        .map(|level| self.lines.iter().filter(|l| l.level == level).count());
                    self.text = text;
                    self.filter_key = None;
                }
                self.error = None;
            }
            Err(err) => self.error = Some(err),
        }
    }
    fn filter_lines(&mut self) {
        let query = self.query.to_lowercase();
        if self
            .filter_key
            .as_ref()
            .is_some_and(|(q, level)| q == &query && level == &self.level)
        {
            return;
        }
        self.visible.clear();
        self.visible
            .extend(self.lines.iter().enumerate().filter_map(|(i, line)| {
                ((self.level == "all" || self.level == line.level)
                    && (query.is_empty() || line.raw.to_lowercase().contains(&query)))
                .then_some(i)
            }));
        self.filter_key = Some((query, self.level.clone()));
    }
    pub fn poll(&mut self, backend: Option<&Backend>, sequence: &mut u64) {
        if let Some(backend) = backend
            && !self.loading
            && (self.dirty || (self.live && self.last_poll.elapsed() >= Duration::from_secs(3)))
        {
            *sequence += 1;
            self.request = *sequence;
            self.loading = true;
            self.dirty = false;
            self.last_poll = Instant::now();
            backend.send(Command::Logs {
                request: self.request,
                container: self.container.clone(),
                options: self.options.clone(),
            });
        }
    }
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Log stream").strong().size(14.0));
            for (index, (level, label)) in [
                ("all", "All"),
                ("error", "Errors"),
                ("warn", "Warnings"),
                ("info", "Info"),
                ("debug", "Debug"),
            ]
            .into_iter()
            .enumerate()
            {
                let count = if level == "all" {
                    self.lines.len()
                } else {
                    self.level_counts[index - 1]
                };
                let color = if level == "all" {
                    design::palette(ui).muted
                } else {
                    design::tone(ui, level_color(level))
                };
                if ui
                    .selectable_label(
                        self.level == level,
                        RichText::new(format!("{label}  {count}"))
                            .size(11.0)
                            .color(color),
                    )
                    .clicked()
                {
                    self.level = level.into();
                }
            }
        });
        design::inset(ui).inner_margin(10.0).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let search_width = if ui.available_width() < 800.0 {
                    195.0
                } else {
                    260.0
                };
                ui.add(
                    design::field(&mut self.query, "Search logs…")
                        .id_salt("log_search")
                        .desired_width(search_width),
                );
                if !self.query.is_empty()
                    && design::icon_button(ui, Icon::Close, "Clear log search", false).clicked()
                {
                    self.query.clear();
                }
                if design::button(
                    ui,
                    Icon::Refresh,
                    if self.live { "Live" } else { "Paused" },
                    if self.live {
                        Kind::Selected
                    } else {
                        Kind::Default
                    },
                )
                .on_hover_text("Toggle automatic refresh every 3 seconds")
                .clicked()
                {
                    self.live = !self.live;
                }
                ui.add_enabled_ui(!self.loading, |ui| {
                    if design::icon_button(ui, Icon::Refresh, "Refresh logs now", false).clicked() {
                        self.dirty = true;
                    }
                });
                design::copy_button(ui, "Copy", &self.text);
                if design::button(ui, Icon::Download, "Save log", Kind::Ghost).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("{}-logs.log", self.container))
                        .save_file()
                    && let Err(e) = std::fs::write(path, &self.text)
                {
                    self.error = Some(e.to_string());
                }
            });
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("log_tail")
                    .width(115.0)
                    .selected_text(format!("{} lines", self.options.tail))
                    .show_ui(ui, |ui| {
                        for n in [100, 200, 500, 1000, 2000, 5000] {
                            if ui
                                .selectable_value(&mut self.options.tail, n, format!("{n} lines"))
                                .changed()
                            {
                                self.dirty = true;
                            }
                        }
                    });
                egui::ComboBox::from_id_salt("log_time")
                    .width(135.0)
                    .selected_text(match self.time_preset.as_str() {
                        "all" => "All time".into(),
                        "custom" => "Custom range".into(),
                        _ => format!("Last {}", self.time_preset),
                    })
                    .show_ui(ui, |ui| {
                        for s in [
                            "all", "5m", "15m", "30m", "1h", "6h", "12h", "24h", "7d", "custom",
                        ] {
                            let label = match s {
                                "all" => "All time".into(),
                                "custom" => "Custom range…".into(),
                                _ => format!("Last {s}"),
                            };
                            if ui
                                .selectable_value(&mut self.time_preset, s.into(), label)
                                .changed()
                            {
                                if s == "custom" {
                                    self.draft_since = self.options.since.clone();
                                    self.draft_until = self.options.until.clone();
                                } else {
                                    self.options.since = if s == "all" {
                                        String::new()
                                    } else if s == "7d" {
                                        "168h".into()
                                    } else {
                                        s.into()
                                    };
                                    self.options.until.clear();
                                    self.dirty = true;
                                }
                            }
                        }
                    });
                let options_menu = ui.menu_button("View options", |ui| {
                    design::caption(ui, "DISPLAY");
                    if ui
                        .checkbox(&mut self.options.timestamps, "Timestamps")
                        .changed()
                    {
                        self.dirty = true;
                    }
                    ui.checkbox(&mut self.numbers, "Line numbers");
                    ui.checkbox(&mut self.wrap, "Wrap long lines");
                    ui.checkbox(&mut self.autoscroll, "Follow latest output");
                });
                #[cfg(feature = "qa")]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("qa-log-options"), options_menu.response.rect)
                });
                #[cfg(not(feature = "qa"))]
                let _ = options_menu;
                let count = if self.loading {
                    "Fetching logs…"
                } else if self.live {
                    "Refreshes every 3 seconds"
                } else {
                    "Automatic refresh paused"
                };
                design::hint(ui, count);
            });
            if self.time_preset == "custom" {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        design::caption(ui, "SINCE");
                        ui.add(
                            design::field(&mut self.draft_since, "RFC3339 or duration, e.g. 1h")
                                .desired_width(230.0),
                        );
                    });
                    ui.vertical(|ui| {
                        design::caption(ui, "UNTIL · OPTIONAL");
                        ui.add(
                            design::field(&mut self.draft_until, "RFC3339 or duration")
                                .desired_width(230.0),
                        );
                    });
                    if design::button(ui, Icon::Check, "Apply range", Kind::Selected).clicked() {
                        let options = LogsOptions {
                            since: self.draft_since.clone(),
                            until: self.draft_until.clone(),
                            ..self.options.clone()
                        };
                        match crate::model::logs_command(&self.container, &options) {
                            Ok(_) => {
                                self.options = options;
                                self.error = None;
                                self.dirty = true;
                            }
                            Err(e) => self.error = Some(e.to_string()),
                        }
                    }
                });
            }
        });
        if let Some(err) = &self.error {
            design::message(ui, err, true);
        }
        self.filter_lines();
        ui.horizontal(|ui| {
            design::hint(
                ui,
                &format!("{} of {} lines", self.visible.len(), self.lines.len()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.autoscroll {
                    design::hint(ui, "Following latest output ↓");
                }
            });
        });
        if self.visible.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                design::icon(ui, Icon::Search, design::palette(ui).muted, 24.0);
                ui.label(
                    RichText::new(if self.lines.is_empty() {
                        "No log output yet"
                    } else {
                        "No matching log lines"
                    })
                    .strong(),
                );
                design::hint(
                    ui,
                    if self.lines.is_empty() {
                        "Output will appear here as the container writes logs."
                    } else {
                        "Try a different search or severity filter."
                    },
                );
                if !self.lines.is_empty()
                    && design::button(ui, Icon::Refresh, "Reset filters", Kind::Default).clicked()
                {
                    self.level = "all".into();
                    self.query.clear();
                }
            });
            return;
        }
        design::inset(ui).inner_margin(8.0).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.spacing_mut().item_spacing.y = 3.0;
            let scroll = egui::ScrollArea::both()
                .id_salt(("logs", &self.container))
                .auto_shrink([false, false])
                .stick_to_bottom(self.autoscroll);
            if !self.wrap && self.expanded.is_empty() {
                scroll.show_rows(ui, 20.0, self.visible.len(), |ui, range| {
                    for i in range {
                        self.line_ui(ui, self.visible[i]);
                    }
                });
            } else {
                scroll.show(ui, |ui| {
                    for i in 0..self.visible.len() {
                        self.line_ui(ui, self.visible[i]);
                    }
                });
            }
        });
    }
    fn line_ui(&mut self, ui: &mut egui::Ui, index: usize) {
        let line = &self.lines[index];
        ui.spacing_mut().interact_size.y = 18.0;
        ui.horizontal_top(|ui| {
            if self.numbers {
                ui.add_sized(
                    [35.0, 16.0],
                    egui::Label::new(
                        RichText::new((index + 1).to_string())
                            .small()
                            .monospace()
                            .weak(),
                    ),
                );
            }
            if !line.timestamp.is_empty() {
                let short = chrono::DateTime::parse_from_rfc3339(&line.timestamp)
                    .map(|t| {
                        t.with_timezone(&chrono::Local)
                            .format("%H:%M:%S%.3f")
                            .to_string()
                    })
                    .unwrap_or_else(|_| line.timestamp.clone());
                ui.label(RichText::new(short).small().monospace().weak())
                    .on_hover_text(&line.timestamp);
            }
            ui.add_sized(
                [44.0, 16.0],
                egui::Label::new(
                    RichText::new(if line.level == "unknown" {
                        ""
                    } else {
                        line.level
                    })
                    .small()
                    .color(design::tone(ui, level_color(line.level))),
                ),
            );
            if line.json.is_some()
                && ui
                    .small_button(if self.expanded.contains(&index) {
                        "▾"
                    } else {
                        "▸"
                    })
                    .clicked()
                && !self.expanded.remove(&index)
            {
                self.expanded.insert(index);
            }
            let job = ansi_job(
                &line.message,
                ui.visuals().text_color(),
                if self.wrap {
                    ui.available_width()
                } else {
                    f32::INFINITY
                },
            );
            let response = ui.add(egui::Label::new(job).selectable(true));
            response.context_menu(|ui| {
                if ui.button("Copy log line").clicked() {
                    ui.ctx().copy_text(line.raw.clone());
                    ui.close();
                }
            });
        });
        if self.expanded.contains(&index)
            && let Some(json) = &line.json
        {
            ui.indent(index, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(serde_json::to_string_pretty(json).unwrap_or_default())
                            .monospace()
                            .color(design::palette(ui).blue),
                    )
                    .selectable(true),
                );
            });
        }
    }
}

fn ansi_job(s: &str, default: Color32, width: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    let mut color = default;
    let mut last = 0;
    for m in ANSI.find_iter(s) {
        job.append(
            &s[last..m.start()],
            0.0,
            egui::TextFormat {
                font_id: FontId::monospace(12.0),
                color,
                ..Default::default()
            },
        );
        if let Some(codes) = m
            .as_str()
            .strip_prefix("\x1b[")
            .and_then(|s| s.strip_suffix('m'))
        {
            for code in codes.split(';').filter_map(|s| s.parse::<u8>().ok()) {
                color = match code {
                    0 | 39 => default,
                    30..=37 => terminal::color(vt100::Color::Idx(code - 30), default),
                    90..=97 => terminal::color(vt100::Color::Idx(code - 90 + 8), default),
                    _ => color,
                };
            }
            if codes.is_empty() {
                color = default;
            }
        }
        last = m.end();
    }
    job.append(
        &s[last..],
        0.0,
        egui::TextFormat {
            font_id: FontId::monospace(12.0),
            color,
            ..Default::default()
        },
    );
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_track_search_severity_refresh_and_empty_results() {
        let mut logs = Logs::new("container".into());
        logs.receive(Ok(
            "INFO Café ready\nWARN CAFÉ retry\nDEBUG unrelated".into()
        ));
        logs.query = "cAfÉ".into();
        logs.filter_lines();
        assert_eq!(logs.visible, [0, 1]);
        logs.level = "warn".into();
        logs.filter_lines();
        assert_eq!(logs.visible, [1]);

        // A failed refresh preserves the last successful output and its filters.
        logs.receive(Err("temporarily unavailable".into()));
        logs.filter_lines();
        assert_eq!(logs.visible, [1]);
        logs.receive(Ok("WARN unrelated\nINFO CAFÉ changed".into()));
        logs.filter_lines();
        assert!(logs.visible.is_empty());
        assert!(logs.error.is_none());
        logs.level = "all".into();
        logs.filter_lines();
        assert_eq!(logs.visible, [1]);
        logs.query.clear();
        logs.filter_lines();
        assert_eq!(logs.visible, [0, 1]);
        logs.receive(Ok(String::new()));
        logs.filter_lines();
        assert!(logs.visible.is_empty());
        assert_eq!(logs.level_counts, [0; 4]);
    }

    #[test]
    fn unchanged_refresh_keeps_parsed_output_and_expansion() {
        let mut logs = Logs::new("container".into());
        let text = "{\"level\":\"warn\",\"msg\":\"retry\"}".to_owned();
        logs.receive(Ok(text.clone()));
        logs.expanded.insert(0);
        logs.filter_lines();
        let parsed = logs.lines.as_ptr();
        logs.receive(Ok(text));
        assert_eq!(logs.lines.as_ptr(), parsed);
        assert!(logs.expanded.contains(&0));
        assert_eq!(logs.level_counts, [0, 1, 0, 0]);
        assert_eq!(logs.visible, [0]);
    }

    #[test]
    fn log_patterns_preserve_unicode_whitespace_and_case_folding() {
        assert_eq!(parse_line("[WaRn]\u{2003}retry").level, "warn");
        assert_eq!(parse_line("\u{00a0}INFO\u{00a0}ready").level, "info");
        assert_eq!(parse_line("oK ready").level, "success");
        let line = parse_line("2026-10-26T12:02:03+05:30\u{2003}INFO café 界");
        assert_eq!(line.timestamp, "2026-10-26T12:02:03+05:30");
        assert_eq!(line.message, "INFO café 界");
        assert_eq!(line.level, "info");
    }

    #[test]
    fn parses_docker_timestamps_json_levels_and_ansi() {
        let line =
            parse_line("2026-10-26T12:02:03.123456789Z {\"severity\":\"fatal\",\"msg\":\"oops\"}");
        assert_eq!(line.level, "error");
        assert!(line.json.is_some());
        assert!(!line.timestamp.is_empty());
        assert_eq!(parse_line("\x1b[33m[WARN] low memory\x1b[0m").level, "warn");
        assert_eq!(parse_line("request ready").level, "success");
        assert_eq!(
            parse_line("normal word with errors inside").level,
            "unknown"
        );
    }
}
