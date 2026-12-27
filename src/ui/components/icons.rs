//! Iconos de la fuente de símbolos de Windows, todos con el mismo trazo.

use eframe::egui::{Align2, Color32, Painter, Pos2};

use crate::ui::theme::iconFont;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Add,
    Import,
    Edit,
    View,
    Folder,
    Delete,
    Settings,
    Notes,
    Search,
    Star,
    StarFilled,
    Check,
}

impl Icon {
    /// Mismo código en Segoe Fluent Icons (Windows 11) y Segoe MDL2 Assets (Windows 10).
    fn glyph(self) -> char {
        match self {
            Icon::Add => '\u{E710}',
            Icon::Import => '\u{E8B5}',
            Icon::Edit => '\u{E70F}',
            Icon::View => '\u{E890}',
            Icon::Folder => '\u{E838}',
            Icon::Delete => '\u{E74D}',
            Icon::Settings => '\u{E713}',
            Icon::Notes => '\u{E70B}',
            Icon::Search => '\u{E721}',
            Icon::Star => '\u{E734}',
            Icon::StarFilled => '\u{E735}',
            Icon::Check => '\u{E73E}',
        }
    }
}

pub fn paint(painter: &Painter, center: Pos2, icon: Icon, size: f32, color: Color32) {
    painter.text(center, Align2::CENTER_CENTER, icon.glyph(), iconFont(size), color);
}
