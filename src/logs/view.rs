//! Console reference layout. Parsing, filters and polling remain owned by Logs.
use super::*;
use crate::ui::{
    console as c,
    docker::{self as d, at},
    tui,
};
impl Logs {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.scope(|ui| {
            c::style(ui);
            self.filter_lines();
            let rect = ui.available_rect_before_wrap();
            let width = rect.width();
            let compact = width < 1000.0;
            let colors = c::colors(ui);
            let command = at(rect.min, 0.0, 0.0, width, 30.0);
            c::surface(ui, command, colors.strip);
            self.command_strip(ui, command);
            let toolbar = at(
                rect.min,
                0.0,
                30.0,
                width,
                if compact { 78.0 } else { 44.0 },
            );
            c::surface(ui, toolbar, colors.modal);
            self.toolbar(ui, toolbar, compact);
            let mut y = toolbar.bottom();
            if self.time_preset == "custom" {
                let range =
                    egui::Rect::from_min_size(egui::pos2(rect.left(), y), egui::vec2(width, 76.0));
                c::surface(ui, range, colors.modal);
                self.custom_range(ui, range);
                y = range.bottom();
            }
            let severity =
                egui::Rect::from_min_size(egui::pos2(rect.left(), y), egui::vec2(width, 40.0));
            c::surface(ui, severity, colors.raised);
            self.severity_strip(ui, severity);
            self.filter_lines();
            y = severity.bottom();
            if let Some(error) = &self.error {
                c::label(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(rect.left() + 16.0, y),
                        egui::vec2(width - 32.0, 28.0),
                    ),
                    format!("! {error}"),
                    11.0,
                    design::tone(ui, design::RED),
                );
                y += 28.0;
            }
            let viewport = egui::Rect::from_min_max(egui::pos2(rect.left(), y), rect.max);
            ui.painter().rect_filled(viewport, 0.0, colors.viewport);
            c::slot(ui, viewport, "log-viewport", |ui| self.viewport(ui));
            ui.allocate_rect(rect, egui::Sense::hover());
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("log-controls-rect"),
                    egui::Rect::from_min_max(command.min, severity.max),
                )
            });
        });
    }
    /// The request as the shell pipeline it is: `$ docker logs --tail 500 -t name
    /// | grep -i "query"`. Filters show up in the command, so what is on screen
    /// always matches what was asked for.
    fn command_strip(&self, ui: &mut egui::Ui, rect: egui::Rect) {
        let colors = c::colors(ui);
        let accent = d::colors(ui).selected_text;
        let amber = design::tone(ui, Color32::from_rgb(251, 191, 36));
        let tail = format!(" --tail {}", self.options.tail);
        let since = (!self.options.since.trim().is_empty())
            .then(|| format!(" --since {}", self.options.since.trim()));
        let until = (!self.options.until.trim().is_empty())
            .then(|| format!(" --until {}", self.options.until.trim()));
        let name = format!(" {}", self.container);
        let grep = (!self.query.is_empty()).then(|| format!(" | grep -i \"{}\"", self.query));
        let mut parts: Vec<tui::Part<'_>> = vec![
            ("$ ", colors.green),
            ("docker logs", colors.text),
            (&tail, accent),
        ];
        if self.options.timestamps {
            parts.push((" -t", accent));
        }
        if let Some(since) = &since {
            parts.push((since, colors.muted));
        }
        if let Some(until) = &until {
            parts.push((until, colors.muted));
        }
        parts.push((&name, colors.text));
        if let Some(grep) = &grep {
            parts.push((grep, amber));
        }
        let status_width = if rect.width() < 1000.0 { 248.0 } else { 320.0 };
        let available = (rect.width() - status_width - 72.0).max(80.0);
        let clip = at(rect.min, 16.0, 0.0, available, rect.height());
        let width = tui::parts(
            ui,
            rect.left() + 16.0,
            rect.center().y,
            &parts,
            tui::mono(12.0),
            clip,
        )
        .min(available);
        let cli = crate::model::logs_command(&self.container, &self.options).unwrap_or_else(|_| {
            format!(
                "docker logs --tail {} {}",
                self.options.tail, self.container
            )
        });
        c::copy(
            ui,
            at(rect.min, 22.0 + width, 4.0, 22.0, 22.0),
            "",
            cli.trim_end_matches(" 2>&1"),
            Kind::Ghost,
        );
        // Totals live on the level tabs; the header only adds a filtered count.
        let count = if self.loading && self.lines.is_empty() {
            Some("awaiting output".to_owned())
        } else if self.visible.len() != self.lines.len() {
            Some(format!(
                "{} of {} shown",
                self.visible.len(),
                self.lines.len()
            ))
        } else {
            None
        };
        let live = if self.loading {
            "fetching"
        } else if self.live {
            "live"
        } else {
            "paused"
        };
        let mut parts = vec![];
        if let Some(count) = &count {
            parts.extend([(count.as_str(), colors.text), (" • ", colors.faint)]);
        }
        if rect.width() >= 1000.0 {
            parts.extend([("newest first", colors.muted), (" • ", colors.faint)]);
        }
        parts.push((
            live,
            if self.live && !self.loading {
                colors.green
            } else {
                colors.muted
            },
        ));
        let widths: Vec<_> = parts
            .iter()
            .map(|(text, color)| {
                ui.painter()
                    .layout_no_wrap((*text).into(), c::font(11.0), *color)
                    .size()
                    .x
            })
            .collect();
        let mut x = rect.width() - 16.0 - widths.iter().sum::<f32>();
        if self.loading {
            design::loading::indicator(ui, at(rect.min, x - 22.0, 0.0, 16.0, 30.0), colors.blue);
        }
        for ((text, color), width) in parts.into_iter().zip(widths) {
            c::label(ui, at(rect.min, x, 0.0, width, 30.0), text, 11.0, color);
            x += width;
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, rect: egui::Rect, compact: bool) {
        let colors = c::colors(ui);
        let y = if compact { 44.0 } else { 8.0 };
        let search = at(rect.min, 16.0, 8.0, 256.0, 26.0);
        d::panel(ui, search, colors.viewport, colors.button_border, 0.0);
        let response = c::slot(
            ui,
            search.shrink2(egui::vec2(12.0, 1.0)),
            "log-search-field",
            |ui| {
                ui.add_sized(
                    ui.available_size(),
                    egui::TextEdit::singleline(&mut self.query)
                        .id_salt("log_search")
                        .font(c::font(12.0))
                        .frame(false)
                        .margin(egui::Margin::symmetric(0, 3))
                        .hint_text(RichText::new("Search logs…").color(colors.faint)),
                )
            },
        );
        if !ui.ctx().wants_keyboard_input()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Slash))
        {
            response.request_focus();
        }
        if self.query.is_empty() {
            c::label(
                ui,
                at(search.min, search.width() - 16.0, 0.0, 10.0, 26.0),
                "/",
                10.0,
                colors.faint,
            );
        } else if c::button(
            ui,
            at(search.min, search.width() - 24.0, 2.0, 22.0, 22.0),
            "clear-query",
            Some(Icon::Close),
            "",
            Kind::Ghost,
        )
        .on_hover_text("Clear log search")
        .clicked()
        {
            self.query.clear();
        }
        let controls_x = if compact { 16.0 } else { 280.0 };
        c::slot(
            ui,
            at(rect.min, controls_x, y, 112.0, 26.0),
            "tail-slot",
            |ui| {
                c::dropdown(
                    ui,
                    "log_tail",
                    112.0,
                    format!("{} lines", self.options.tail),
                    |ui| {
                        for n in [100, 200, 500, 1000, 2000, 2500, 5000] {
                            if design::dropdown_value(
                                ui,
                                &mut self.options.tail,
                                n,
                                format!("{n} lines"),
                            )
                            .changed()
                            {
                                self.dirty = true;
                            }
                        }
                    },
                );
            },
        );
        c::slot(
            ui,
            at(rect.min, controls_x + 120.0, y, 98.0, 26.0),
            "time-slot",
            |ui| {
                c::dropdown(
                    ui,
                    "log_time",
                    98.0,
                    match self.time_preset.as_str() {
                        "all" => "All time".into(),
                        "custom" => "Custom range".into(),
                        _ => format!("Last {}", self.time_preset),
                    },
                    |ui| {
                        for preset in [
                            "all", "5m", "15m", "30m", "1h", "6h", "12h", "24h", "7d", "custom",
                        ] {
                            let label = match preset {
                                "all" => "All time".into(),
                                "custom" => "Custom range…".into(),
                                _ => format!("Last {preset}"),
                            };
                            if design::dropdown_value(
                                ui,
                                &mut self.time_preset,
                                preset.into(),
                                label,
                            )
                            .changed()
                            {
                                if preset == "custom" {
                                    self.draft_since = self.options.since.clone();
                                    self.draft_until = self.options.until.clone();
                                } else {
                                    self.options.since = match preset {
                                        "all" => String::new(),
                                        "7d" => "168h".into(),
                                        _ => preset.into(),
                                    };
                                    self.options.until.clear();
                                    self.dirty = true;
                                }
                            }
                        }
                    },
                );
            },
        );
        let options = c::button(
            ui,
            at(rect.min, controls_x + 226.0, y, 132.0, 26.0),
            "view-options",
            Some(Icon::Sliders),
            "View options",
            Kind::Ghost,
        );
        egui::Popup::menu(&options).show(|ui| {
            design::caption(ui, "DISPLAY");
            if ui
                .checkbox(&mut self.options.timestamps, "Timestamps")
                .changed()
            {
                self.dirty = true;
            }
            ui.checkbox(&mut self.numbers, "Line numbers");
            ui.checkbox(&mut self.wrap, "Wrap long lines");
            ui.checkbox(&mut self.syntax_tint, "Syntax tint");
            if ui
                .checkbox(&mut self.autoscroll, "Follow latest output")
                .changed()
                && self.autoscroll
            {
                self.scroll_to_top = true;
            }
        });
        #[cfg(feature = "qa")]
        ui.data_mut(|data| data.insert_temp(egui::Id::new("qa-log-options"), options.rect));
        let action_y = 8.0;
        // Right-aligned: `pause` `refresh` `copy` `save`, widths from their labels.
        let size = 12.0;
        let live_label = if self.live { "pause" } else { "resume" };
        let widths = [
            tui::button_width(ui, None, "resume", size),
            tui::button_width(ui, None, "refresh", size),
            tui::button_width(ui, None, "copy", size) + 18.0,
            tui::button_width(ui, None, "save", size),
        ];
        let mut x = rect.width() - 16.0 - widths.iter().sum::<f32>() - 18.0;
        if tui::button(
            ui,
            at(rect.min, x, action_y, widths[0], 28.0),
            "live",
            None,
            live_label,
            if self.live {
                tui::Tone::Plain
            } else {
                tui::Tone::Accent
            },
            size,
        )
        .on_hover_text(if self.live {
            "Pause automatic refresh"
        } else {
            "Resume refreshing every 3 seconds"
        })
        .clicked()
        {
            self.live = !self.live;
        }
        x += widths[0] + 6.0;
        ui.add_enabled_ui(!self.loading, |ui| {
            if tui::button(
                ui,
                at(rect.min, x, action_y, widths[1], 28.0),
                "refresh",
                None,
                if self.loading { "" } else { "refresh" },
                tui::Tone::Plain,
                size,
            )
            .on_hover_text("Refresh logs now")
            .clicked()
            {
                self.dirty = true;
            }
        });
        if self.loading {
            design::loading::indicator(
                ui,
                at(
                    rect.min,
                    x + widths[1] / 2.0 - 8.0,
                    action_y + 6.0,
                    16.0,
                    16.0,
                ),
                colors.blue,
            );
        }
        x += widths[1] + 6.0;
        c::copy(
            ui,
            at(rect.min, x, action_y, widths[2], 28.0),
            "copy",
            &self.text,
            Kind::Default,
        );
        x += widths[2] + 6.0;
        if tui::button(
            ui,
            at(rect.min, x, action_y, widths[3], 28.0),
            "export",
            None,
            "save",
            tui::Tone::Plain,
            size,
        )
        .on_hover_text("Export original log output")
        .clicked()
            && let Some(path) = rfd::FileDialog::new()
                .set_file_name(format!("{}-logs.log", self.container))
                .save_file()
            && let Err(error) = std::fs::write(path, &self.text)
        {
            self.error = Some(error.to_string());
        }
    }
    fn custom_range(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        c::slot(
            ui,
            rect.shrink2(egui::vec2(16.0, 8.0)),
            "custom-log-range",
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 5.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        design::caption(ui, "SINCE");
                        ui.add(
                            design::field(
                                ui,
                                &mut self.draft_since,
                                "RFC3339 or duration, e.g. 1h",
                            )
                            .desired_width(210.0),
                        );
                    });
                    ui.vertical(|ui| {
                        design::caption(ui, "UNTIL · OPTIONAL");
                        ui.add(
                            design::field(ui, &mut self.draft_until, "RFC3339 or duration")
                                .desired_width(210.0),
                        );
                    });
                    if design::compact_button(ui, Icon::Check, "Apply range", Kind::Selected)
                        .clicked()
                    {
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
                            Err(error) => self.error = Some(error.to_string()),
                        }
                    }
                });
            },
        );
    }
    /// Level filters as inverse-video tabs (`all 30  error 0  warn 5 …`) and the
    /// follow toggle.
    fn severity_strip(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let colors = c::colors(ui);
        let mut x = 16.0;
        let pending = self.loading && self.lines.is_empty();
        for (index, (level, label)) in [
            ("all", "all"),
            ("error", "error"),
            ("warn", "warn"),
            ("info", "info"),
            ("debug", "debug"),
        ]
        .into_iter()
        .enumerate()
        {
            let count = if index == 0 {
                self.lines.len()
            } else {
                self.level_counts[index - 1]
            };
            let text = if pending {
                format!("{label} —")
            } else {
                format!("{label} {count}")
            };
            let selected = self.level == level;
            let w = tui::text_width(ui, &text, 12.0) + 14.0;
            let tab = at(rect.min, x, 9.0, w, 22.0);
            // Unselected levels keep their colour so counts read at a glance.
            let idle = if index == 0 {
                colors.text
            } else if count == 0 {
                colors.faint
            } else {
                design::tone(ui, level_color(level))
            };
            let response =
                tui::tab_colored(ui, tab, ("severity", level), &text, selected, 12.0, idle)
                    .on_hover_text(format!("Show {label} lines"));
            if response.clicked() {
                self.level = level.into();
            }
            x += w + 4.0;
        }
        let follow_width = tui::button_width(ui, None, "follow", 12.0);
        if tui::button(
            ui,
            at(
                rect.min,
                rect.width() - 16.0 - follow_width,
                7.0,
                follow_width,
                26.0,
            ),
            "follow",
            None,
            "follow",
            if self.autoscroll {
                tui::Tone::Accent
            } else {
                tui::Tone::Plain
            },
            12.0,
        )
        .on_hover_text("Keep newest entries at the top; scrolling pauses Follow")
        .clicked()
        {
            self.autoscroll = !self.autoscroll;
            self.scroll_to_top = self.autoscroll;
        }
    }
    fn viewport(&mut self, ui: &mut egui::Ui) {
        let colors = c::colors(ui);
        if self.visible.is_empty() {
            let origin = ui.cursor().min;
            if self.loading && self.lines.is_empty() && self.error.is_none() {
                let rect = at(
                    origin,
                    16.0,
                    20.0,
                    ui.available_width() - 32.0,
                    ui.available_height().min(190.0) - 28.0,
                );
                design::loading::panel(
                    ui,
                    rect,
                    "Retrieving container logs",
                    "Recent output will appear here",
                );
                return;
            }
            c::label(
                ui,
                at(origin, 16.0, 20.0, ui.available_width() - 32.0, 24.0),
                if self.lines.is_empty() {
                    "> No log output yet"
                } else {
                    "> No matching log lines"
                },
                12.0,
                colors.muted,
            );
            if !self.lines.is_empty()
                && c::button(
                    ui,
                    at(origin, 16.0, 52.0, 120.0, 26.0),
                    "reset",
                    Some(Icon::Refresh),
                    "Reset filters",
                    Kind::Default,
                )
                .clicked()
            {
                self.level = "all".into();
                self.query.clear();
            }
            return;
        }
        let mut scroll = egui::ScrollArea::new([!self.wrap, true])
            .id_salt(("logs", &self.container))
            .auto_shrink([false, false]);
        if self.wrap {
            scroll = scroll.horizontal_scroll_offset(0.0);
        }
        if std::mem::take(&mut self.scroll_to_top) && self.autoscroll {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        // Keep every row aligned, including the longer success severity label.
        let level_width = if self.lines.iter().any(|line| line.level == "success") {
            51.0
        } else if self.level_counts.iter().any(|&n| n > 0) {
            43.0
        } else {
            7.2
        };
        let viewport_width = ui.available_width();
        let output = if !self.wrap && self.expanded.is_empty() {
            scroll.show_rows(ui, 26.0, self.visible.len(), |ui, range| {
                for i in range {
                    self.line_ui(ui, self.visible[i], viewport_width, level_width);
                }
            })
        } else {
            scroll.show_viewport(ui, |ui, viewport| {
                ui.add_space(6.0);
                for i in 0..self.visible.len() {
                    self.line_ui(ui, self.visible[i], viewport.width(), level_width);
                }
            })
        };
        if output.state.offset.y > 0.5 {
            self.autoscroll = false;
        }
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("logs-scroll-metrics"),
                (output.state.offset, output.inner_rect, output.content_size),
            )
        });
    }
    fn line_ui(&mut self, ui: &mut egui::Ui, index: usize, viewport_width: f32, level_width: f32) {
        let colors = c::colors(ui);
        let line = &self.lines[index];
        let gutter = 18.0
            + if self.numbers { 46.0 } else { 0.0 }
            + if self.options.timestamps { 100.4 } else { 0.0 }
            + level_width
            + 14.0
            + 26.0;
        let message_width = (viewport_width - gutter - 16.0).max(40.0);
        let mut job = if self.syntax_tint && line.json.is_some() {
            details::highlight(ui, &line.message)
        } else {
            ansi_job(
                &line.message,
                colors.text,
                if self.wrap {
                    message_width
                } else {
                    f32::INFINITY
                },
            )
        };
        job.wrap.max_width = if self.wrap {
            message_width
        } else {
            f32::INFINITY
        };
        job.wrap.break_anywhere = self.wrap;
        let galley = ui.painter().layout_job(job);
        let row_width = if self.wrap {
            viewport_width
        } else {
            viewport_width.max(gutter + galley.size().x + 16.0)
        };
        let row_height = (galley.size().y + 8.0).max(26.0);
        ui.push_id(index, |ui| {
            let (row, row_response) =
                ui.allocate_exact_size(egui::vec2(row_width, row_height), egui::Sense::hover());
            // Preserve measured scroll geometry, but don't create selection,
            // timestamp and gutter layouts for rows outside the viewport.
            if !ui.is_rect_visible(row) && !self.expanded.contains(&index) {
                return;
            }
            let shape = ui.painter().add(egui::Shape::Noop);
            let mut x = 18.0;
            if self.numbers {
                let text = (index + 1).to_string();
                let w = ui
                    .painter()
                    .layout_no_wrap(text.clone(), c::font(12.0), colors.faint)
                    .size()
                    .x;
                c::label(
                    ui,
                    at(row.min, x + 32.0 - w, 4.0, w, 18.0),
                    text,
                    12.0,
                    colors.faint,
                );
                x += 46.0;
            }
            if self.options.timestamps {
                let time = chrono::DateTime::parse_from_rfc3339(&line.timestamp)
                    .map(|time| {
                        time.with_timezone(&chrono::Local)
                            .format("%H:%M:%S%.3f")
                            .to_string()
                    })
                    .unwrap_or_else(|_| line.timestamp.clone());
                c::label(
                    ui,
                    at(row.min, x, 4.0, 86.4, 18.0),
                    time,
                    12.0,
                    colors.muted,
                )
                .on_hover_text(&line.timestamp);
                x += 100.4;
            }
            c::label(
                ui,
                at(row.min, x, 4.0, level_width, 18.0),
                if line.level == "unknown" {
                    "-"
                } else {
                    line.level
                },
                12.0,
                if line.level == "unknown" {
                    colors.faint
                } else {
                    design::tone(ui, level_color(line.level))
                },
            );
            x += level_width + 14.0;
            if line.json.is_some() {
                let disclosure = c::button(
                    ui,
                    at(row.min, x - 4.0, 3.0, 20.0, 20.0),
                    "expand",
                    Some(if self.expanded.contains(&index) {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    }),
                    "",
                    Kind::Ghost,
                );
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(egui::Id::new(("log-expand", index)), disclosure.rect)
                });
                if disclosure.clicked() && !self.expanded.remove(&index) {
                    self.expanded.insert(index);
                }
            }
            let message = at(
                row.min,
                gutter,
                4.0,
                if self.wrap {
                    message_width
                } else {
                    galley.size().x
                },
                galley.size().y,
            );
            let response = c::slot(ui, message, "log-message", |ui| {
                ui.add(
                    egui::Label::new(galley.clone())
                        .wrap_mode(if self.wrap {
                            egui::TextWrapMode::Wrap
                        } else {
                            egui::TextWrapMode::Extend
                        })
                        .selectable(true),
                )
            });
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new(("log-message", index)), response.rect)
            });
            response.context_menu(|ui| {
                if design::compact_button(ui, Icon::Copy, "Copy original log line", Kind::Ghost)
                    .clicked()
                {
                    ui.ctx().copy_text(line.raw.clone());
                    ui.close();
                }
            });
            let expanded = self.expanded.contains(&index);
            if expanded && let Some(json) = &line.json {
                ui.add_space(8.0);
                let inset = (gutter - 28.0).max(16.0);
                let top = ui.cursor().top();
                ui.scope_builder(
                    egui::UiBuilder::new().id_salt("expanded-json").max_rect(at(
                        egui::pos2(row.left(), top),
                        inset,
                        0.0,
                        viewport_width - inset - 20.0,
                        500.0,
                    )),
                    |ui| {
                        ui.set_width(viewport_width - inset - 20.0);
                        details::show(ui, json);
                    },
                );
                ui.add_space(8.0);
            }
            let full =
                egui::Rect::from_min_max(row.min, egui::pos2(row.right(), ui.cursor().top()));
            ui.painter().set(
                shape,
                egui::Shape::rect_filled(
                    full,
                    0.0,
                    if expanded {
                        colors.raised
                    } else if row_response.hovered() {
                        colors.header
                    } else {
                        egui::Color32::TRANSPARENT
                    },
                ),
            );
            if expanded {
                ui.painter().vline(
                    row.left() + 1.0,
                    full.y_range(),
                    egui::Stroke::new(2.0_f32, colors.blue),
                );
            }
        });
    }
}
