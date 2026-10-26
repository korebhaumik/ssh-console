//! UI behavior and layout regression tests; no saved profiles or Keychain access.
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
        "split",
        "docker",
        "table",
        "logs",
        "inspect",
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
                    && let Some(rect) = ctx.memory(|m| m.area_rect(egui::Id::new("login_card")))
                {
                    assert!(
                        rect.height() <= h - 4.0,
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
            egui::Shape::Text(text) if text.galley.text() == "hostname or ip" => {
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
