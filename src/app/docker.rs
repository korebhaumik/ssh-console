//! Docker sidebar, dashboard, and container detail modal.
use super::*;

impl Console {
    pub(super) fn docker_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            caption(ui, "CONTAINERS");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!self.docker_refreshing, |ui| {
                    if design::icon_button(ui, Icon::Refresh, "Refresh containers", false).clicked()
                    {
                        self.refresh_docker();
                    }
                });
            });
        });
        let list = match self.containers.clone() {
            Some(Ok(list)) => list,
            Some(Err(err)) => {
                design::hint(ui, &err);
                return;
            }
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    design::hint(ui, "Loading containers…");
                });
                return;
            }
        };
        if list.is_empty() {
            design::hint(ui, "No running containers on this host.");
        }
        for c in list.iter() {
            design::inset(ui).inner_margin(11.0).show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 20.0;
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    dot(
                        ui,
                        if c.running() {
                            GREEN
                        } else {
                            design::palette(ui).muted
                        },
                    );
                    ui.add_sized(
                        [(ui.available_width() - 34.0).max(90.0), 28.0],
                        egui::Label::new(RichText::new(&c.name).strong().size(13.0))
                            .truncate()
                            .halign(egui::Align::Min),
                    );
                    if design::icon_button(ui, Icon::Terminal, "Open container shell", false)
                        .clicked()
                    {
                        self.new_terminal(Some(c.clone()));
                    }
                });
                ui.add(
                    egui::Label::new(RichText::new(&c.image).monospace().size(10.0).weak())
                        .truncate(),
                );
                ui.horizontal(|ui| {
                    design::hint(
                        ui,
                        &format!("CPU {}", if c.cpu.is_empty() { "—" } else { &c.cpu }),
                    );
                    ui.label(RichText::new("·").weak());
                    design::hint(ui, c.memory.split('/').next().unwrap_or("—"));
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if design::button(ui, Icon::List, "Logs", Kind::Ghost).clicked() {
                        self.select_container(c.clone(), false);
                    }
                    if design::button(
                        ui,
                        Icon::Settings,
                        "Details",
                        if self.expanded.contains(&c.id) {
                            Kind::Selected
                        } else {
                            Kind::Ghost
                        },
                    )
                    .clicked()
                        && !self.expanded.remove(&c.id)
                    {
                        self.expanded.insert(c.id.clone());
                        self.request_inspect(&c.id);
                    }
                    ui.label(RichText::new(&c.status).size(10.0).weak());
                });
                if self.expanded.contains(&c.id) {
                    ui.separator();
                    if let Some(result) = self.inspect.get(&c.id) {
                        match result {
                            Ok(v) => {
                                ui.label(
                                    RichText::new(format!("ID  {}", c.short_id()))
                                        .monospace()
                                        .size(10.0),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!(
                                            "Ports  {}",
                                            if c.ports.is_empty() { "None" } else { &c.ports }
                                        ))
                                        .size(11.0)
                                        .weak(),
                                    )
                                    .wrap(),
                                );
                                if let Some(networks) = v
                                    .pointer("/NetworkSettings/Networks")
                                    .and_then(|v| v.as_object())
                                {
                                    for (name, n) in networks {
                                        design::hint(
                                            ui,
                                            &format!(
                                                "{name}  {}",
                                                n["IPAddress"].as_str().unwrap_or("—")
                                            ),
                                        );
                                    }
                                }
                                if design::button(
                                    ui,
                                    Icon::Settings,
                                    "Full inspection",
                                    Kind::Ghost,
                                )
                                .clicked()
                                {
                                    self.select_container(c.clone(), true);
                                }
                            }
                            Err(e) => design::message(ui, e, true),
                        }
                    } else {
                        ui.spinner();
                    }
                }
            });
        }
    }
    pub(super) fn docker_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(7.0);
        ui.horizontal(|ui| {
            Frame::new()
                .fill(ACCENT.gamma_multiply(0.12))
                .corner_radius(10.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    design::icon(ui, Icon::Container, design::palette(ui).blue, 24.0);
                });
            ui.vertical(|ui| {
                ui.label(RichText::new("Containers").size(25.0).strong());
                ui.label(
                    RichText::new("Manage containers, inspect configuration and explore logs")
                        .small()
                        .weak(),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled_ui(!self.docker_refreshing, |ui| {
                        design::button(
                            ui,
                            Icon::Refresh,
                            if self.docker_refreshing {
                                "Refreshing…"
                            } else {
                                "Refresh"
                            },
                            Kind::Default,
                        )
                    })
                    .inner
                    .clicked()
                {
                    self.refresh_docker();
                }
            });
        });
        ui.add_space(9.0);
        if let Some((message, error)) = self.notice.clone() {
            ui.horizontal(|ui| {
                design::message(ui, &message, error);
                if design::icon_button(ui, Icon::Close, "Dismiss notification", false).clicked() {
                    self.notice = None;
                }
            });
        }
        let list = match self.containers.clone() {
            Some(Ok(list)) => list,
            Some(Err(err)) => {
                design::message(ui, &err, true);
                return;
            }
            None => {
                ui.spinner();
                ui.label("Loading containers…");
                return;
            }
        };
        let running = list.iter().filter(|c| c.running()).count();
        let images: HashSet<_> = list.iter().map(|c| &c.image).collect();
        let ports = list
            .iter()
            .map(|c| c.ports.split(',').filter(|s| !s.trim().is_empty()).count())
            .sum::<usize>();
        let blue = design::palette(ui).blue;
        let green = design::tone(ui, GREEN);
        let muted = design::palette(ui).muted;
        let stats = [
            ("TOTAL", list.len().to_string(), blue),
            ("RUNNING", running.to_string(), green),
            ("EXITED", (list.len() - running).to_string(), muted),
            (
                "CPU TOTAL",
                format!("{:.1}%", list.iter().map(Container::cpu_pct).sum::<f32>()),
                blue,
            ),
            ("IMAGES", images.len().to_string(), blue),
            ("PORTS", ports.to_string(), blue),
        ];
        ui.columns(6, |cols| {
            for (ui, (label, value, color)) in cols.iter_mut().zip(stats) {
                card(ui).inner_margin(14.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    caption(ui, label);
                    ui.label(RichText::new(value).size(25.0).strong().color(color));
                });
            }
        });
        ui.add_space(10.0);
        card(ui).inner_margin(10.0).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    design::field(&mut self.query, "Search name, image, ID or port…")
                        .desired_width(if ui.available_width() < 850.0 {
                            220.0
                        } else {
                            280.0
                        }),
                );
                if !self.query.is_empty()
                    && design::icon_button(ui, Icon::Close, "Clear search", false).clicked()
                {
                    self.query.clear();
                }
                for (filter, label) in
                    [("all", "All"), ("running", "Running"), ("exited", "Exited")]
                {
                    ui.selectable_value(&mut self.filter, filter.into(), label);
                }
                egui::ComboBox::from_id_salt("docker_sort")
                    .width(125.0)
                    .selected_text(format!("Sort: {}", self.sort))
                    .show_ui(ui, |ui| {
                        for sort in ["status", "cpu", "name", "image"] {
                            ui.selectable_value(&mut self.sort, sort.into(), sort);
                        }
                    });
                if design::icon_button(ui, Icon::Grid, "Card view", !self.table).clicked() {
                    self.table = false;
                }
                if design::icon_button(ui, Icon::List, "Table view", self.table).clicked() {
                    self.table = true;
                }
            });
        });
        let query = self.query.to_lowercase();
        let mut filtered: Vec<_> = list
            .iter()
            .filter(|c| {
                (self.filter == "all" || (self.filter == "running") == c.running())
                    && (query.is_empty()
                        || [&c.name, &c.id, &c.image, &c.ports]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&query)))
            })
            .collect();
        filtered.sort_by(|a, b| match self.sort.as_str() {
            "cpu" => b.cpu_pct().total_cmp(&a.cpu_pct()),
            "image" => a.image.cmp(&b.image),
            "name" => a.name.cmp(&b.name),
            _ => b.running().cmp(&a.running()).then(a.name.cmp(&b.name)),
        });
        ui.label(
            RichText::new(format!("{} containers", filtered.len()))
                .small()
                .weak(),
        );
        if filtered.is_empty() {
            ui.add_space(70.0);
            ui.vertical_centered(|ui| {
                design::icon(ui, Icon::Search, design::palette(ui).muted, 28.0);
                ui.label(RichText::new("No matching containers").size(18.0).strong());
                design::hint(ui, "Try a different search or reset the filters.");
                if design::button(ui, Icon::Refresh, "Reset filters", Kind::Default).clicked() {
                    self.query.clear();
                    self.filter = "all".into();
                }
            });
            return;
        }
        egui::ScrollArea::both()
            .id_salt("docker_main")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.table {
                    egui::Grid::new("docker_table")
                        .striped(true)
                        .spacing([16.0, 13.0])
                        .min_col_width(70.0)
                        .show(ui, |ui| {
                            for label in [
                                "CONTAINER",
                                "IMAGE",
                                "STATUS",
                                "CPU",
                                "MEMORY",
                                "PORTS",
                                "ACTIONS",
                            ] {
                                caption(ui, label);
                            }
                            ui.end_row();
                            for c in filtered {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&c.name).strong());
                                    if ui.small_button(c.short_id()).clicked() {
                                        ui.ctx().copy_text(c.id.clone());
                                    }
                                });
                                ui.add_sized(
                                    [170.0, 30.0],
                                    egui::Label::new(RichText::new(&c.image).small()).truncate(),
                                )
                                .on_hover_text(&c.image);
                                ui.colored_label(
                                    if c.running() { GREEN } else { Color32::GRAY },
                                    if c.running() { "Running" } else { "Exited" },
                                );
                                ui.label(&c.cpu);
                                ui.label(&c.memory);
                                ui.add_sized(
                                    [150.0, 30.0],
                                    egui::Label::new(RichText::new(&c.ports).small()).truncate(),
                                )
                                .on_hover_text(&c.ports);
                                self.container_actions(ui, c);
                                ui.end_row();
                            }
                        });
                } else {
                    let columns = ((ui.available_width() / 320.0).floor() as usize).clamp(1, 4);
                    for row in filtered.chunks(columns) {
                        ui.columns(columns, |uis| {
                            for (ui, c) in uis.iter_mut().zip(row) {
                                self.container_card(ui, c);
                            }
                        });
                        ui.add_space(4.0);
                    }
                }
            });
    }
    fn container_card(&mut self, ui: &mut egui::Ui, c: &Container) {
        card(ui).inner_margin(17.0).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().interact_size.y = 20.0;
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                design::icon(ui, Icon::Container, design::palette(ui).blue, 20.0);
                ui.add(egui::Label::new(RichText::new(&c.name).strong().size(16.0)).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    design::badge(
                        ui,
                        if c.running() { "Running" } else { "Exited" },
                        if c.running() {
                            GREEN
                        } else {
                            design::palette(ui).muted
                        },
                    );
                });
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(c.short_id()).monospace().size(10.0).weak());
                ui.label(RichText::new("·").weak());
                ui.label(
                    RichText::new(c.category())
                        .size(10.0)
                        .color(design::palette(ui).blue),
                );
            });
            ui.add(
                egui::Label::new(RichText::new(&c.image).monospace().size(11.0).weak()).truncate(),
            )
            .on_hover_text(&c.image);
            ui.add_space(4.0);
            design::inset(ui).show(ui, |ui| {
                ui.columns(2, |cols| {
                    caption(&mut cols[0], "CPU USAGE");
                    cols[0].label(
                        RichText::new(if c.cpu.is_empty() { "—" } else { &c.cpu })
                            .size(21.0)
                            .strong()
                            .color(design::tone(
                                &cols[0],
                                if c.cpu_pct() >= 80.0 { RED } else { GREEN },
                            )),
                    );
                    cols[0].add(
                        egui::ProgressBar::new((c.cpu_pct() / 100.0).clamp(0.0, 1.0))
                            .fill(ACCENT)
                            .desired_height(4.0),
                    );
                    caption(&mut cols[1], "MEMORY");
                    cols[1].label(
                        RichText::new(c.memory.split('/').next().unwrap_or("—").trim())
                            .size(20.0)
                            .strong(),
                    );
                    cols[1].label(
                        RichText::new(
                            c.memory
                                .split('/')
                                .nth(1)
                                .map(|s| format!("of {}", s.trim()))
                                .unwrap_or("Not reported".into()),
                        )
                        .size(10.0)
                        .weak(),
                    );
                });
            });
            ui.label(RichText::new(&c.status).size(11.0).weak());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                if c.ports.is_empty() {
                    design::hint(ui, "No published ports");
                }
                for port in c.ports.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    let token = port
                        .replace("0.0.0.0:", "")
                        .replace("[::]:", "")
                        .replace("->", " → ")
                        .replace("/tcp", "")
                        .replace("/udp", "");
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(token)
                                    .monospace()
                                    .size(10.0)
                                    .color(design::palette(ui).blue),
                            )
                            .fill(ACCENT.gamma_multiply(0.07))
                            .stroke(Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.2))),
                        )
                        .on_hover_text("Copy port mapping")
                        .clicked()
                    {
                        ui.ctx().copy_text(port.into());
                    }
                }
            });
            ui.add_space(3.0);
            ui.separator();
            self.container_actions(ui, c);
        });
    }
    fn container_actions(&mut self, ui: &mut egui::Ui, c: &Container) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if design::button(ui, Icon::List, "Logs", Kind::Ghost).clicked() {
                self.select_container(c.clone(), false);
            }
            if design::button(ui, Icon::Settings, "Inspect", Kind::Ghost).clicked() {
                self.select_container(c.clone(), true);
            }
            if design::button(ui, Icon::Terminal, "Shell", Kind::Selected)
                .on_hover_text("Open an interactive shell in this container")
                .clicked()
            {
                self.new_terminal(Some(c.clone()));
            }
            ui.add_enabled_ui(!self.actions.contains(&c.id), |ui| {
                ui.menu_button("More", |ui| {
                    caption(ui, "CONTAINER ACTIONS");
                    if design::button(ui, Icon::Refresh, "Restart container", Kind::Ghost).clicked()
                    {
                        self.action(&c.id, "restart");
                        ui.close();
                    }
                    if design::button(ui, Icon::Close, "Stop container", Kind::Danger).clicked() {
                        self.action(&c.id, "stop");
                        ui.close();
                    }
                    ui.separator();
                    design::copy_button(ui, "Copy container ID", &c.id);
                });
            });
            if self.actions.contains(&c.id) {
                ui.spinner();
                design::hint(ui, "Working…");
            }
        });
    }
    pub(super) fn container_window(&mut self, ctx: &egui::Context) {
        let Some(mut container) = self.selected_container.clone() else {
            return;
        };
        if let Some(Ok(containers)) = &self.containers
            && let Some(c) = containers.iter().find(|c| c.id == container.id)
        {
            container = c.clone();
        }
        let width = (ctx.content_rect().width() - 80.0).clamp(600.0, 1080.0);
        let height = (ctx.content_rect().height() - 250.0).clamp(250.0, 520.0);
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("container_details_modal"))
            .backdrop_color(Color32::from_black_alpha(175))
            .frame(
                Frame::new()
                    .fill(design::Palette::new(ctx.style().visuals.dark_mode).surface)
                    .stroke(ctx.style().visuals.window_stroke)
                    .corner_radius(14.0)
                    .shadow(ctx.style().visuals.window_shadow)
                    .inner_margin(20.0),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    Frame::new()
                        .fill(ACCENT.gamma_multiply(0.13))
                        .corner_radius(9.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            design::icon(ui, Icon::Container, design::palette(ui).blue, 22.0);
                        });
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&container.name).size(21.0).strong());
                        ui.label(
                            RichText::new(container.short_id())
                                .monospace()
                                .size(11.0)
                                .color(design::palette(ui).muted),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if design::icon_button(ui, Icon::Close, "Close details · Esc", false)
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if design::segment(ui, Icon::List, "Logs", !self.inspect_tab, 100.0).clicked() {
                        self.inspect_tab = false;
                    }
                    if design::segment(ui, Icon::Settings, "Inspect", self.inspect_tab, 110.0)
                        .clicked()
                    {
                        self.inspect_tab = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        design::badge(
                            ui,
                            if container.running() {
                                "Running"
                            } else {
                                "Exited"
                            },
                            if container.running() {
                                GREEN
                            } else {
                                design::palette(ui).muted
                            },
                        );
                        ui.add(
                            egui::Label::new(RichText::new(&container.image).size(11.0).weak())
                                .truncate(),
                        );
                    });
                });
                ui.separator();
                let body = ui.available_rect_before_wrap();
                ui.allocate_ui_with_layout(
                    Vec2::new(width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_clip_rect(
                            egui::Rect::from_min_size(body.min, Vec2::new(width, height))
                                .intersect(ui.clip_rect()),
                        );
                        if self.inspect_tab {
                            ui.horizontal(|ui| {
                                caption(ui, "CONFIGURATION");
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if design::button(ui, Icon::Refresh, "Refresh", Kind::Ghost)
                                            .clicked()
                                        {
                                            self.inspect.remove(&container.id);
                                            self.request_inspect(&container.id);
                                        }
                                    },
                                );
                            });
                            egui::ScrollArea::both()
                                .id_salt("inspect_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if let Some(data) = self.inspect.get(&container.id) {
                                        match data {
                                            Ok(value) => {
                                                inspect_details(ui, value, &mut self.env_filter)
                                            }
                                            Err(err) => design::message(ui, err, true),
                                        }
                                    } else {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            design::hint(ui, "Loading container configuration…");
                                        });
                                    }
                                });
                        } else if let Some(logs) = &mut self.logs {
                            logs.poll(self.backend.as_ref(), &mut self.log_sequence);
                            logs.ui(ui);
                        }
                    },
                );
                ui.separator();
                ui.horizontal(|ui| {
                    design::hint(ui, "Esc to close");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if design::button(ui, Icon::Terminal, "Open shell", Kind::Primary).clicked()
                        {
                            self.new_terminal(Some(container.clone()));
                            close = true;
                        }
                        if design::button(ui, Icon::Close, "Done", Kind::Default).clicked() {
                            close = true;
                        }
                    });
                });
            });
        if close || response.should_close() {
            self.selected_container = None;
            self.logs = None;
        }
    }
}

fn inspect_details(ui: &mut egui::Ui, v: &serde_json::Value, filter: &mut String) {
    caption(ui, "# CONTAINER CONFIGURATION");
    egui::Grid::new("inspect_identity")
        .num_columns(2)
        .spacing([20.0, 8.0])
        .show(ui, |ui| {
            for (label, value) in [
                ("ID", v["Id"].as_str().unwrap_or("—")),
                ("Created", v["Created"].as_str().unwrap_or("—")),
                (
                    "Image",
                    v.pointer("/Config/Image")
                        .and_then(|v| v.as_str())
                        .unwrap_or("—"),
                ),
                ("Image ID", v["Image"].as_str().unwrap_or("—")),
            ] {
                ui.label(RichText::new(label).weak());
                ui.add(egui::Label::new(value).selectable(true));
                ui.end_row();
            }
            for field in ["Entrypoint", "Cmd"] {
                ui.label(RichText::new(field).weak());
                ui.add(egui::Label::new(v["Config"][field].to_string()).selectable(true));
                ui.end_row();
            }
        });
    ui.separator();
    caption(ui, "# ENVIRONMENT");
    ui.add(design::field(filter, "Filter environment variables…").desired_width(350.0));
    if let Some(env) = v.pointer("/Config/Env").and_then(|v| v.as_array()) {
        let query = filter.to_lowercase();
        egui::Grid::new("inspect_env")
            .striped(true)
            .spacing([24.0, 6.0])
            .show(ui, |ui| {
                for value in env
                    .iter()
                    .filter_map(|v| v.as_str())
                    .filter(|s| query.is_empty() || s.to_lowercase().contains(&query))
                {
                    let (key, value) = value.split_once('=').unwrap_or((value, ""));
                    ui.label(RichText::new(key).color(ACCENT));
                    ui.add(egui::Label::new(value).selectable(true));
                    ui.end_row();
                }
            });
    }
    ui.separator();
    caption(ui, "# VOLUMES / MOUNTS");
    if let Some(mounts) = v["Mounts"].as_array() {
        for m in mounts {
            ui.add(
                egui::Label::new(format!(
                    "{}  {} → {}  [{}]",
                    m["Type"].as_str().unwrap_or(""),
                    m["Source"].as_str().unwrap_or(""),
                    m["Destination"].as_str().unwrap_or(""),
                    if m["RW"].as_bool().unwrap_or(false) {
                        "rw"
                    } else {
                        "ro"
                    }
                ))
                .selectable(true),
            );
        }
    }
    ui.separator();
    caption(ui, "# NETWORKS");
    if let Some(networks) = v
        .pointer("/NetworkSettings/Networks")
        .and_then(|v| v.as_object())
    {
        for (name, n) in networks {
            ui.label(RichText::new(name).strong());
            ui.add(
                egui::Label::new(format!(
                    "IP: {}    Gateway: {}    MAC: {}",
                    n["IPAddress"].as_str().unwrap_or("—"),
                    n["Gateway"].as_str().unwrap_or("—"),
                    n["MacAddress"].as_str().unwrap_or("—")
                ))
                .selectable(true),
            );
        }
    }
    ui.separator();
    ui.collapsing("Raw inspect JSON", |ui| {
        if ui.button("copy JSON").clicked() {
            ui.ctx()
                .copy_text(serde_json::to_string_pretty(v).unwrap_or_default());
        }
        ui.add(
            egui::Label::new(
                RichText::new(serde_json::to_string_pretty(v).unwrap_or_default())
                    .monospace()
                    .size(11.0),
            )
            .selectable(true),
        );
    });
}
