mod app;
mod logs;
mod model;
mod ssh;
mod store;
mod terminal;
mod ui;

fn main() -> eframe::Result {
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Console — SSH & Docker")
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([760.0, 580.0])
        .with_app_id("com.kore.ssh-console");
    #[cfg(feature = "qa")]
    let viewport = if std::env::var_os("SSH_CONSOLE_QA_OUTPUT").is_some() {
        let viewport = if std::env::var("SSH_CONSOLE_QA_SIZE").as_deref() == Ok("small") {
            viewport.with_inner_size([760.0, 580.0])
        } else {
            viewport
        };
        viewport
            .with_window_level(eframe::egui::WindowLevel::AlwaysOnTop)
            .with_active(true)
    } else {
        viewport
    };
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Console",
        options,
        Box::new(|cc| Ok(Box::new(app::Console::new(cc)))),
    )
}
