//! Shared dropdown presentation built on egui's popup, focus and accessibility behavior.
use super::*;

pub fn dropdown<R>(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    width: f32,
    selected_text: impl Into<egui::WidgetText>,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let compact = ui.spacing().interact_size.y <= 26.0;
    dropdown_themed(
        ui,
        id_salt,
        width,
        selected_text,
        DropdownTheme {
            palette: palette(ui),
            height: if compact { 28.0 } else { 34.0 },
            radius: if compact { 4 } else { 6 },
            icon_spacing: 10.0,
        },
        contents,
    )
}

pub(super) struct DropdownTheme {
    pub palette: Palette,
    pub height: f32,
    pub radius: u8,
    pub icon_spacing: f32,
}

pub(super) fn dropdown_themed<R>(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    width: f32,
    selected_text: impl Into<egui::WidgetText>,
    theme: DropdownTheme,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let p = theme.palette;
    let height = theme.height;
    let width = width.min(ui.available_width()).max(60.0);
    let menu_width = width.max(176.0).min(ui.ctx().content_rect().width() - 24.0) - 12.0;
    let id = egui::Id::new(id_salt);
    let selected_text = selected_text.into();
    let tooltip = selected_text.text().to_owned();
    let mut result = ui
        .push_id(id, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(width, height),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_size(Vec2::new(width, height));
                    ui.set_max_width(width);
                    let style = ui.style_mut();
                    style.spacing.button_padding = Vec2::new(10.0, 5.0);
                    style.spacing.interact_size.y = height;
                    style.spacing.icon_width = 12.0;
                    style.spacing.icon_spacing = theme.icon_spacing;
                    for (state, fill, border) in [
                        (&mut style.visuals.widgets.inactive, p.input, p.border),
                        (&mut style.visuals.widgets.hovered, p.raised, p.faint),
                        (&mut style.visuals.widgets.active, p.raised, p.blue),
                        (&mut style.visuals.widgets.open, p.input, p.blue),
                    ] {
                        state.bg_fill = fill;
                        state.weak_bg_fill = fill;
                        state.bg_stroke = Stroke::new(1.0_f32, border);
                        state.corner_radius = egui::CornerRadius::same(theme.radius);
                        state.expansion = 0.0;
                    }
                    egui::ComboBox::from_id_salt("selection")
                        .width(width)
                        .height(280.0)
                        .truncate()
                        .selected_text(selected_text)
                        .icon(|ui, rect, visuals, open| {
                            paint_icon(
                                ui.painter(),
                                if open {
                                    Icon::ChevronUp
                                } else {
                                    Icon::ChevronDown
                                },
                                rect.center(),
                                visuals.fg_stroke.color,
                                12.0,
                            );
                        })
                        .popup_style(egui::style::StyleModifier::new(|style| {
                            style.spacing.menu_margin = egui::Margin::same(6);
                            style.spacing.item_spacing = Vec2::new(0.0, 3.0);
                            style.spacing.interact_size.y = 30.0;
                            style.visuals.menu_corner_radius = egui::CornerRadius::same(8);
                            style.visuals.popup_shadow = egui::epaint::Shadow {
                                offset: [0, 4],
                                blur: 16,
                                spread: 0,
                                color: Color32::from_black_alpha(if style.visuals.dark_mode {
                                    80
                                } else {
                                    28
                                }),
                            };
                            style.spacing.scroll = egui::style::ScrollStyle {
                                bar_width: 6.0,
                                floating_width: 3.0,
                                foreground_color: true,
                                dormant_handle_opacity: 0.22,
                                active_handle_opacity: 0.4,
                                interact_handle_opacity: 0.65,
                                ..egui::style::ScrollStyle::thin()
                            };
                        }))
                        .show_ui(ui, |ui| {
                            ui.set_width(menu_width);
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                            contents(ui)
                        })
                },
            )
            .inner
        })
        .inner;
    if result.response.has_focus() {
        ui.painter().rect_stroke(
            result.response.rect,
            f32::from(theme.radius),
            Stroke::new(1.5_f32, p.blue),
            egui::StrokeKind::Inside,
        );
    }
    result.response = result.response.on_hover_text(tooltip);
    #[cfg(feature = "qa")]
    ui.data_mut(|d| d.insert_temp(id.with("qa-trigger"), result.response.rect));
    result
}

/// Full-width menu row with a stable text edge and an explicit selected checkmark.
pub fn dropdown_value<T: PartialEq>(
    ui: &mut egui::Ui,
    current: &mut T,
    value: T,
    label: impl Into<egui::WidgetText>,
) -> Response {
    let selected = *current == value;
    let label = label.into();
    let p = palette(ui);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let width = ui.available_width();
    let galley = label.clone().into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        (width - 36.0).max(20.0),
        font,
    );
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            label.text(),
        )
    });
    if ui.is_rect_visible(rect) {
        let fill = if selected {
            ACCENT.gamma_multiply(0.13)
        } else if response.hovered() || response.has_focus() {
            p.raised
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 4.0, fill);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                4.0,
                Stroke::new(1.0_f32, p.blue),
                egui::StrokeKind::Inside,
            );
        }
        ui.painter().galley(
            egui::pos2(rect.left() + 9.0, rect.center().y - galley.size().y / 2.0),
            galley,
            if selected { p.blue } else { p.text },
        );
        if selected {
            paint_icon(
                ui.painter(),
                Icon::Check,
                egui::pos2(rect.right() - 13.0, rect.center().y),
                p.blue,
                13.0,
            );
        }
    }
    if response.clicked() {
        if !selected {
            *current = value;
            response.mark_changed();
        }
        ui.close();
    }
    response
        .on_hover_text(label.text())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        ctx: &egui::Context,
        current: &mut String,
        enabled: bool,
        events: Vec<egui::Event>,
    ) -> Response {
        let mut trigger = None;
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(360.0, 240.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        trigger = Some(
                            dropdown(ui, "test-select", 160.0, current.clone(), |ui| {
                                for label in ["Alpha", "Beta"] {
                                    let response =
                                        dropdown_value(ui, current, label.to_owned(), label);
                                    ui.data_mut(|d| {
                                        d.insert_temp(
                                            egui::Id::new(("option", label)),
                                            (response.id, response.rect),
                                        )
                                    });
                                }
                            })
                            .response,
                        );
                    });
                });
            },
        );
        trigger.unwrap()
    }

    fn key(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn dropdown_supports_keyboard_open_tab_select_and_escape() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut current = "Alpha".to_owned();
        let trigger = run(&ctx, &mut current, true, vec![]);
        ctx.memory_mut(|m| m.request_focus(trigger.id));
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Enter, true)]);
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Enter, false)]);
        assert!(egui::Popup::is_any_open(&ctx));
        let option = |label| {
            ctx.data(|d| d.get_temp::<(egui::Id, egui::Rect)>(egui::Id::new(("option", label))))
                .unwrap()
        };
        let alpha_id = option("Alpha").0;
        ctx.memory_mut(|m| m.request_focus(alpha_id));
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Tab, true)]);
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Tab, false)]);
        assert_eq!(ctx.memory(|m| m.focused()), Some(option("Beta").0));
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Enter, true)]);
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Enter, false)]);
        assert_eq!(current, "Beta");
        assert!(!egui::Popup::is_any_open(&ctx));
        let trigger = run(&ctx, &mut current, true, vec![]);
        ctx.memory_mut(|m| m.request_focus(trigger.id));
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Space, true)]);
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Space, false)]);
        assert!(egui::Popup::is_any_open(&ctx));
        let _ = run(&ctx, &mut current, true, vec![key(egui::Key::Escape, true)]);
        assert!(!egui::Popup::is_any_open(&ctx));
    }

    #[test]
    fn long_trigger_stays_bounded_and_disabled_dropdown_cannot_open() {
        for theme in [egui::ThemePreference::Dark, egui::ThemePreference::Light] {
            let ctx = egui::Context::default();
            install(&ctx);
            ctx.set_theme(theme);
            let mut current = "Long saved profile label ".repeat(20);
            let trigger = run(&ctx, &mut current, true, vec![]);
            assert!(
                trigger.rect.width() <= 161.0,
                "Long label expanded trigger: {:?}",
                trigger.rect
            );
            let trigger = run(&ctx, &mut current, false, vec![]);
            assert!(!trigger.enabled());
            for pressed in [true, false] {
                let _ = run(
                    &ctx,
                    &mut current,
                    false,
                    vec![
                        egui::Event::PointerMoved(trigger.rect.center()),
                        egui::Event::PointerButton {
                            pos: trigger.rect.center(),
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert!(!egui::Popup::is_any_open(&ctx));
        }
    }
}
