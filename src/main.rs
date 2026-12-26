// Las variables del proyecto usan camelCase.
#![allow(non_snake_case)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui;
use skilldeck::ui::app::{Paths, SkillDeckApp, System};

/// Carpetas de Claude Code y de SkillDeck. Se pueden cambiar con
/// `--claude-dir` y `--data-dir`, por ejemplo para probar sin tocar las reales.
fn findPaths() -> Option<Paths> {
    let home = std::env::home_dir();
    let mut claudeDir = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|value| !value.is_empty()).map(PathBuf::from);
    let mut dataDir = std::env::var_os("LOCALAPPDATA").map(|root| PathBuf::from(root).join("SkillDeck"));
    let mut arguments = std::env::args_os().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--claude-dir") => claudeDir = Some(arguments.next()?.into()),
            Some("--data-dir") => dataDir = Some(arguments.next()?.into()),
            _ => {}
        }
    }
    Some(Paths { claudeDir: claudeDir.or_else(|| Some(home.as_ref()?.join(".claude")))?, dataDir: dataDir?, home })
}

fn showFatal(message: &str) {
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("SkillDeck").set_description(message).show();
}

fn main() {
    let Some(paths) = findPaths() else {
        showFatal("No se encuentra la carpeta del usuario.\nThe user folder could not be found.");
        return;
    };
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo-128.png")).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SkillDeck")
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
