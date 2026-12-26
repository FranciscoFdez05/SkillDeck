use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Símbolos de Windows; los usa `components::icons`.
pub fn iconFont(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Usa las fuentes de Windows; si faltan, quedan las que trae egui.
pub fn installFonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let folder = std::env::var_os("WINDIR").map(|root| std::path::PathBuf::from(root).join("Fonts"));
    let mut load = |name: &str, file: &str| {
        let bytes = folder.as_ref().and_then(|folder| std::fs::read(folder.join(file)).ok());
        bytes.map(|bytes| {
            fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            name.to_owned()
        })
    };
    let text = load("segoe", "segoeui.ttf");
    let semibold = load("segoeSemibold", "seguisb.ttf");
    let mono = load("consolas", "consola.ttf");

    // Windows 11 trae la primera; Windows 10, solo la segunda.
    let icons = load("fluentIcons", "SegoeIcons.ttf").or_else(|| load("mdl2Icons", "segmdl2.ttf"));

    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    if let Some(name) = text {
        proportional.insert(0, name);
    }
    let mut boldFamily = proportional.clone();
    let mut iconFamily = proportional.clone();
    if let Some(name) = semibold {
        boldFamily.insert(0, name);
    }
    if let Some(name) = mono {
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, name);
    }
    if let Some(name) = icons {
        iconFamily.insert(0, name);
    }
    fonts.families.insert(FontFamily::Name("icons".into()), iconFamily);
    fonts.families.insert(FontFamily::Name("bold".into()), boldFamily);
    ctx.set_fonts(fonts);
}
