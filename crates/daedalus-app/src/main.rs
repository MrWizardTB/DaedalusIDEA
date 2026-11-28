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
            .with_title(daedalus_core::edition::PRODUCT_NAME)
            .with_app_id(daedalus_core::edition::APP_ID)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        daedalus_core::edition::PRODUCT_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::DaedalusApp::new(cc)))),
    )
}
