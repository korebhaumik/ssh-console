use crate::ui::{self as design, Icon, Kind};
use crate::{
    model::LogsOptions,
    ssh::{Backend, Command},
    terminal,
};
use eframe::egui::{self, Color32, RichText};
use regex::Regex;
use serde_json::Value;
use std::{
    collections::HashSet,
    sync::LazyLock,
    time::{Duration, Instant},
};

/// Live log refresh interval.
const LIVE_POLL: Duration = Duration::from_secs(3);

mod details;
mod view;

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
/// Lines of a `--since` reply that are not already shown. Entries older than the
/// newest shown timestamp are repeats; entries at that exact time are repeats
/// only as many times as they are already shown.
fn new_entries<'a>(existing: &[Line], incoming: &'a str) -> Vec<&'a str> {
    let time = |s: &str| chrono::DateTime::parse_from_rfc3339(s).ok();
    let Some(newest) = existing.last().and_then(|l| time(&l.timestamp)) else {
        return incoming.lines().collect();
    };
    let mut boundary: Vec<&str> = existing
        .iter()
        .rev()
        .take_while(|l| time(&l.timestamp) == Some(newest))
        .map(|l| l.raw.as_str())
        .collect();
    incoming
        .lines()
        .filter(|raw| {
            let stamp = TIMESTAMP.captures(raw).and_then(|c| time(&c[1]));
            match stamp {
                Some(stamp) if stamp < newest => false,
                Some(stamp) if stamp == newest => {
                    match boundary.iter().position(|shown| shown == raw) {
                        Some(i) => {
                            boundary.swap_remove(i);
                            false
                        }
                        None => true,
                    }
                }
                _ => true,
            }
        })
        .collect()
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
    syntax_tint: bool,
    numbers: bool,
    time_preset: String,
    draft_since: String,
    draft_until: String,
    expanded: HashSet<usize>,
    pub request: u64,
    loading: bool,
    /// The in-flight request asked only for entries since the newest shown one.
    delta: bool,
    dirty: bool,
    last_poll: Instant,
    visible: Vec<usize>,
    filter_key: Option<(String, String)>,
    level_counts: [usize; 4],
    scroll_to_top: bool,
}
impl Logs {
    #[cfg(any(test, feature = "qa"))]
    pub fn qa_expanded(&mut self) {
        self.wrap = true;
        let resources = serde_json::json!({"event":"resources", "rssBytes":77090816,
            "extraction":{"active":0,"queued":0},
            "streams":{"active":0,"cachedBytes":31322603,"paused":0,"preparing":0}});
        self.receive(Ok(format!("2026-10-26T10:00:01.000Z INFO Worker started\n2026-10-26T10:00:02.000Z {}\n2026-10-26T10:00:03.000Z {resources}", "INFO Downloading container layers from the registry; this long message wraps inside the console while keeping timestamps and severity aligned. ".repeat(2))));
        self.expanded.insert(2);
    }

    #[cfg(any(test, feature = "qa"))]
    pub fn qa_reference(&mut self) {
        let newest = chrono::NaiveDate::from_ymd_opt(2026, 10, 26)
            .unwrap()
            .and_hms_milli_opt(14, 51, 21, 205)
            .unwrap()
            .and_local_timezone(chrono::Local)
            .earliest()
            .unwrap();
        let payload = r#"{"event":"resources","rssBytes":69910528,"extraction":{"active":0,"queued":0},"streams":{"active":0,"paused":0,"preparing":0,"cachedBytes":31322603}}"#;
        self.receive(Ok((0..500)
            .map(|i| {
                let age = 499 - i;
                let time = newest
                    - chrono::Duration::minutes(age)
                    - chrono::Duration::milliseconds(age * 2);
                format!(
                    "{} {payload}\n",
                    time.to_rfc3339_opts(chrono::SecondsFormat::Millis, false)
                )
            })
            .collect()));
        self.expanded.insert(498);
    }

    #[cfg(any(test, feature = "qa"))]
    pub fn qa_loading(&mut self, empty: bool) {
        if empty {
            self.receive(Ok(String::new()));
        }
        self.loading = true;
        self.dirty = false;
    }

    /// Footer status for the modal's `less`-style line: a mode block
    /// (`FOLLOW`, `LIVE` or `PAUSED`) and the visible/total line count.
    pub fn status_line(&self) -> (&'static str, String) {
        let mode = match (self.live, self.autoscroll) {
            (false, _) => "PAUSED",
            (true, true) => "FOLLOW",
            (true, false) => "LIVE",
        };
        (mode, format!("{}/{}", self.visible.len(), self.lines.len()))
    }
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
            wrap: true,
            syntax_tint: false,
            numbers: true,
            time_preset: "all".into(),
            draft_since: String::new(),
            draft_until: String::new(),
            expanded: HashSet::new(),
            request: 0,
            loading: false,
            delta: false,
            dirty: true,
            last_poll: Instant::now(),
            visible: vec![],
            filter_key: None,
            level_counts: [0; 4],
            scroll_to_top: true,
        }
    }
    pub fn receive(&mut self, result: Result<String, String>) {
        self.loading = false;
        let delta = std::mem::take(&mut self.delta);
        match result {
            Ok(text) if delta => {
                self.append(&text);
                self.error = None;
            }
            Ok(text) => {
                // Docker returns a complete tail on each refresh, often unchanged.
                if self.text != text {
                    // Tails shift when new entries arrive. Keep expansion attached
                    // to the original entry, never to an unrelated row number.
                    let expanded: HashSet<_> = self
                        .expanded
                        .iter()
                        .filter_map(|&i| self.lines.get(i))
                        .map(|l| l.raw.clone())
                        .collect();
                    self.lines = text.lines().map(parse_line).collect();
                    self.expanded = self
                        .lines
                        .iter()
                        .enumerate()
                        .filter_map(|(i, line)| expanded.contains(&line.raw).then_some(i))
                        .collect();
                    self.level_counts = ["error", "warn", "info", "debug"]
                        .map(|level| self.lines.iter().filter(|l| l.level == level).count());
                    self.text = text;
                    self.filter_key = None;
                    self.scroll_to_top = self.autoscroll;
                }
                self.error = None;
            }
            Err(err) => self.error = Some(err),
        }
    }
    /// Appends a `--since` reply: parses only new entries and keeps the tail size.
    fn append(&mut self, text: &str) {
        let fresh = new_entries(&self.lines, text);
        if fresh.is_empty() {
            return;
        }
        self.lines.extend(fresh.into_iter().map(parse_line));
        let excess = self
            .lines
            .len()
            .saturating_sub(self.options.tail.clamp(10, 5000) as usize);
        if excess > 0 {
            self.lines.drain(..excess);
            self.expanded = self
                .expanded
                .iter()
                .filter_map(|&i| i.checked_sub(excess))
                .collect();
        }
        self.text = self
            .lines
            .iter()
            .map(|l| l.raw.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        self.level_counts = ["error", "warn", "info", "debug"]
            .map(|level| self.lines.iter().filter(|l| l.level == level).count());
        self.filter_key = None;
        self.scroll_to_top = self.autoscroll;
    }
    /// Newest shown timestamp, when a live refresh can ask only for later entries.
    fn delta_since(&self) -> Option<String> {
        (!self.dirty
            && self.live
            && self.error.is_none()
            && self.options.timestamps
            && self.options.until.trim().is_empty())
        .then(|| self.lines.last())
        .flatten()
        .map(|line| line.timestamp.clone())
        .filter(|timestamp| !timestamp.is_empty())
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
            .extend(self.lines.iter().enumerate().rev().filter_map(|(i, line)| {
                ((self.level == "all" || self.level == line.level)
                    && (query.is_empty() || line.raw.to_lowercase().contains(&query)))
                .then_some(i)
            }));
        self.filter_key = Some((query, self.level.clone()));
        self.scroll_to_top = self.autoscroll;
    }
    /// Time until the next live refresh is due, so the UI can wake for it.
    pub fn next_poll_in(&self) -> Option<Duration> {
        (self.live && !self.loading).then(|| LIVE_POLL.saturating_sub(self.last_poll.elapsed()))
    }
    pub fn poll(&mut self, backend: Option<&Backend>, sequence: &mut u64) {
        if let Some(backend) = backend
            && !self.loading
            && (self.dirty || (self.live && self.last_poll.elapsed() >= LIVE_POLL))
        {
            *sequence += 1;
            let since = self.delta_since();
            self.request = *sequence;
            self.loading = true;
            self.delta = since.is_some();
            self.dirty = false;
            self.last_poll = Instant::now();
            backend.send(Command::Logs {
                request: self.request,
                container: self.container.clone(),
                options: match since {
                    // Docker's `--since` is inclusive; `new_entries` drops repeats.
                    Some(since) => LogsOptions {
                        since,
                        ..self.options.clone()
                    },
                    None => self.options.clone(),
                },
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
                font_id: design::console::font(12.0),
                line_height: Some(17.4),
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
            font_id: design::console::font(12.0),
            line_height: Some(17.4),
            color,
            ..Default::default()
        },
    );
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(logs: &mut Logs, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(680.0, 560.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| logs.ui(ui));
            },
        )
    }

    #[test]
    fn loaders_distinguish_first_fetch_empty_output_refresh_and_failure() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let mut logs = Logs::new("fixture".into());
        logs.qa_loading(true);
        let texts = |output: egui::FullOutput| {
            output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let mut output = frame(&mut logs, &ctx, vec![]);
        for _ in 0..3 {
            output = frame(&mut logs, &ctx, vec![]);
        }
        let pending = texts(output);
        assert!(pending.contains("Retrieving container logs"));
        assert!(!pending.contains("No log output yet"));
        logs.receive(Ok(String::new()));
        let empty = texts(frame(&mut logs, &ctx, vec![]));
        assert!(empty.contains("No log output yet"));
        assert!(!empty.contains("Retrieving container logs"));
        logs.receive(Ok("INFO retained output".into()));
        logs.qa_loading(false);
        let refresh = texts(frame(&mut logs, &ctx, vec![]));
        assert!(refresh.contains("retained output"));
        assert!(!refresh.contains("Retrieving container logs"));
        logs.receive(Err("fixture failure".into()));
        assert!(!logs.loading);
        let failed = texts(frame(&mut logs, &ctx, vec![]));
        assert!(failed.contains("retained output"));
        assert!(failed.contains("fixture failure"));
    }
    #[test]
    fn collapsed_resource_events_render_the_complete_log_payload() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let mut logs = Logs::new("container".into());
        logs.wrap = true;
        let payload = r#"{"event":"resources","rssBytes":77090816,"extraction":{"active":0,"queued":2},"streams":{"active":3,"cachedBytes":31322603}}"#;
        logs.receive(Ok(format!("2026-10-26T12:00:00Z {payload}")));
        let mut output = frame(&mut logs, &ctx, vec![]);
        for _ in 0..3 {
            output = frame(&mut logs, &ctx, vec![]);
        }
        assert!(logs.expanded.is_empty());
        assert!(
            output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.text() == payload)),
            "Collapsed row must show all JSON fields, not just the event or message"
        );
        assert_eq!(logs.lines[0].message, payload);
        assert_eq!(logs.text, format!("2026-10-26T12:00:00Z {payload}"));
    }

    #[test]
    fn live_refresh_appends_only_new_entries_and_keeps_the_tail() {
        let mut logs = Logs::new("container".into());
        logs.options.tail = 10;
        let line = |n: u32| format!("2026-10-26T10:00:{n:02}.5Z INFO entry {n}");
        logs.receive(Ok((0..10).map(line).collect::<Vec<_>>().join("\n")));
        logs.expanded.insert(9);
        logs.dirty = false;
        assert_eq!(
            logs.delta_since().as_deref(),
            Some("2026-10-26T10:00:09.5Z")
        );
        logs.delta = true;
        // Docker's inclusive `--since` repeats the newest entry; a second entry
        // with the same time is new.
        logs.receive(Ok(format!(
            "{}\n2026-10-26T10:00:09.500Z INFO twin\n{}\n{}",
            line(9),
            line(10),
            line(11)
        )));
        assert_eq!(logs.lines.len(), 10);
        assert_eq!(logs.lines[0].raw, line(3));
        assert_eq!(logs.lines[6].raw, line(9));
        assert_eq!(logs.lines[7].message, "INFO twin");
        assert_eq!(logs.lines[9].raw, line(11));
        assert_eq!(logs.expanded, HashSet::from([6]));
        assert!(!logs.delta);
        // Older or repeated entries change nothing.
        logs.delta = true;
        logs.filter_key = Some((String::new(), "all".into()));
        logs.receive(Ok(format!("{}\n{}", line(4), line(11))));
        assert_eq!(logs.lines.len(), 10);
        assert!(logs.filter_key.is_some());
        // Changed options, an end time or hidden timestamps fetch the full tail.
        logs.options.until = "2026-10-27".into();
        assert!(logs.delta_since().is_none());
        logs.options.until.clear();
        logs.options.timestamps = false;
        assert!(logs.delta_since().is_none());
        logs.options.timestamps = true;
        logs.dirty = true;
        assert!(logs.delta_since().is_none());
    }

    #[test]
    fn newest_entries_appear_first_without_changing_original_output() {
        let original = "INFO oldest\nWARN middle\nINFO newest";
        let mut logs = Logs::new("container".into());
        logs.receive(Ok(original.into()));
        logs.filter_lines();
        assert_eq!(logs.visible, [2, 1, 0]);
        assert_eq!(logs.text, original);
        logs.query = "INFO".into();
        logs.filter_lines();
        assert_eq!(logs.visible, [2, 0]);
        logs.receive(Ok(format!("{original}\nINFO just arrived")));
        logs.filter_lines();
        assert_eq!(logs.visible, [3, 2, 0]);
        assert!(logs.scroll_to_top);
    }

    #[test]
    fn wrapping_constrains_long_unicode_and_unbroken_lines_to_viewport() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let mut logs = Logs::new("container".into());
        logs.wrap = false;
        logs.receive(Ok(format!(
            "2026-10-26T12:00:00Z INFO {} {}",
            "long words ".repeat(25),
            "界abcdef".repeat(60)
        )));
        for _ in 0..4 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        let id = egui::Id::new(("log-message", 0_usize));
        let unwrapped = ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
        assert!(unwrapped.width() > 1000.0);
        logs.wrap = true;
        for _ in 0..4 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        let wrapped = ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
        let (offset, viewport, content) = ctx
            .data(|d| {
                d.get_temp::<(egui::Vec2, egui::Rect, egui::Vec2)>(egui::Id::new(
                    "logs-scroll-metrics",
                ))
            })
            .unwrap();
        assert!(wrapped.height() > 40.0, "Line did not wrap: {wrapped:?}");
        assert!(
            wrapped.right() <= viewport.right() + 1.0,
            "Wrapped text overflows: {wrapped:?} / {viewport:?}"
        );
        assert!(
            content.x <= viewport.width() + 1.0,
            "Wrapped output still scrolls horizontally: {content:?}"
        );
        assert_eq!(offset.x, 0.0);
    }

    #[test]
    fn expanded_json_follows_reference_inset_and_stays_bounded() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let mut logs = Logs::new("container".into());
        logs.wrap = true;
        let value = serde_json::json!({"event":"resources", "rssBytes":77090816, "nested": {"active":0,"queued":0,"path":"界".repeat(400)}, "streams":{"active":0,"cachedBytes":31322603}});
        logs.receive(Ok(format!("2026-10-26T12:00:00Z {value}")));
        logs.expanded.insert(0);
        for _ in 0..4 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        let message = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("log-message", 0_usize))))
            .unwrap();
        let details = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("json-detail-rect")))
            .unwrap();
        let (_, viewport, _) = ctx
            .data(|d| {
                d.get_temp::<(egui::Vec2, egui::Rect, egui::Vec2)>(egui::Id::new(
                    "logs-scroll-metrics",
                ))
            })
            .unwrap();
        assert!(
            (message.left() - details.left() - 28.0).abs() <= 2.0,
            "Details do not align: {message:?} / {details:?}"
        );
        assert!(details.right() <= viewport.right() + 1.0);
        assert!(
            details.height() >= 180.0,
            "Detail viewport collapsed: {details:?}"
        );
        assert!(
            details.height() <= 425.0,
            "Expanded detail is not bounded: {details:?}"
        );
        assert!(logs.lines[0].message.contains("rssBytes"));
    }

    #[test]
    fn follow_tracks_top_and_pauses_while_reading_older_entries() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let mut logs = Logs::new("container".into());
        let tail = |n| {
            (0..n)
                .map(|i| format!("INFO entry {i}\n"))
                .collect::<String>()
        };
        logs.receive(Ok(tail(120)));
        for _ in 0..4 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        let metrics = || {
            ctx.data(|d| {
                d.get_temp::<(egui::Vec2, egui::Rect, egui::Vec2)>(egui::Id::new(
                    "logs-scroll-metrics",
                ))
            })
            .unwrap()
        };
        assert_eq!(metrics().0.y, 0.0);
        let pointer = metrics().1.center();
        let _ = frame(
            &mut logs,
            &ctx,
            vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -300.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        for _ in 0..20 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        assert!(metrics().0.y > 50.0);
        assert!(!logs.autoscroll);
        logs.receive(Ok(tail(130)));
        for _ in 0..4 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        assert!(
            metrics().0.y > 50.0,
            "Paused reading position jumped to newest"
        );
        logs.autoscroll = true;
        logs.scroll_to_top = true;
        for _ in 0..4 {
            let _ = frame(&mut logs, &ctx, vec![]);
        }
        assert_eq!(metrics().0.y, 0.0);
        logs.receive(Ok(tail(140)));
        let _ = frame(&mut logs, &ctx, vec![]);
        assert_eq!(metrics().0.y, 0.0);
        assert_eq!(logs.visible[0], 139);
    }

    #[test]
    fn structured_rows_keep_all_fields_and_expansion_follows_tail_updates() {
        let first = r#"{"level":"info","msg":"first","request_id":1}"#;
        let second = r#"{"level":"warn","msg":null,"message":"second","request_id":2}"#;
        let mut logs = Logs::new("container".into());
        logs.receive(Ok(format!("{first}\n{second}")));
        assert_eq!(logs.lines[1].message, second);
        assert_eq!(logs.lines[1].raw, second);
        logs.expanded.insert(1);
        logs.receive(Ok(format!("{second}\nplain next event")));
        assert_eq!(logs.expanded, HashSet::from([0]));
        logs.receive(Ok("entirely new output".into()));
        assert!(logs.expanded.is_empty());
        assert_eq!(logs.lines[0].message, "entirely new output");
    }

    #[test]
    fn toolbar_and_json_disclosure_respond_to_clicks() {
        let ctx = egui::Context::default();
        design::install(&ctx);
        let mut logs = Logs::new("container".into());
        logs.autoscroll = false;
        logs.receive(Ok(r#"{"level":"info","msg":"hello","request_id":7}"#.into()));
        let run = |logs: &mut Logs, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 600.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| logs.ui(ui));
                },
            )
        };
        let mut output = run(&mut logs, vec![]);
        for _ in 0..3 {
            output = run(&mut logs, vec![]);
        }
        let text_pos = |output: &egui::FullOutput, label: &str| {
            output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() / 2.0)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing log control: {label}"))
        };
        let click = |logs: &mut Logs, pos| {
            for pressed in [true, false] {
                let _ = run(
                    logs,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        click(&mut logs, text_pos(&output, "pause"));
        assert!(!logs.live);
        let output = run(&mut logs, vec![]);
        let _ = text_pos(&output, "resume");
        let _ = text_pos(&output, "paused");
        click(&mut logs, text_pos(&output, "follow"));
        assert!(logs.autoscroll);
        let rect = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("log-expand", 0_usize))))
            .unwrap();
        click(&mut logs, rect.center());
        assert!(logs.expanded.contains(&0));
        let output = run(&mut logs, vec![]);
        let _ = text_pos(&output, "Copy JSON");
        assert!(output.shapes.iter().any(
            |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains("request_id"))
        ));
    }

    #[test]
    fn filters_track_search_severity_refresh_and_empty_results() {
        let mut logs = Logs::new("container".into());
        logs.receive(Ok(
            "INFO Café ready\nWARN CAFÉ retry\nDEBUG unrelated".into()
        ));
        logs.query = "cAfÉ".into();
        logs.filter_lines();
        assert_eq!(logs.visible, [1, 0]);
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
        assert_eq!(logs.visible, [1, 0]);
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
