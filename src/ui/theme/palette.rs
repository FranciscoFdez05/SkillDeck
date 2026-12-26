use eframe::egui::Color32;

use crate::core::storage::config::ThemeChoice;

/// Grises neutros y un solo color de acento.
pub struct Palette {
    /// Fondo de la ventana y de los diálogos.
    pub background: Color32,
    /// Barra de menús, barra de herramientas y menús emergentes.
    pub bar: Color32,
    /// Franja del título de los diálogos.
    pub titleBar: Color32,
    pub button: Color32,
    /// Borde de grupos y separadores.
    pub line: Color32,
    /// Borde de botones y campos.
    pub outline: Color32,
    pub accent: Color32,
    /// Texto sobre el color de acento.
    pub accentText: Color32,
    /// Fondo de lo que está elegido o marcado.
    pub selection: Color32,
    /// Fondo al pasar el ratón.
    pub hover: Color32,
    /// Estrella de las favoritas.
    pub star: Color32,
    pub text: Color32,
    pub textMuted: Color32,
    pub field: Color32,
    pub danger: Color32,
    pub good: Color32,
}

const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xF4, 0xF5, 0xF7),
    bar: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    titleBar: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    button: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    line: Color32::from_rgb(0xE2, 0xE5, 0xE9),
    outline: Color32::from_rgb(0xC9, 0xCE, 0xD6),
    accent: Color32::from_rgb(0x1F, 0x5F, 0xBF),
    accentText: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    selection: Color32::from_rgb(0xDF, 0xEA, 0xF9),
    hover: Color32::from_rgb(0xF0, 0xF4, 0xF9),
    star: Color32::from_rgb(0xD9, 0x9A, 0x1C),
    text: Color32::from_rgb(0x1B, 0x1F, 0x26),
    textMuted: Color32::from_rgb(0x5F, 0x68, 0x75),
    field: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    danger: Color32::from_rgb(0xBC, 0x2F, 0x26),
    good: Color32::from_rgb(0x1E, 0x7A, 0x3C),
};

const DARK: Palette = Palette {
    background: Color32::from_rgb(0x1B, 0x1D, 0x21),
    bar: Color32::from_rgb(0x24, 0x27, 0x2C),
    titleBar: Color32::from_rgb(0x24, 0x27, 0x2C),
    button: Color32::from_rgb(0x2E, 0x32, 0x38),
    line: Color32::from_rgb(0x35, 0x3A, 0x41),
    outline: Color32::from_rgb(0x4C, 0x53, 0x5D),
    accent: Color32::from_rgb(0x7D, 0xB2, 0xF7),
    accentText: Color32::from_rgb(0x10, 0x19, 0x2A),
    selection: Color32::from_rgb(0x2B, 0x43, 0x64),
    hover: Color32::from_rgb(0x2D, 0x33, 0x3B),
    star: Color32::from_rgb(0xE5, 0xB0, 0x4A),
    text: Color32::from_rgb(0xEC, 0xEE, 0xF1),
    textMuted: Color32::from_rgb(0xA0, 0xA8, 0xB4),
    field: Color32::from_rgb(0x20, 0x23, 0x27),
    danger: Color32::from_rgb(0xFF, 0x97, 0x8D),
    good: Color32::from_rgb(0x7C, 0xCB, 0x92),
};

pub fn palette(theme: ThemeChoice) -> &'static Palette {
    match theme {
        ThemeChoice::Dark => &DARK,
        ThemeChoice::Light => &LIGHT,
    }
}
