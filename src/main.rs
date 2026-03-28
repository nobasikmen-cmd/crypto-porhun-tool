#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod crypto;
mod errors;
mod file_ops;

use eframe::egui;

fn main() -> eframe::Result<()> {
   
    let icon = load_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 700.0])
            .with_min_inner_size([450.0, 500.0])
            .with_title("🔐 Crypto Porhun Tool")
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Crypto Porhun Tool",
        options,
        Box::new(|cc| Ok(Box::new(app::CryptoApp::new(cc)))),
    )
}

fn load_icon() -> std::sync::Arc<egui::IconData> {
    let ico_bytes = include_bytes!("../icon.ico");

    let img = image::load_from_memory(ico_bytes)
        .expect("Не удалось загрузить icon.ico")
        .into_rgba8();

    let (width, height) = img.dimensions();

    std::sync::Arc::new(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}