// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;

use app::AreaConverterApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("PI Area Converter")
            .with_app_id("pi-area-converter")
            .with_inner_size([452.0, 400.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(load_icon()),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "PI Area Converter",
        options,
        Box::new(|cc| Ok(Box::new(AreaConverterApp::new(cc)))),
    )
}

fn load_icon() -> eframe::egui::IconData {
    const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
    match image::load_from_memory(ICON_PNG) {
        Ok(image) => {
            let image = image.to_rgba8();
            let (width, height) = image.dimensions();
            eframe::egui::IconData {
                rgba: image.into_raw(),
                width,
                height,
            }
        }
        Err(_) => eframe::egui::IconData::default(),
    }
}
