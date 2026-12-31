#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use skilldeck::core::update;
use skilldeck::ui::app::{SkillDeckApp, System};

mod cli;

fn showFatal(message: &str) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("SkillDeck")
        .set_description(message)
        .show();
}

fn main() {
    let Some(paths) = cli::findPaths() else {
        showFatal("No se encuentra la carpeta del usuario.\nThe user folder could not be found.");
        return;
    };
    update::cleanUp(&paths.dataDir);
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo-128.png")).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(concat!("SkillDeck ", env!("CARGO_PKG_VERSION")))
            .with_inner_size([1240.0, 860.0])
            .with_min_inner_size([620.0, 480.0])
            .with_icon(icon),
        ..Default::default()
    };
    let result = eframe::run_native(
        "SkillDeck",
        options,
        Box::new(move |context| Ok(Box::new(SkillDeckApp::new(&context.egui_ctx, paths, System::real())))),
    );
    if let Err(error) = result {
        showFatal(&format!("No se pudo abrir la ventana.\nThe window could not be opened.\n\n{error}"));
    }
}
