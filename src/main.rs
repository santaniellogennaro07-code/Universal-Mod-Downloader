#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod app;
mod autostart;
mod config;
mod games;
mod i18n;
mod providers;
mod util;

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Universal Mod Downloader")
            .with_inner_size([1120.0, 740.0])
            .with_min_inner_size([760.0, 500.0]),
        vsync: true,
        hardware_acceleration: eframe::HardwareAcceleration::Preferred,
        ..Default::default()
    };
    eframe::run_native(
        "Universal Mod Downloader",
        opts,
        Box::new(|cc| Box::new(app::App::new(cc))),
    )
}
