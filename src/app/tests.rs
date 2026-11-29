//! UI behavior and layout regression tests; no saved profiles or credential-file access.
use super::*;
#[test]
fn all_views_render_at_supported_sizes_in_both_themes() {
    for scene in [
        "login",
        "login-light",
        "key",
        "profiles",
        "error",
        "connecting",
        "workspace",
        "workspace-light",
        "workspace-reference",
        "workspace-reference-light",
        "workspace-reference-processes",
        "workspace-reference-security",
        "split",
        "docker",
        "docker-light",
        "table",
        "table-light",
        "logs",
        "logs-light",
        "logs-expanded",
        "logs-expanded-light",
        "inspect",
        "inspect-light",
        "telemetry-loading",
        "telemetry-loading-light",
        "processes-loading",
        "security-loading",
        "telemetry-error",
        "docker-loading",
        "docker-loading-light",
        "table-loading",
        "docker-refreshing",
        "action-loading",
        "inspect-loading",
        "inspect-loading-light",
        "logs-loading",
        "logs-loading-light",
        "logs-refreshing",
        "shell-loading",
        "docker-error-missing",
        "docker-error-permission",
        "docker-error-permission-light",
        "docker-error-daemon",
        "docker-error-other",
        "key-filled",
        "key-revealed",
    ] {
        for [w, h] in [[1280.0, 820.0], [1280.0, 660.0], [760.0, 580.0]] {
            let ctx = egui::Context::default();
            let mut app = Console::with_context(&ctx);
            app.qa_scene(&ctx, scene);
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(w, h))),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| {
                    if app.phase == Phase::Connected {
                        app.workspace(ctx);
                    } else {
                        app.login(ctx);
                    }
                });
                assert!(!output.shapes.is_empty(), "{scene} did not paint");
                if app.selected_container.is_some()
                    && let Some(rect) =
                        ctx.memory(|m| m.area_rect(egui::Id::new("container_details_modal")))
                {
                    assert!(
                        rect.height() <= h - 4.0 && rect.width() <= w - 4.0,
                        "{scene} modal exceeds window {w}x{h}: {rect:?}"
                    );
                }
                if app.phase != Phase::Connected
                    && let Some(rect) = ctx
                        .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-workbench")))
                {
                    assert!(
                        rect.height() <= h - 4.0 && rect.width() <= w - 4.0,
                        "{scene} card exceeds {h}: {rect:?}"
                    );
                }
            }
        }
    }
}
#[test]
fn login_fields_accept_pointer_focus_and_text_input() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    let run = |app: &mut Console, events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(1280.0, 820.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.login(ctx),
        )
    };
    let mut output = run(&mut app, vec![]);
    for _ in 0..3 {
        output = run(&mut app, vec![]);
    }
    let pos = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "hostname or IPv4 / IPv6" => {
                Some(text.pos + Vec2::new(20.0, 6.0))
            }
            _ => None,
        })
        .expect("Host field was not rendered");
    let _ = run(
        &mut app,
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let _ = run(
        &mut app,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let _ = run(&mut app, vec![egui::Event::Text("127.0.0.1".into())]);
    assert_eq!(app.form.host, "127.0.0.1");
}
#[test]
fn modal_dropdown_keeps_focus_and_escape_dismisses_one_layer() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "logs");
    let run = |app: &mut Console, events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(1280.0, 820.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.workspace(ctx),
        )
    };
    let mut output = run(&mut app, vec![]);
    for _ in 0..3 {
        output = run(&mut app, vec![]);
    }
    let pos = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "View options" => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
        .expect("Missing view-options dropdown");
    for pressed in [true, false] {
        let _ = run(
            &mut app,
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
    assert!(egui::Popup::is_any_open(&ctx));
    let escape = |pressed| egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = run(&mut app, vec![escape(true)]);
    assert!(
        app.selected_container.is_some(),
        "Escape should close the dropdown before the modal"
    );
    let _ = run(&mut app, vec![escape(false)]);
    let _ = run(&mut app, vec![escape(true)]);
    assert!(app.selected_container.is_none());
    assert!(app.logs.is_none());
}
#[test]
fn split_and_tab_changes_preserve_shell_identity() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.new_terminal(None);
    let first = app.active;
    app.set_layout(Layout::Columns);
    assert_eq!(app.active, first);
    assert_ne!(app.secondary, first);
    let ids: Vec<_> = app.terminals.iter().map(|t| t.id).collect();
    app.set_layout(Layout::Rows);
    app.set_layout(Layout::Single);
    assert_eq!(ids, app.terminals.iter().map(|t| t.id).collect::<Vec<_>>());
    app.close_terminal(first.unwrap());
    assert_eq!(app.terminals.len(), 1);
    assert!(app.active.is_some());
}

pub(super) fn docker_frame(
    app: &mut Console,
    ctx: &egui::Context,
    size: Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.workspace(ctx),
    )
}

pub(super) fn click_at(app: &mut Console, ctx: &egui::Context, size: Vec2, pos: egui::Pos2) {
    for pressed in [true, false] {
        let _ = docker_frame(
            app,
            ctx,
            size,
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
}

pub(super) fn text_position(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("Missing control: {label}"))
}

#[test]
fn list_toggle_and_row_logs_action_work_at_both_sizes() {
    for size in [Vec2::new(1280.0, 820.0), Vec2::new(760.0, 580.0)] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "docker");
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        click_at(&mut app, &ctx, size, text_position(&output, "list"));
        assert!(app.table);
        for _ in 0..3 {
            let _ = docker_frame(&mut app, &ctx, size, vec![]);
        }
        // api-service is the first row after the default name/status sort.
        let id = "abc789def012";
        let rect = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("list-logs", id))))
            .expect("Logs action missing");
        let actions = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("list-actions", id))))
            .unwrap();
        assert!(
            rect.right() <= size.x && actions.right() <= size.x,
            "List actions overflow at {size:?}"
        );
        assert!(
            rect.bottom() < size.y - 28.0,
            "First row is not reachable at {size:?}"
        );
        click_at(&mut app, &ctx, size, rect.center());
        assert_eq!(
            app.selected_container.as_ref().map(|c| c.id.as_str()),
            Some(id)
        );
        assert!(!app.inspect_tab);
        assert_eq!(app.logs.as_ref().map(Logs::container), Some(id));
    }
}

#[test]
fn list_rows_show_ports_only_when_wide_enough() {
    for (size, wide) in [
        (Vec2::new(1280.0, 820.0), true),
        (Vec2::new(760.0, 580.0), false),
    ] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "table");
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        let has = |label: &str| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label))
        };
        // "PORTS" also labels a summary tile, so check the row's value.
        assert_eq!(has("3000→3000/tcp"), wide, "{size:?}");
    }
}

#[test]
fn list_action_menus_target_their_own_container() {
    let size = Vec2::new(1280.0, 820.0);
    for id in ["abc789def012", "def456abc123"] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "table");
        for _ in 0..4 {
            let _ = docker_frame(&mut app, &ctx, size, vec![]);
        }
        let rect = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("list-menu", id))))
            .expect("Menu missing");
        click_at(&mut app, &ctx, size, rect.center());
        let output = docker_frame(&mut app, &ctx, size, vec![]);
        assert!(egui::Popup::is_any_open(&ctx));
        click_at(
            &mut app,
            &ctx,
            size,
            text_position(&output, "Restart container"),
        );
        assert!(app.actions.contains(id));
        assert_eq!(app.actions.len(), 1);
    }
}

#[test]
fn long_container_and_inspect_values_stay_within_small_modal() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "inspect-light");
    let selected = app.selected_container.as_mut().unwrap();
    selected.name = "very-long-container-name-".repeat(20);
    let id = selected.id.clone();
    app.inspect.insert(id, Ok(serde_json::json!({"Id": "a".repeat(512), "Config": {"Image": "registry.example.com/".repeat(30), "Env": [format!("LONG_VALUE={}", "a".repeat(2048))]}})));
    let size = Vec2::new(760.0, 580.0);
    for _ in 0..4 {
        let _ = docker_frame(&mut app, &ctx, size, vec![]);
        let rect = ctx
            .memory(|m| m.area_rect(egui::Id::new("container_details_modal")))
            .unwrap();
        assert!(
            rect.width() <= size.x && rect.height() <= size.y,
            "Long values expand modal: {rect:?}"
        );
    }
}

#[test]
fn list_search_sort_and_empty_filter_reset_work() {
    let size = Vec2::new(1280.0, 820.0);
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "table");
    app.sort = "cpu".into();
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    assert!(text_position(&output, "database").y < text_position(&output, "web-proxy").y);
    app.query = "NGINX".into();
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    let _ = text_position(&output, "web-proxy");
    assert!(
        !output
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "database"))
    );
    app.query.clear();
    app.filter = "exited".into();
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    let _ = text_position(&output, "No matching containers");
    click_at(
        &mut app,
        &ctx,
        size,
        text_position(&output, "Reset filters"),
    );
    assert_eq!(app.filter, "all");
    assert!(app.query.is_empty());
}

#[test]
fn inspect_scroll_reaches_networks_without_moving_the_footer() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "inspect");
    let size = Vec2::new(760.0, 580.0);
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let footer = text_position(&output, "open shell");
    let _ = docker_frame(
        &mut app,
        &ctx,
        size,
        vec![
            egui::Event::PointerMoved(egui::pos2(400.0, 400.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -1800.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    for _ in 0..30 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let _ = text_position(&output, "172.17.0.2");
    assert!((text_position(&output, "open shell").y - footer.y).abs() < 1.0);
}

#[test]
fn log_tail_dropdown_selection_keeps_the_container_modal_open() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "logs");
    let size = Vec2::new(1280.0, 820.0);
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    click_at(&mut app, &ctx, size, text_position(&output, "500 lines"));
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    assert!(egui::Popup::is_any_open(&ctx));
    click_at(&mut app, &ctx, size, text_position(&output, "1000 lines"));
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.selected_container.is_some());
    let _ = text_position(&output, "1000 lines");
}

#[test]
fn docker_reference_grid_matches_the_supplied_logical_dimensions() {
    for scene in ["docker-reference", "docker-reference-light"] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, scene);
        let size = Vec2::new(1280.0, 800.0);
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        let card = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("grid-card", "7038eb8cfaa3"))))
            .unwrap();
        assert!((card.left() - 24.0).abs() < 0.5, "{card:?}");
        // Terminal-style cards: three 400px columns below the prompt header,
        // titled tiles and toolbar.
        assert!((card.top() - 351.0).abs() < 0.5, "{card:?}");
        assert!((card.width() - 400.0).abs() < 0.5, "{card:?}");
        assert!(
            (card.height() - super::docker::CARD_HEIGHT).abs() < 0.5,
            "{card:?}"
        );
        let _ = text_position(&output, "-- 1 of 1 container --");
        let _ = text_position(&output, "67.3 MiB");
    }
}

#[test]
fn docker_search_shortcut_and_memory_sort_preserve_filtering() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "table");
    let size = Vec2::new(1280.0, 800.0);
    for _ in 0..4 {
        let _ = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let _ = docker_frame(
        &mut app,
        &ctx,
        size,
        vec![egui::Event::Key {
            key: egui::Key::Slash,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(ctx.wants_keyboard_input());
    let output = docker_frame(
        &mut app,
        &ctx,
        size,
        vec![egui::Event::Text("POSTGRES".into())],
    );
    assert_eq!(app.query, "POSTGRES");
    let _ = text_position(&output, "database");
    let _ = text_position(&output, "-- 1 of 3 containers --");
    app.query.clear();
    app.sort = "memory".into();
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    assert!(text_position(&output, "database").y < text_position(&output, "api-service").y);
    assert!(text_position(&output, "api-service").y < text_position(&output, "web-proxy").y);
}

#[test]
fn reference_grid_actions_target_the_visible_container() {
    for action in ["logs", "inspect", "shell"] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "docker-reference");
        let size = Vec2::new(1280.0, 800.0);
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        click_at(&mut app, &ctx, size, text_position(&output, action));
        if action == "shell" {
            assert!(!app.docker_view);
            assert_eq!(
                app.terminals.last().unwrap().container.as_deref(),
                Some("7038eb8cfaa3")
            );
        } else {
            assert_eq!(app.selected_container.as_ref().unwrap().id, "7038eb8cfaa3");
            assert_eq!(app.inspect_tab, action == "inspect");
        }
    }
}

#[test]
fn docker_status_segments_filter_live_data_without_losing_counts() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "table");
    let mut containers = app.containers.as_ref().unwrap().as_ref().unwrap().to_vec();
    containers[1].state = "exited".into();
    containers[1].status = "Exited (0) 2 days ago".into();
    app.containers = Some(Ok(containers.into()));
    let size = Vec2::new(1280.0, 800.0);
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    click_at(&mut app, &ctx, size, text_position(&output, "exited 1"));
    assert_eq!(app.filter, "exited");
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    let _ = text_position(&output, "database");
    let _ = text_position(&output, "-- 1 of 3 containers --");
    click_at(&mut app, &ctx, size, text_position(&output, "all 3"));
    assert_eq!(app.filter, "all");
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    let _ = text_position(&output, "-- 3 of 3 containers --");
}

#[test]
fn shared_header_switches_views_and_themes_without_replacing_terminals() {
    for scene in ["workspace", "workspace-light"] {
        for size in [Vec2::new(1280.0, 800.0), Vec2::new(760.0, 580.0)] {
            let ctx = egui::Context::default();
            let mut app = Console::with_context(&ctx);
            app.qa_scene(&ctx, scene);
            // Keep the terminal viewport fixed while testing header navigation;
            // telemetry can legitimately resize VT100 columns across themes.
            app.sidebar = false;
            let mut output = docker_frame(&mut app, &ctx, size, vec![]);
            for _ in 0..3 {
                output = docker_frame(&mut app, &ctx, size, vec![]);
            }
            let snapshot = |app: &Console| {
                app.terminals
                    .iter()
                    .map(|t| {
                        (
                            t.id,
                            t.title.clone(),
                            t.container.clone(),
                            // Viewport resizing can change trailing cell padding.
                            t.selected_text()
                                .lines()
                                .map(str::trim_end)
                                .collect::<Vec<_>>()
                                .join("\n"),
                        )
                    })
                    .collect::<Vec<_>>()
            };
            let before = snapshot(&app);
            let active = app.active;
            let selected = |output: &egui::FullOutput, label: &str| {
                let pos = text_position(output, label);
                // Selected views are inverse-video blocks in the accent colour.
                let color = design::docker::Colors::new(ctx.style().visuals.dark_mode).blue;
                assert!(output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect.contains(pos) && r.fill == color)), "{label} is not highlighted");
            };
            selected(&output, "1:terminals(1)");
            let check_host_copy = |app: &mut Console, output: &egui::FullOutput| {
                let pos = text_position(output, &app.connection);
                let mut copied = false;
                for pressed in [true, false] {
                    let output = docker_frame(
                        app,
                        &ctx,
                        size,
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
                    copied |= output.platform_output.commands.iter().any(|command| matches!(command, egui::OutputCommand::CopyText(value) if value == &app.connection));
                }
                assert!(copied, "host copy failed at {size:?}");
            };
            check_host_copy(&mut app, &output);
            let labels = [
                "1:terminals(1)",
                "2:docker(3)",
                "appearance",
                "disconnect",
                "[ssh active]",
            ];
            let terminal_positions: Vec<_> = labels
                .iter()
                .map(|label| text_position(&output, label))
                .collect();
            let status = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text)
                        if text.galley.text().contains("docker: 3 containers") =>
                    {
                        Some((text.galley.text().to_owned(), text.pos))
                    }
                    _ => None,
                })
                .expect("shared footer status missing");
            click_at(&mut app, &ctx, size, text_position(&output, "2:docker(3)"));
            assert!(app.docker_view);
            let output = docker_frame(&mut app, &ctx, size, vec![]);
            selected(&output, "2:docker(3)");
            check_host_copy(&mut app, &output);
            for (label, expected) in labels.iter().zip(terminal_positions) {
                assert_eq!(
                    text_position(&output, label),
                    expected,
                    "{label} moved between views"
                );
            }
            assert_eq!(
                text_position(&output, &status.0),
                status.1
                    + output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if text.galley.text() == status.0 =>
                                Some(text.galley.size() / 2.0),
                            _ => None,
                        })
                        .unwrap()
            );
            click_at(
                &mut app,
                &ctx,
                size,
                text_position(&output, "1:terminals(1)"),
            );
            assert!(!app.docker_view);
            let output = docker_frame(&mut app, &ctx, size, vec![]);
            selected(&output, "1:terminals(1)");
            assert_eq!(snapshot(&app), before);
            assert_eq!(app.active, active);
            click_at(&mut app, &ctx, size, text_position(&output, "appearance"));
            let output = docker_frame(&mut app, &ctx, size, vec![]);
            assert!(egui::Popup::is_any_open(&ctx));
            let theme = if scene.ends_with("light") {
                "Dark"
            } else {
                "Light"
            };
            click_at(&mut app, &ctx, size, text_position(&output, theme));
            assert_eq!(ctx.style().visuals.dark_mode, theme == "Dark");
            assert!(!egui::Popup::is_any_open(&ctx));
            assert_eq!(snapshot(&app), before);
        }
    }
}

#[test]
fn logs_reference_modal_matches_the_supplied_dimensions() {
    for scene in ["logs-reference", "logs-reference-light"] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        // The supplied 2560×1600 image represents a 1280×800 Retina canvas.
        ctx.set_pixels_per_point(2.0);
        app.qa_scene(&ctx, scene);
        let size = Vec2::new(1280.0, 800.0);
        let mut output = docker_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = docker_frame(&mut app, &ctx, size, vec![]);
        }
        let rect = ctx
            .memory(|memory| memory.area_rect(egui::Id::new("container_details_modal")))
            .unwrap();
        assert!(
            (rect.left() - 70.0).abs() < 1.0 && (rect.top() - 48.0).abs() < 1.0,
            "{rect:?}"
        );
        assert!(
            (rect.width() - 1140.0).abs() < 1.0 && (rect.height() - 704.0).abs() < 1.0,
            "{rect:?}"
        );
        let controls = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("log-controls-rect")))
            .unwrap();
        assert!((controls.height() - 114.0).abs() < 1.0, "{controls:?}");
        let detail = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("json-detail-rect")))
            .unwrap();
        assert!(
            (detail.left() - 255.0).abs() < 2.0 && (detail.top() - 310.0).abs() < 2.0,
            "{detail:?}"
        );
        assert!((detail.height() - 316.0).abs() < 3.0, "{detail:?}");
        // Unfiltered totals appear on the level tab only.
        let _ = text_position(&output, "500 lines");
        assert!(!output.shapes.iter().any(
            |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains(" shown"))
        ));
        let _ = text_position(&output, "All time");
        let _ = text_position(&output, "JSON • 4 fields");
    }
}

#[test]
fn logs_modal_search_shortcut_stays_inside_the_modal() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "logs-reference");
    let size = Vec2::new(760.0, 580.0);
    for _ in 0..4 {
        let _ = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let _ = docker_frame(
        &mut app,
        &ctx,
        size,
        vec![egui::Event::Key {
            key: egui::Key::Slash,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(ctx.wants_keyboard_input());
    let _ = docker_frame(
        &mut app,
        &ctx,
        size,
        vec![egui::Event::Text("no-such-resource-field".into())],
    );
    let output = docker_frame(&mut app, &ctx, size, vec![]);
    let _ = text_position(&output, "> No matching log lines");
    assert!(
        app.query.is_empty(),
        "Modal search changed the Docker dashboard query"
    );
    assert!(app.selected_container.is_some());
}

#[test]
fn reference_modal_copies_complete_json_and_opens_the_selected_shell() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "logs-reference");
    let size = Vec2::new(1280.0, 800.0);
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let pos = text_position(&output, "Copy JSON");
    let mut copied = None;
    for pressed in [true, false] {
        output = docker_frame(
            &mut app,
            &ctx,
            size,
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
        for command in &output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                copied = Some(text.clone());
            }
        }
    }
    let json: serde_json::Value =
        serde_json::from_str(&copied.expect("Copy JSON did not write to the clipboard")).unwrap();
    assert_eq!(json["rssBytes"], 69910528);
    assert_eq!(json["streams"]["cachedBytes"], 31322603);
    assert_eq!(json.as_object().unwrap().len(), 4);
    click_at(&mut app, &ctx, size, text_position(&output, "open shell"));
    assert!(app.selected_container.is_none());
    assert_eq!(
        app.terminals.last().unwrap().container.as_deref(),
        Some("7038eb8cfaa3")
    );
}

fn login_frame(
    app: &mut Console,
    ctx: &egui::Context,
    size: Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.login(ctx),
    )
}
fn login_click(
    app: &mut Console,
    ctx: &egui::Context,
    size: Vec2,
    pos: egui::Pos2,
) -> egui::FullOutput {
    let mut output = login_frame(app, ctx, size, vec![]);
    for pressed in [true, false] {
        output = login_frame(
            app,
            ctx,
            size,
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
    output
}
#[test]
fn login_reference_geometry_matches_at_the_supplied_retina_scale() {
    for scene in ["login-reference", "login-reference-light"] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        ctx.set_pixels_per_point(2.0);
        app.qa_scene(&ctx, scene);
        let size = Vec2::new(1278.0, 689.0);
        for _ in 0..3 {
            let _ = login_frame(&mut app, &ctx, size, vec![]);
        }
        let rect = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-workbench")))
            .unwrap();
        assert_eq!(rect.size(), Vec2::new(880.0, 501.0));
        assert!(
            (rect.left() - 199.0).abs() < 0.1 && (rect.top() - 120.0).abs() < 0.1,
            "{rect:?}"
        );
        let host = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::new(("login-field", "connect_host")))
            })
            .unwrap();
        assert!(
            (host.left() - 593.83).abs() < 0.2 && (host.top() - 282.0).abs() < 0.2,
            "{host:?}"
        );
        assert_eq!(host.height(), 34.0);
        let connect = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-connect")))
            .unwrap();
        assert_eq!(connect.height(), 38.0);
        assert!((connect.bottom() - (rect.bottom() - 29.0)).abs() < 0.1);
    }
}
#[test]
fn credential_save_toggle_names_the_secret_and_follows_remember() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "key");
    let frame = |app: &mut Console| {
        let mut output = None;
        for _ in 0..3 {
            output = Some(ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1280.0, 820.0),
                    )),
                    ..Default::default()
                },
                |ctx| app.login(ctx),
            ));
        }
        output.unwrap()
    };
    let has = |output: &egui::FullOutput, label: &str| {
        output
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label))
    };
    app.form.remember = true;
    assert!(has(&frame(&mut app), "Save key"));
    app.form.key = false;
    assert!(has(&frame(&mut app), "Save password"));
    app.form.remember = false;
    let output = frame(&mut app);
    assert!(!has(&output, "Save password") && !has(&output, "Save"));
    assert!(has(&output, "Session credentials"));
}

#[test]
fn saved_host_cards_switch_authentication_and_new_host_clears_secrets() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "login-reference");
    let size = Vec2::new(1280.0, 800.0);
    let mut output = login_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = login_frame(&mut app, &ctx, size, vec![]);
    }
    let pos = text_position(&output, "prod-worker-01");
    let _ = login_click(&mut app, &ctx, size, pos);
    assert_eq!(app.form.host, "10.24.0.142");
    assert_eq!(app.form.port, "2222");
    assert!(app.form.key);
    assert!(app.form.credentials.password.is_empty());
    app.form.credentials.private_key = "synthetic-key".into();
    app.form.credentials.passphrase = "synthetic-passphrase".into();
    app.form.reveal = true;
    output = login_frame(&mut app, &ctx, size, vec![]);
    let _ = login_click(&mut app, &ctx, size, text_position(&output, "+ New host"));
    assert!(app.form.selected.is_empty() && app.form.host.is_empty());
    assert_eq!(app.form.port, "22");
    assert!(
        app.form.credentials.private_key.is_empty() && app.form.credentials.passphrase.is_empty()
    );
    assert!(!app.form.reveal && !app.form.key);
    assert!(matches!(app.phase, Phase::Idle));
}
#[test]
fn login_controls_preserve_values_and_fit_small_windows() {
    for scene in ["login-reference", "login-reference-light"] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, scene);
        let size = Vec2::new(760.0, 580.0);
        let mut output = login_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = login_frame(&mut app, &ctx, size, vec![]);
        }
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Private key"));
        assert!(app.form.key);
        assert_eq!(app.form.credentials.password, "preview-only");
        app.form.credentials.private_key = "key line\n".repeat(80);
        app.form.credentials.passphrase = "keep-me".into();
        output = login_frame(&mut app, &ctx, size, vec![]);
        let connect = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-connect")))
            .unwrap();
        assert!(
            connect.bottom() < size.y - 32.0 && connect.left() > 0.0 && connect.right() < size.x
        );
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Password"));
        assert!(!app.form.key);
        assert_eq!(app.form.credentials.passphrase, "keep-me");
        let form = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-form")))
            .unwrap();
        let _ = login_frame(
            &mut app,
            &ctx,
            size,
            vec![
                egui::Event::PointerMoved(egui::pos2(form.right() - 8.0, form.top() + 160.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -500.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        for _ in 0..5 {
            let _ = login_frame(&mut app, &ctx, size, vec![]);
        }
        output = login_frame(&mut app, &ctx, size, vec![]);
        let _ = login_click(
            &mut app,
            &ctx,
            size,
            text_position(&output, "Remember this host"),
        );
        assert!(!app.form.remember);
        let password = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::new(("login-field", "connect_password")))
            })
            .unwrap();
        let _ = login_click(
            &mut app,
            &ctx,
            size,
            egui::pos2(password.right() - 17.0, password.center().y),
        );
        assert!(app.form.reveal);
        assert_eq!(app.form.credentials.password, "preview-only");
        output = login_frame(&mut app, &ctx, size, vec![]);
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Appearance"));
        output = login_frame(&mut app, &ctx, size, vec![]);
        assert!(egui::Popup::is_any_open(&ctx));
        let popup = ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-appearance-popup")))
            .unwrap();
        assert!(popup.width() <= 181.0, "{popup:?}");
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Light"));
        assert_eq!(
            ctx.options(|options| options.theme_preference),
            egui::ThemePreference::Light
        );
        assert!(!egui::Popup::is_any_open(&ctx));
    }
}

#[test]
fn removing_a_saved_host_requires_confirmation() {
    // Never clicks Delete: removal writes the real credential store.
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "profiles");
    let size = Vec2::new(1280.0, 820.0);
    let frame = |app: &mut Console, events: Vec<egui::Event>| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| app.login(ctx),
        )
    };
    let click = |pos: egui::Pos2| {
        [true, false].map(|pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
    };
    let profiles = app.profiles.len();
    let mut output = frame(&mut app, vec![]);
    for _ in 0..2 {
        output = frame(&mut app, vec![]);
    }
    let remove = text_position(&output, "Remove");
    let _ = frame(&mut app, vec![egui::Event::PointerMoved(remove)]);
    let _ = frame(&mut app, click(remove).to_vec());
    assert!(app.form.confirm_remove);
    let output = frame(&mut app, vec![]);
    let _ = text_position(&output, "Delete");
    let cancel = text_position(&output, "Cancel");
    let _ = frame(&mut app, vec![egui::Event::PointerMoved(cancel)]);
    let _ = frame(&mut app, click(cancel).to_vec());
    assert!(!app.form.confirm_remove);
    app.form.confirm_remove = true;
    let _ = frame(
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(!app.form.confirm_remove);
    assert_eq!(app.profiles.len(), profiles);
}

#[test]
fn login_port_steps_command_copy_and_invalid_connect_work() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "login-reference");
    app.form.remember = false;
    let size = Vec2::new(1280.0, 800.0);
    for _ in 0..4 {
        let _ = login_frame(&mut app, &ctx, size, vec![]);
    }
    let port = ctx
        .data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("login-field", "connect_port"))))
        .unwrap();
    let _ = login_click(
        &mut app,
        &ctx,
        size,
        egui::pos2(port.right() - 16.0, port.top() + 10.0),
    );
    assert_eq!(app.form.port, "23");
    let _ = login_click(
        &mut app,
        &ctx,
        size,
        egui::pos2(port.right() - 16.0, port.top() + 24.0),
    );
    assert_eq!(app.form.port, "22");
    let form = ctx
        .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-form")))
        .unwrap();
    let output = login_click(
        &mut app,
        &ctx,
        size,
        egui::pos2(form.right() - 18.0, form.top() + 79.0),
    );
    let command = output
        .platform_output
        .commands
        .iter()
        .find_map(|command| {
            if let egui::OutputCommand::CopyText(text) = command {
                Some(text.as_str())
            } else {
                None
            }
        })
        .expect("SSH preview did not copy");
    assert_eq!(command, "ssh root@139.180.185.2 -p 22");
    assert!(!command.contains(&app.form.credentials.password));
    app.form.port = "0".into();
    let _ = login_frame(&mut app, &ctx, size, vec![]);
    let connect = ctx
        .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("login-connect")))
        .unwrap();
    let _ = login_click(&mut app, &ctx, size, connect.center());
    assert!(matches!(app.phase, Phase::Idle));
    assert!(app.backend.is_none());
}

#[test]
fn telemetry_sampler_reports_the_host_details_cadence() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "workspace-reference");
    let size = Vec2::new(1280.0, 820.0);
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..2 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let _ = text_position(
        &output,
        &format!("sampled every {}s", crate::ssh::HOST_DETAILS_SECS),
    );
}

#[test]
fn pending_host_data_becomes_live_or_stale_without_false_empty_values() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "telemetry-loading");
    let size = Vec2::new(1280.0, 800.0);
    let text = |output: &egui::FullOutput| {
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
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    let pending = text(&output);
    assert!(pending.contains("Collecting the first host snapshot"));
    assert!(pending.contains("Discovering listening sockets"));
    assert!(!pending.to_lowercase().contains("unavailable"));
    assert!(
        output
            .shapes
            .iter()
            .any(|s| matches!(s.shape, egui::Shape::Mesh(_)))
    );
    let (backend, _commands, events) = Backend::fixture(&app.runtime);
    app.backend = Some(backend);
    events
        .try_send(Event::Metrics(Ok(Metrics {
            cpu: 7.2,
            cpus: 2,
            hostname: "fixture-vm".into(),
            ..Default::default()
        })))
        .unwrap();
    events
        .try_send(Event::HostDetails(Ok(Box::new(HostDetails::default()))))
        .unwrap();
    app.events(&ctx);
    output = docker_frame(&mut app, &ctx, size, vec![]);
    let live = text(&output);
    assert!(live.contains("7.2%"));
    assert!(live.contains("No listening sockets reported"));
    assert!(!live.contains("Discovering listening sockets"));
    events
        .try_send(Event::Metrics(Err("fixture metrics failed".into())))
        .unwrap();
    app.events(&ctx);
    output = docker_frame(&mut app, &ctx, size, vec![]);
    assert!(text(&output).contains("● stale"));
    assert!(text(&output).contains("7.2%"));
    app.metrics = None;
    app.host_details = None;
    app.host_details_error = Some("fixture snapshot failed".into());
    output = docker_frame(&mut app, &ctx, size, vec![]);
    assert!(text(&output).contains("● unavailable"));
    assert!(!text(&output).contains("syncing"));
    assert!(
        !output
            .shapes
            .iter()
            .any(|s| matches!(s.shape, egui::Shape::Mesh(_)))
    );
}

#[test]
fn container_loading_retains_real_content_on_refresh_and_inspect_remains_dismissible() {
    let ctx = egui::Context::default();
    let mut app = Console::with_context(&ctx);
    app.qa_scene(&ctx, "docker");
    let containers = app.containers.take().unwrap().unwrap();
    let size = Vec2::new(1280.0, 800.0);
    let mut output = docker_frame(&mut app, &ctx, size, vec![]);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    text_position(&output, "Discovering containers");
    let (backend, _commands, events) = Backend::fixture(&app.runtime);
    app.backend = Some(backend);
    events
        .try_send(Event::Docker(Ok(containers.to_vec())))
        .unwrap();
    app.events(&ctx);
    app.docker_refreshing = true;
    output = docker_frame(&mut app, &ctx, size, vec![]);
    text_position(&output, "refreshing");
    text_position(&output, "api-service");
    assert!(!output.shapes.iter().any(
        |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Discovering containers")
    ));
    events
        .try_send(Event::Docker(Ok(containers.to_vec())))
        .unwrap();
    app.events(&ctx);
    assert!(!app.docker_refreshing);
    app.select_container(containers[0].clone(), true);
    for _ in 0..3 {
        output = docker_frame(&mut app, &ctx, size, vec![]);
    }
    text_position(&output, "Reading configuration");
    events
        .try_send(Event::Inspect(
            containers[0].id.clone(),
            Ok(serde_json::json!({"Id":containers[0].id,"Config":{"Image":"fixture-image"}})),
        ))
        .unwrap();
    app.events(&ctx);
    output = docker_frame(&mut app, &ctx, size, vec![]);
    let refresh = output
        .shapes
        .iter()
        .rev()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Refresh" => {
                Some(t.pos + t.galley.size() / 2.0)
            }
            _ => None,
        })
        .unwrap();
    click_at(&mut app, &ctx, size, refresh);
    assert!(app.inspecting.contains(&containers[0].id));
    assert!(app.inspect.get(&containers[0].id).unwrap().is_ok());
    output = docker_frame(&mut app, &ctx, size, vec![]);
    text_position(&output, "Refreshing");
    click_at(&mut app, &ctx, size, text_position(&output, "close"));
    assert!(app.selected_container.is_none());
}

#[test]
fn docker_errors_explain_the_cause_and_offer_recovery() {
    for (scene, title, fix) in [
        (
            "docker-error-missing",
            "Docker isn't installed on this host",
            None,
        ),
        (
            "docker-error-permission",
            "No permission to use Docker",
            Some("$ sudo usermod -aG docker $USER"),
        ),
        (
            "docker-error-daemon",
            "The Docker daemon isn't running",
            Some("$ sudo systemctl start docker"),
        ),
        ("docker-error-other", "Containers couldn't be loaded", None),
    ] {
        for size in [Vec2::new(1280.0, 820.0), Vec2::new(760.0, 580.0)] {
            let ctx = egui::Context::default();
            let mut app = Console::with_context(&ctx);
            app.qa_scene(&ctx, scene);
            let mut output = docker_frame(&mut app, &ctx, size, vec![]);
            for _ in 0..3 {
                output = docker_frame(&mut app, &ctx, size, vec![]);
            }
            let heading = text_position(&output, title);
            assert!(heading.x < size.x && heading.y < size.y, "{scene} {size:?}");
            if let Some(fix) = fix {
                text_position(&output, fix);
            }
            let retry = text_position(&output, "retry");
            assert!(retry.y < size.y - 28.0, "{scene} Retry hidden at {size:?}");
            click_at(&mut app, &ctx, size, retry);
            assert!(app.docker_refreshing, "{scene} Retry did not refresh");
            output = docker_frame(&mut app, &ctx, size, vec![]);
            click_at(
                &mut app,
                &ctx,
                size,
                text_position(&output, "open host shell"),
            );
            assert!(!app.docker_view, "{scene} did not open a host shell");
        }
    }
}

#[test]
fn private_key_is_masked_until_previewed() {
    let painted = |output: &egui::FullOutput, needle: &str| {
        output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text().contains(needle))
        })
    };
    for size in [Vec2::new(1280.0, 800.0), Vec2::new(760.0, 580.0)] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, "key-filled");
        let mut output = login_frame(&mut app, &ctx, size, vec![]);
        for _ in 0..3 {
            output = login_frame(&mut app, &ctx, size, vec![]);
        }
        assert!(!app.form.reveal_key);
        assert!(
            !painted(&output, "QA-FIXTURE"),
            "key painted while masked at {size:?}"
        );
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Show"));
        assert!(app.form.reveal_key);
        output = login_frame(&mut app, &ctx, size, vec![]);
        assert!(
            painted(&output, "QA-FIXTURE"),
            "key not previewed at {size:?}"
        );
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Hide"));
        assert!(!app.form.reveal_key);
        app.form.reveal_key = true;
        output = login_frame(&mut app, &ctx, size, vec![]);
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Password"));
        let _ = login_click(&mut app, &ctx, size, text_position(&output, "Private key"));
        assert!(
            !app.form.reveal_key,
            "switching authentication must re-mask the key"
        );
    }
}

#[test]
fn idle_frames_wake_only_for_timed_content() {
    // Was a fixed 100 ms (connected) / 500 ms (login) loop. Idle login has no
    // timed content; connected views wake by the next second for the clock.
    for (scene, at_most) in [
        ("login", None),
        ("docker", Some(Duration::from_secs(1))),
        ("workspace", Some(Duration::from_secs(1))),
    ] {
        let ctx = egui::Context::default();
        let mut app = Console::with_context(&ctx);
        app.qa_scene(&ctx, scene);
        let mut delay = Duration::ZERO;
        for _ in 0..4 {
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1280.0, 820.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    if app.phase == Phase::Connected {
                        app.workspace(ctx);
                    } else {
                        app.login(ctx);
                    }
                },
            );
            delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        }
        match at_most {
            Some(limit) => assert!(delay <= limit, "{scene} clock stalls: {delay:?}"),
            None => assert!(
                delay > Duration::from_secs(3600),
                "{scene} wakes after {delay:?}"
            ),
        }
    }
}
