use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, Visuals};

use crate::core::config::ThemeChoice;

pub struct Palette {
    pub background: Color32,
    pub card: Color32,
    pub cardBorder: Color32,
    pub cardBorderActive: Color32,
    pub text: Color32,
    pub textMuted: Color32,
    pub tag: Color32,
    pub primary: Color32,
    pub primaryText: Color32,
    pub outline: Color32,
    pub field: Color32,
    pub danger: Color32,
}

const DARK: Palette = Palette {
    background: Color32::from_rgb(0x43, 0x20, 0x4D),
    card: Color32::from_rgb(0x57, 0x35, 0x5F),
    cardBorder: Color32::from_rgb(0x6E, 0x4D, 0x76),
    cardBorderActive: Color32::WHITE,
    text: Color32::from_rgb(0xFB, 0xF7, 0xFC),
    textMuted: Color32::from_rgb(0xC4, 0xB2, 0xCA),
    tag: Color32::from_rgb(0x6F, 0x50, 0x77),
    primary: Color32::WHITE,
    primaryText: Color32::from_rgb(0x20, 0x14, 0x26),
    outline: Color32::from_rgb(0x9C, 0x83, 0xA3),
    field: Color32::from_rgb(0x34, 0x17, 0x3D),
    danger: Color32::from_rgb(0xFF, 0xA3, 0xA8),
};

const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xF3, 0xEC, 0xF6),
    card: Color32::WHITE,
    cardBorder: Color32::from_rgb(0xDB, 0xCD, 0xE1),
    cardBorderActive: Color32::from_rgb(0x5A, 0x2B, 0x7C),
    text: Color32::from_rgb(0x2A, 0x18, 0x32),
    textMuted: Color32::from_rgb(0x6C, 0x59, 0x74),
    tag: Color32::from_rgb(0xEC, 0xE1, 0xF1),
    primary: Color32::from_rgb(0x4F, 0x24, 0x6E),
    primaryText: Color32::WHITE,
    outline: Color32::from_rgb(0x9A, 0x86, 0xA4),
    field: Color32::WHITE,
    danger: Color32::from_rgb(0xB0, 0x1E, 0x35),
};

/// Colores vivos de la parte superior de las tarjetas.
const COVERS: [Color32; 5] = [
    Color32::from_rgb(0x2E, 0x6E, 0xDB),
    Color32::from_rgb(0x4A, 0x3E, 0xD6),
    Color32::from_rgb(0x74, 0x3C, 0xD2),
    Color32::from_rgb(0x1C, 0x7C, 0xC0),
    Color32::from_rgb(0x5B, 0x55, 0xE3),
];

pub fn palette(theme: ThemeChoice) -> &'static Palette {
    match theme {
        ThemeChoice::Dark => &DARK,
        ThemeChoice::Light => &LIGHT,
    }
}

/// Color fijo para cada nombre.
pub fn coverColor(name: &str) -> Color32 {
    let hash = name.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    COVERS[(hash >> 16) as usize % COVERS.len()]
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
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
    fonts.families.insert(FontFamily::Name("bold".into()), boldFamily);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, theme: ThemeChoice) {
    let palette = palette(theme);
    let isDark = theme == ThemeChoice::Dark;
    let mut visuals = if isDark { Visuals::dark() } else { Visuals::light() };
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.textMuted);
    visuals.panel_fill = palette.background;
    visuals.window_fill = palette.card;
    visuals.window_stroke = Stroke::new(1.0, palette.cardBorder);
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.menu_corner_radius = CornerRadius::same(10);
    let shadow = Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(90) };
    visuals.window_shadow = shadow;
    visuals.popup_shadow = shadow;
    visuals.extreme_bg_color = palette.field;
    visuals.text_edit_bg_color = Some(palette.field);
    visuals.error_fg_color = palette.danger;
    visuals.hyperlink_color = palette.text;
    visuals.selection.bg_fill =
        if isDark { Color32::from_rgb(0x4A, 0x3E, 0xD6) } else { Color32::from_rgb(0xCF, 0xC6, 0xFA) };
    visuals.selection.stroke = Stroke::new(1.0, palette.cardBorderActive);
    let widgets = &mut visuals.widgets;
    for state in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.corner_radius = CornerRadius::same(8);
        state.bg_fill = palette.tag;
        state.weak_bg_fill = palette.tag;
        state.fg_stroke = Stroke::new(1.0, palette.text);
        state.bg_stroke = Stroke::new(1.0, palette.cardBorder);
        state.expansion = 0.0;
    }
    widgets.hovered.bg_stroke = Stroke::new(1.0, palette.outline);
    widgets.active.bg_stroke = Stroke::new(1.0, palette.cardBorderActive);

    ctx.set_theme(if isDark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.set_visuals_of(if isDark { egui::Theme::Dark } else { egui::Theme::Light }, visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        style.text_styles.insert(egui::TextStyle::Body, regular(15.0));
        style.text_styles.insert(egui::TextStyle::Button, regular(15.0));
        style.text_styles.insert(egui::TextStyle::Small, regular(13.0));
        style.text_styles.insert(egui::TextStyle::Heading, bold(21.0));
        style.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(14.0));
    });
}
