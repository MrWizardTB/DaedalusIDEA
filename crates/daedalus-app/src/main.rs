//! daedalusIDEA desktop binary.

// Release builds on Windows: no console window behind the IDE.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod debug_adapter;
mod git_jobs;
mod language_server;
mod processes;
mod profiler;
mod shift_shift;
mod sysinfo;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("daedalusIDEA")
            .with_app_id("dev.daedalus.idea")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "daedalusIDEA",
        options,
        Box::new(|cc| Ok(Box::new(app::DaedalusApp::new(cc)))),
    )
}
