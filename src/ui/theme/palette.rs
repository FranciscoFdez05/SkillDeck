use eframe::egui::Color32;

use crate::core::storage::config::ThemeChoice;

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
    let hash =
        name.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    COVERS[(hash >> 16) as usize % COVERS.len()]
}
