use std::sync::Arc;

use eframe::egui::epaint::text::{FontTweak, VariationCoords};
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};

/// Schibsted Grotesk, con licencia OFL (`assets/fonts/OFL.txt`).
const GROTESK: &[u8] = include_bytes!("../../../assets/fonts/SchibstedGrotesk.ttf");

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

fn grotesk(weight: f32) -> Arc<FontData> {
    let tweak = FontTweak { coords: VariationCoords::new([(b"wght", weight)]), ..FontTweak::default() };
    Arc::new(FontData::from_static(GROTESK).tweak(tweak))
}

/// Usa Schibsted Grotesk y deja las fuentes de Windows para los signos que no tenga.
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

    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    if let Some(name) = text {
        proportional.insert(0, name);
    }
    let mut boldFamily = proportional.clone();
    if let Some(name) = semibold {
        boldFamily.insert(0, name);
    }
    if let Some(name) = mono {
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, name);
    }
    fonts.font_data.insert("grotesk".to_owned(), grotesk(400.0));
    fonts.font_data.insert("groteskBold".to_owned(), grotesk(700.0));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "grotesk".to_owned());
    boldFamily.insert(0, "groteskBold".to_owned());
    fonts.families.insert(FontFamily::Name("bold".into()), boldFamily);
    ctx.set_fonts(fonts);
}
