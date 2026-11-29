//! Docker overview measured in logical pixels from the supplied HTML reference.
use super::*;
use design::docker::{self as d, at};
use design::tui;

impl Console {
    pub(in crate::app) fn docker_ui(&mut self, ui: &mut egui::Ui) {
        ui.scope(|ui| {
            d::style(ui);
            let c = d::colors(ui);
            let viewport_width = ui.available_width();
            let padding = if viewport_width >= 1024.0 { 24.0 } else { 16.0 };
            let width = viewport_width.min(1440.0) - padding * 2.0;
            let left = ui.min_rect().left() + (viewport_width - width) / 2.0;
            egui::ScrollArea::vertical()
                .id_salt("docker_page")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(18.0);
                    self.docker_header(ui, left, width);
                    if let Some((message, error)) = self.notice.clone() {
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            design::message(ui, &message, error);
                            if design::icon_button(ui, Icon::Close, "Dismiss notification", false)
                                .clicked()
                            {
                                self.notice = None;
                            }
                        });
                    }
                    let list = match &self.containers {
                        Some(Ok(list)) => Arc::clone(list),
                        Some(Err(error)) => {
                            let error = error.clone();
                            ui.add_space(20.0);
                            self.docker_unavailable(ui, left, width, &error);
                            return;
                        }
                        None => {
                            super::loading::dashboard(ui, left, width, viewport_width, self.table);
                            return;
                        }
                    };
                    let summary = match self.docker_summary.take() {
                        Some(summary)
                            if summary.matches(&list, &self.query, &self.filter, &self.sort) =>
                        {
                            summary
                        }
                        _ => DockerSummary::new(&list, &self.query, &self.filter, &self.sort),
                    };
                    let running = summary.running;
                    ui.add_space(22.0);
                    self.docker_tiles(ui, left, width, viewport_width, &list, &summary);
                    ui.add_space(16.0);
                    self.docker_toolbar(ui, left, width, list.len(), running);
                    ui.add_space(16.0);
                    // The toolbar may have just changed the search, filter or sort.
                    let summary = if summary.matches(&list, &self.query, &self.filter, &self.sort) {
                        summary
                    } else {
                        DockerSummary::new(&list, &self.query, &self.filter, &self.sort)
                    };
                    let filtered: Vec<&Container> =
                        summary.order.iter().map(|&i| &list[i]).collect();
                    self.docker_summary = Some(summary);
                    let origin = egui::pos2(left, ui.cursor().top());
                    ui.allocate_rect(at(origin, 0.0, 0.0, width, 16.0), egui::Sense::hover());
                    tui::text(
                        ui,
                        at(origin, 2.0, 0.0, width - 4.0, 16.0),
                        &format!(
                            "-- {} of {} {} --",
                            filtered.len(),
                            list.len(),
                            if list.len() == 1 {
                                "container"
                            } else {
                                "containers"
                            }
                        ),
                        tui::mono(12.0),
                        c.faint,
                        false,
                    );
                    ui.add_space(14.0);
                    if filtered.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(32.0);
                            ui.label("No matching containers");
                            design::hint(ui, "Try a different search or reset the filters.");
                            if design::button(ui, Icon::Refresh, "Reset filters", Kind::Default)
                                .clicked()
                            {
                                self.query.clear();
                                self.filter = "all".into();
                            }
                        });
                    } else {
                        let origin = egui::pos2(left, ui.cursor().top());
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(at(
                                origin,
                                0.0,
                                0.0,
                                width,
                                ui.available_height(),
                            )),
                            |ui| {
                                ui.set_width(width);
                                if self.table {
                                    self.container_list(ui, &filtered);
                                } else {
                                    let columns = if viewport_width >= 1280.0 {
                                        3
                                    } else if viewport_width >= 768.0 {
                                        2
                                    } else {
                                        1
                                    };
                                    let card_width =
                                        (width - 16.0 * (columns - 1) as f32) / columns as f32;
                                    for row in filtered.chunks(columns) {
                                        let y = ui.cursor().top();
                                        let row_rect = at(
                                            egui::pos2(left, y),
                                            0.0,
                                            0.0,
                                            width,
                                            super::cards::CARD_HEIGHT,
                                        );
                                        // Off-screen cards keep their space but skip painting.
                                        let visible = ui.is_rect_visible(row_rect);
                                        for (column, container) in
                                            row.iter().enumerate().filter(|_| visible)
                                        {
                                            let rect = at(
                                                egui::pos2(left, y),
                                                column as f32 * (card_width + 16.0),
                                                0.0,
                                                card_width,
                                                super::cards::CARD_HEIGHT,
                                            );
                                            self.container_card(ui, container, rect);
                                        }
                                        ui.allocate_rect(row_rect, egui::Sense::hover());
                                        ui.add_space(16.0);
                                    }
                                }
                            },
                        );
                    }
                    ui.add_space(20.0);
                });
        });
    }

    /// `root@host:~$ docker ps -a  # refreshed 2s ago` above a `containers_` title.
    fn docker_header(&mut self, ui: &mut egui::Ui, left: f32, width: f32) {
        let c = d::colors(ui);
        let origin = egui::pos2(left, ui.cursor().top());
        ui.allocate_rect(at(origin, 0.0, 0.0, width, 56.0), egui::Sense::hover());
        let clip = at(origin, 0.0, 0.0, width - 160.0, 56.0);
        let refreshed = self.docker_updated.map(|at| {
            let seconds = at.elapsed().as_secs();
            if seconds < 60 {
                format!("  # refreshed {seconds}s ago")
            } else {
                format!("  # refreshed {}m ago", seconds / 60)
            }
        });
        let (user_host, _) = self
            .connection
            .split_once(':')
            .unwrap_or((&self.connection, ""));
        let mut prompt: Vec<tui::Part<'_>> = vec![
            (user_host, c.green),
            (":", c.muted),
            ("~", c.blue),
            ("$ docker ps -a", c.muted),
        ];
        if let Some(refreshed) = &refreshed {
            prompt.push((refreshed, c.dim));
        }
        tui::parts(ui, origin.x, origin.y + 8.0, &prompt, tui::mono(12.0), clip);
        let title_width = tui::parts(
            ui,
            origin.x,
            origin.y + 38.0,
            &[("containers", c.white), ("_", c.blue)],
            tui::bold(24.0),
            clip,
        );
        if let Some(Ok(list)) = &self.containers {
            let running = list.iter().filter(|c| c.running()).count();
            let images = list.iter().map(|c| &c.image).collect::<HashSet<_>>().len();
            let summary = format!(
                "{running} running · {} exited · {images} {}",
                list.len() - running,
                if images == 1 { "image" } else { "images" }
            );
            tui::parts(
                ui,
                origin.x + title_width + 14.0,
                origin.y + 42.0,
                &[(&summary, c.faint)],
                tui::mono(12.0),
                clip,
            );
        }
        let refreshing = self.docker_refreshing || self.containers.is_none();
        let button_width = tui::button_width(ui, Some("⌘R"), "refresh", 12.0);
        let button = at(origin, width - button_width, 26.0, button_width, 28.0);
        if refreshing {
            design::loading::status(
                ui,
                at(origin, width - button_width - 104.0, 26.0, 96.0, 28.0),
                "refreshing",
                d::font(11.0, d::MONO),
                c.blue,
            );
        }
        if ui
            .add_enabled_ui(!refreshing, |ui| {
                tui::button(
                    ui,
                    button,
                    "docker-refresh",
                    Some("⌘R"),
                    "refresh",
                    tui::Tone::Plain,
                    12.0,
                )
            })
            .inner
            .on_hover_text("Refresh containers (⌘R)")
            .clicked()
        {
            self.refresh_docker();
        }
    }

    /// Six summary tiles: titled frames with a large value and a cell meter.
    fn docker_tiles(
        &mut self,
        ui: &mut egui::Ui,
        left: f32,
        width: f32,
        viewport_width: f32,
        list: &[Container],
        summary: &DockerSummary,
    ) {
        let c = d::colors(ui);
        let (columns, tile_height, tile_width) = tile_layout(viewport_width, width);
        let total = list.len();
        let running = summary.running;
        let share = |n: usize| {
            if total == 0 {
                0.0
            } else {
                n as f64 / total as f64
            }
        };
        let stats: [(&str, String, Color32, Option<f64>); 6] = [
            ("total", total.to_string(), c.blue, Some(share(total))),
            (
                "running",
                running.to_string(),
                c.green,
                Some(share(running)),
            ),
            (
                "exited",
                (total - running).to_string(),
                c.muted,
                Some(share(total - running)),
            ),
            (
                "cpu total",
                format!("{:.1}%", summary.cpu),
                c.blue,
                Some(f64::from(summary.cpu) / 100.0),
            ),
            ("images", summary.images.to_string(), c.blue, None),
            ("ports", summary.ports.to_string(), c.blue, None),
        ];
        let origin = egui::pos2(left, ui.cursor().top());
        let rows = total_rows(columns);
        ui.allocate_rect(
            at(
                origin,
                0.0,
                0.0,
                width,
                rows as f32 * tile_height + (rows - 1) as f32 * 12.0,
            ),
            egui::Sense::hover(),
        );
        for (index, (label, value, color, fraction)) in stats.iter().enumerate() {
            let r = at(
                origin,
                (index % columns) as f32 * (tile_width + 12.0),
                (index / columns) as f32 * (tile_height + 12.0),
                tile_width,
                tile_height,
            );
            let frame = at(r.min, 0.0, 8.0, tile_width, tile_height - 8.0);
            tui::frame(ui, frame, c.kpi, c.card_border);
            tui::title(
                ui,
                frame,
                tui::Edge::Left,
                8.0,
                &[(label, c.faint)],
                tui::mono(11.0),
                c.canvas,
            );
            tui::text(
                ui,
                at(frame.min, 12.0, 8.0, tile_width - 24.0, 30.0),
                value,
                tui::bold(if columns == 6 { 24.0 } else { 20.0 }),
                *color,
                false,
            );
            if let Some(fraction) = fraction {
                tui::meter(
                    ui,
                    at(
                        frame.min,
                        12.0,
                        frame.height() - 16.0,
                        tile_width - 24.0,
                        6.0,
                    ),
                    *fraction,
                    *color,
                );
            }
        }
    }

    /// `filter › …  [/] │ all 3  running 3  exited 0   sort: …  │ grid  list`.
    fn docker_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        left: f32,
        width: f32,
        total: usize,
        running: usize,
    ) {
        let c = d::colors(ui);
        let compact = width < 1040.0;
        let origin = egui::pos2(left, ui.cursor().top());
        let height = if compact { 82.0 } else { 46.0 };
        let rect = at(origin, 0.0, 0.0, width, height);
        ui.allocate_rect(rect, egui::Sense::hover());
        tui::frame(ui, rect, c.toolbar, c.border);
        let mut toolbar = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("docker-toolbar")
                .max_rect(rect),
        );
        let ui = &mut toolbar;
        let search_width = if compact {
            (width - 236.0).min(384.0)
        } else {
            (width - 620.0).min(384.0)
        };
        let prompt = "filter ›";
        let prompt_width = tui::text_width(ui, prompt, 12.0) + 8.0;
        tui::text(
            ui,
            at(origin, 12.0, 9.0, prompt_width, 28.0),
            prompt,
            tui::mono(12.0),
            c.green,
            false,
        );
        let search = at(
            origin,
            12.0 + prompt_width,
            9.0,
            search_width - prompt_width,
            28.0,
        );
        let edit = ui.put(
            search.with_max_x(search.right() - 30.0),
            egui::TextEdit::singleline(&mut self.query)
                .font(d::font(12.0, d::MONO))
                .text_color(c.white)
                .hint_text(RichText::new("name, image, id or port").color(c.faint))
                .frame(false)
                .margin(egui::Margin::symmetric(0, 6)),
        );
        if self.selected_container.is_none()
            && !ui.ctx().wants_keyboard_input()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Slash))
        {
            edit.request_focus();
        }
        if self.query.is_empty() {
            tui::text(
                ui,
                at(search.min, search.width() - 26.0, 0.0, 26.0, 28.0),
                "[/]",
                tui::mono(12.0),
                c.dim,
                true,
            );
        } else if tui::tab(
            ui,
            at(search.min, search.width() - 24.0, 4.0, 22.0, 20.0),
            "clear-docker-query",
            "×",
            false,
            12.0,
        )
        .on_hover_text("Clear search")
        .clicked()
        {
            self.query.clear();
        }
        let mut x = search.right() + 10.0;
        tui::text(
            ui,
            at(origin, x, 9.0, 10.0, 28.0),
            "│",
            tui::mono(12.0),
            c.dim,
            false,
        );
        x += 16.0;
        for (value, label, count) in [
            ("all", "all", total),
            ("running", "running", running),
            ("exited", "exited", total - running),
        ] {
            let text = format!("{label} {count}");
            let w = tui::text_width(ui, &text, 12.0) + 16.0;
            let selected = self.filter == value;
            if tui::tab(
                ui,
                at(origin, x, 12.0, w, 22.0),
                ("filter", value),
                &text,
                selected,
                12.0,
            )
            .on_hover_text(format!("{label}: {count} containers"))
            .clicked()
            {
                self.filter = value.into();
            }
            x += w + 4.0;
        }
        let controls_y = if compact { 46.0 } else { 8.0 };
        let controls_x = width - 300.0;
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("docker-sort-slot")
                .max_rect(at(origin, controls_x + 4.0, controls_y, 124.0, 30.0)),
            |ui| {
                d::sort_dropdown(ui, &mut self.sort);
            },
        );
        tui::text(
            ui,
            at(origin, width - 156.0, controls_y, 10.0, 30.0),
            "│",
            tui::mono(12.0),
            c.dim,
            false,
        );
        for (index, (label, table)) in [("grid", false), ("list", true)].into_iter().enumerate() {
            let x = width - 138.0 + index as f32 * 64.0;
            if tui::tab(
                ui,
                at(origin, x, controls_y + 4.0, 60.0, 22.0),
                ("view", label),
                label,
                self.table == table,
                12.0,
            )
            .on_hover_text(if table { "List view" } else { "Grid view" })
            .clicked()
            {
                self.table = table;
            }
        }
    }
}

/// Filtered row order and summary counts for one container snapshot. Rebuilt
/// only when the snapshot (by `Arc` identity), search, filter or sort changes,
/// so frames do not re-lowercase and re-sort every container.
pub(in crate::app) struct DockerSummary {
    list: Arc<[Container]>,
    query: String,
    filter: String,
    sort: String,
    order: Vec<usize>,
    running: usize,
    images: usize,
    ports: usize,
    cpu: f32,
}

impl DockerSummary {
    fn new(list: &Arc<[Container]>, query: &str, filter: &str, sort: &str) -> Self {
        let needle = query.to_lowercase();
        let mut order: Vec<usize> = (0..list.len())
            .filter(|&i| {
                let c = &list[i];
                (filter == "all" || (filter == "running") == c.running())
                    && (needle.is_empty()
                        || [&c.name, &c.id, &c.image, &c.ports]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&needle)))
            })
            .collect();
        order.sort_by(|&a, &b| {
            let (a, b) = (&list[a], &list[b]);
            match sort {
                "cpu" => b.cpu_pct().total_cmp(&a.cpu_pct()),
                "memory" => b.memory_used_bytes().total_cmp(&a.memory_used_bytes()),
                "image" => a.image.cmp(&b.image),
                "name" => a.name.cmp(&b.name),
                _ => b.running().cmp(&a.running()).then(a.name.cmp(&b.name)),
            }
        });
        Self {
            list: Arc::clone(list),
            query: query.to_owned(),
            filter: filter.to_owned(),
            sort: sort.to_owned(),
            order,
            running: list.iter().filter(|c| c.running()).count(),
            images: list.iter().map(|c| &c.image).collect::<HashSet<_>>().len(),
            ports: list.iter().map(|c| c.port_mappings().len()).sum(),
            cpu: list.iter().map(Container::cpu_pct).sum(),
        }
    }
    fn matches(&self, list: &Arc<[Container]>, query: &str, filter: &str, sort: &str) -> bool {
        Arc::ptr_eq(&self.list, list)
            && self.query == query
            && self.filter == filter
            && self.sort == sort
    }
}

/// Summary tile columns, height and width for the viewport.
pub(super) fn tile_layout(viewport_width: f32, width: f32) -> (usize, f32, f32) {
    let columns = if viewport_width >= 1024.0 { 6 } else { 3 };
    let height = if columns == 6 { 76.0 } else { 66.0 };
    (
        columns,
        height,
        (width - (columns - 1) as f32 * 12.0) / columns as f32,
    )
}

/// Rows of summary tiles for `columns` (six tiles in all).
pub(super) fn total_rows(columns: usize) -> usize {
    6usize.div_ceil(columns)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn container(name: &str, state: &str, ports: &str) -> Container {
        Container {
            id: format!("{name:0>12}"),
            name: name.into(),
            image: format!("{name}:latest"),
            state: state.into(),
            ports: ports.into(),
            ..Default::default()
        }
    }
    #[test]
    fn summary_filters_sorts_and_rebuilds_only_on_changed_inputs() {
        let list: Arc<[Container]> = vec![
            container("web", "exited", ""),
            container("api", "running", "80/tcp, 443/tcp"),
            container("db", "running", "5432/tcp"),
        ]
        .into();
        let summary = DockerSummary::new(&list, "", "all", "status");
        assert_eq!(summary.order, [1, 2, 0]);
        assert_eq!((summary.running, summary.images, summary.ports), (2, 3, 3));
        assert!(summary.matches(&list, "", "all", "status"));
        let refreshed: Arc<[Container]> = list.to_vec().into();
        assert!(!summary.matches(&refreshed, "", "all", "status"));
        assert!(!summary.matches(&list, "a", "all", "status"));
        assert!(!summary.matches(&list, "", "running", "status"));
        assert!(!summary.matches(&list, "", "all", "name"));
        assert_eq!(DockerSummary::new(&list, "API", "all", "name").order, [1]);
        assert_eq!(DockerSummary::new(&list, "", "stopped", "name").order, [0]);
    }
}
