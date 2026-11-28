//! Docker overview measured in logical pixels from the supplied HTML reference.
use super::*;
use design::docker::{self as d, at};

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
                    ui.add_space(20.0);
                    let top = ui.cursor().top();
                    let origin = egui::pos2(left, top);
                    let header = at(origin, 0.0, 0.0, width, 45.5);
                    ui.allocate_rect(header, egui::Sense::hover());
                    d::panel(
                        ui,
                        at(origin, 0.0, 1.0, 44.0, 44.0),
                        if ui.visuals().dark_mode {
                            Color32::from_rgb(15, 21, 35)
                        } else {
                            c.elevated
                        },
                        c.card_border,
                        12.0,
                    );
                    d::glyph(
                        ui,
                        at(origin, 0.0, 1.0, 44.0, 44.0),
                        Icon::Container,
                        20.0,
                        c.blue,
                    );
                    d::label(
                        ui,
                        at(origin, 58.0, 0.0, width - 180.0, 27.5),
                        "Containers",
                        20.0,
                        d::SEMIBOLD,
                        c.white,
                    );
                    d::label(
                        ui,
                        at(origin, 58.0, 29.5, width - 180.0, 16.0),
                        "Monitor resources, explore logs and inspect configuration.",
                        12.0,
                        d::SANS,
                        c.muted,
                    );
                    let refreshing = self.docker_refreshing || self.containers.is_none();
                    if ui
                        .add_enabled_ui(!refreshing, |ui| {
                            d::button(
                                ui,
                                at(origin, width - 96.0, 8.0, 96.0, 30.0),
                                "docker-refresh",
                                if refreshing {
                                    None
                                } else {
                                    Some(Icon::Refresh)
                                },
                                if refreshing { "" } else { "Refresh" },
                                d::Button::Default,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        self.refresh_docker();
                    }
                    if refreshing {
                        design::loading::status(
                            ui,
                            at(origin, width - 86.0, 8.0, 80.0, 30.0),
                            "Refreshing",
                            d::font(10.0, d::MONO),
                            c.blue,
                        );
                    }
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
                    let stats = [
                        ("TOTAL", list.len().to_string(), c.blue, Some(Icon::Layers)),
                        ("RUNNING", running.to_string(), c.green, None),
                        ("EXITED", (list.len() - running).to_string(), c.muted, None),
                        (
                            "CPU TOTAL",
                            format!("{:.1}%", summary.cpu),
                            c.blue,
                            Some(Icon::Cpu),
                        ),
                        (
                            "IMAGES",
                            summary.images.to_string(),
                            c.blue,
                            Some(Icon::Image),
                        ),
                        (
                            "PORTS",
                            summary.ports.to_string(),
                            c.blue,
                            Some(Icon::Network),
                        ),
                    ];
                    ui.add_space(20.0);
                    let columns = if viewport_width >= 1024.0 { 6 } else { 3 };
                    let tile_height = if columns == 6 { 86.5 } else { 62.0 };
                    let tile_width = (width - (columns - 1) as f32 * 12.0) / columns as f32;
                    let origin = egui::pos2(left, ui.cursor().top());
                    ui.allocate_rect(
                        at(
                            origin,
                            0.0,
                            0.0,
                            width,
                            if columns == 6 {
                                tile_height
                            } else {
                                tile_height * 2.0 + 12.0
                            },
                        ),
                        egui::Sense::hover(),
                    );
                    for (index, (label, value, color, icon)) in stats.iter().enumerate() {
                        let r = at(
                            origin,
                            (index % columns) as f32 * (tile_width + 12.0),
                            (index / columns) as f32 * (tile_height + 12.0),
                            tile_width,
                            tile_height,
                        );
                        let response =
                            ui.interact(r, ui.id().with(("kpi", index)), egui::Sense::hover());
                        d::panel(
                            ui,
                            r,
                            if response.hovered() { c.surface } else { c.kpi },
                            if response.hovered() {
                                c.card_border
                            } else {
                                c.border
                            },
                            12.0,
                        );
                        let top = if columns == 6 { 14.0 } else { 8.0 };
                        d::label(
                            ui,
                            at(r.min, 16.0, top, tile_width - 46.0, 16.5),
                            *label,
                            11.0,
                            d::MEDIUM,
                            c.muted,
                        );
                        let icon_rect = at(r.min, tile_width - 30.0, top, 14.0, 16.5);
                        if let Some(icon) = icon {
                            d::glyph(ui, icon_rect, *icon, 14.0, c.dim);
                        } else {
                            ui.painter().circle_filled(
                                icon_rect.center(),
                                3.0,
                                if index == 1 { c.green } else { c.dim },
                            );
                        }
                        d::label(
                            ui,
                            at(
                                r.min,
                                16.0,
                                if columns == 6 { 38.5 } else { 27.0 },
                                tile_width - 32.0,
                                32.0,
                            ),
                            value,
                            24.0,
                            d::MONO,
                            *color,
                        );
                    }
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
                    let count_rect = at(origin, 2.0, 0.0, width - 4.0, 16.0);
                    ui.allocate_rect(at(origin, 0.0, 0.0, width, 16.0), egui::Sense::hover());
                    d::label(
                        ui,
                        count_rect,
                        format!(
                            "{} {}",
                            filtered.len(),
                            if filtered.len() == 1 {
                                "container"
                            } else {
                                "containers"
                            }
                        ),
                        12.0,
                        d::SANS,
                        c.muted,
                    );
                    ui.add_space(10.0);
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
                                        let row_rect =
                                            at(egui::pos2(left, y), 0.0, 0.0, width, 332.0);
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
                                                332.0,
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
        let height = if compact { 90.0 } else { 54.0 };
        let rect = at(origin, 0.0, 0.0, width, height);
        ui.allocate_rect(rect, egui::Sense::hover());
        d::panel(ui, rect, c.toolbar, c.border, 12.0);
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
        let search = at(origin, 11.0, 12.0, search_width, 30.0);
        d::panel(ui, search, c.recessed, c.card_border, 8.0);
        d::glyph(
            ui,
            at(search.min, 12.0, 0.0, 14.0, 30.0),
            Icon::Search,
            14.0,
            c.faint,
        );
        let edit = ui.put(
            search.shrink2(Vec2::new(32.0, 2.0)),
            egui::TextEdit::singleline(&mut self.query)
                .font(d::font(12.0, d::SANS))
                .text_color(c.text)
                .hint_text(RichText::new("Search name, image, ID or port…").color(c.faint))
                .frame(false)
                .margin(egui::Margin::symmetric(0, 4)),
        );
        if self.selected_container.is_none()
            && !ui.ctx().wants_keyboard_input()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Slash))
        {
            edit.request_focus();
        }
        if self.query.is_empty() {
            let key = at(search.min, search.width() - 27.0, 5.0, 19.0, 20.0);
            d::panel(ui, key, c.elevated, c.card_border, 3.0);
            d::label(
                ui,
                key.shrink2(Vec2::new(6.0, 0.0)),
                "/",
                10.0,
                d::MONO,
                c.muted,
            );
        } else if d::button(
            ui,
            at(search.min, search.width() - 27.0, 3.0, 24.0, 24.0),
            "clear-docker-query",
            Some(Icon::Close),
            "",
            d::Button::Ghost,
        )
        .on_hover_text("Clear search")
        .clicked()
        {
            self.query.clear();
        }
        let filters = at(origin, search_width + 21.0, 11.0, 204.0, 32.0);
        d::panel(ui, filters, c.recessed, c.border, 8.0);
        let mut x = filters.left() + 3.0;
        for (value, label, count, w) in [
            ("all", "All", total, 47.0),
            ("running", "Running", running, 81.0),
            ("exited", "Exited", total - running, 70.0),
        ] {
            let selected = self.filter == value;
            let r =
                egui::Rect::from_min_size(egui::pos2(x, filters.top() + 3.0), Vec2::new(w, 26.0));
            let response = d::button(
                ui,
                r,
                ("filter", value),
                None,
                "",
                if selected {
                    d::Button::Selected
                } else {
                    d::Button::Ghost
                },
            )
            .on_hover_text(format!("{label}: {count} containers"));
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::SelectableLabel,
                    ui.is_enabled(),
                    selected,
                    format!("{label} {count}"),
                )
            });
            if response.clicked() {
                self.filter = value.into();
            }
            d::label(
                ui,
                r.shrink2(Vec2::new(10.0, 0.0)),
                label,
                12.0,
                d::MEDIUM,
                if selected { c.selected_text } else { c.muted },
            );
            d::label(
                ui,
                at(r.min, w - 17.0, 0.0, 14.0, 26.0),
                count.to_string(),
                10.0,
                d::MONO,
                if selected { c.selected_text } else { c.faint },
            );
            x += w;
        }
        let controls_y = if compact { 50.0 } else { 12.0 };
        let controls_x = width - 278.0;
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("docker-sort-slot")
                .max_rect(at(origin, controls_x, controls_y, 124.0, 30.0)),
            |ui| {
                d::sort_dropdown(ui, &mut self.sort);
            },
        );
        let views = at(origin, width - 144.0, controls_y - 1.0, 133.0, 32.0);
        d::panel(ui, views, c.recessed, c.border, 8.0);
        if d::button(
            ui,
            at(views.min, 3.0, 3.0, 65.0, 26.0),
            "grid-view",
            Some(Icon::Grid),
            "Grid",
            if !self.table {
                d::Button::Selected
            } else {
                d::Button::Ghost
            },
        )
        .clicked()
        {
            self.table = false;
        }
        if d::button(
            ui,
            at(views.min, 69.0, 3.0, 61.0, 26.0),
            "list-view",
            Some(Icon::List),
            "List",
            if self.table {
                d::Button::Selected
            } else {
                d::Button::Ghost
            },
        )
        .clicked()
        {
            self.table = true;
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
            ports: list
                .iter()
                .map(|c| c.ports.split(',').filter(|p| !p.trim().is_empty()).count())
                .sum(),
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
