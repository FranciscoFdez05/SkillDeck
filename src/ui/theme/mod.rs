//! Colores, fuentes y estilo general.

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Shadow, Stroke, SystemTheme, ViewportCommand, Visuals,
};

use crate::core::storage::config::ThemeChoice;

mod fonts;
mod palette;

pub use fonts::{bold, iconFont, installFonts, regular};
pub use palette::{Palette, palette};

/// Tamaño del texto normal.
pub const TEXT_SIZE: f32 = 13.0;

pub fn apply(ctx: &egui::Context, theme: ThemeChoice) {
    let palette = palette(theme);
    let isDark = theme == ThemeChoice::Dark;
    let mut visuals = if isDark { Visuals::dark() } else { Visuals::light() };
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.textMuted);
    visuals.panel_fill = palette.background;
    visuals.window_fill = palette.bar;
    visuals.window_stroke = Stroke::new(1.0, palette.outline);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.menu_corner_radius = CornerRadius::same(6);
    let shadow = Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(40) };
    visuals.window_shadow = shadow;
    visuals.popup_shadow = shadow;
    visuals.extreme_bg_color = palette.field;
    visuals.text_edit_bg_color = Some(palette.field);
    visuals.error_fg_color = palette.danger;
    visuals.hyperlink_color = palette.accent;
    visuals.selection.bg_fill = if isDark { palette.selection } else { Color32::from_rgb(0xB5, 0xD9, 0xF8) };
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    let widgets = &mut visuals.widgets;
    for state in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.corner_radius = CornerRadius::same(4);
        state.bg_fill = palette.button;
        state.weak_bg_fill = palette.button;
        state.fg_stroke = Stroke::new(1.0, palette.text);
        state.bg_stroke = Stroke::new(1.0, palette.outline);
        state.expansion = 0.0;
    }
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.line);
    for state in [&mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
        state.bg_fill = palette.hover;
        state.weak_bg_fill = palette.hover;
        state.bg_stroke = Stroke::new(1.0, palette.accent);
    }

    let (eguiTheme, systemTheme) = if isDark {
        (egui::Theme::Dark, SystemTheme::Dark)
    } else {
        (egui::Theme::Light, SystemTheme::Light)
    };
    ctx.set_theme(eguiTheme);
    ctx.set_visuals_of(eguiTheme, visuals);
    // La barra de título de Windows, a juego con la ventana.
    ctx.send_viewport_cmd(ViewportCommand::SetTheme(systemTheme));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(8.0, 3.0);
        style.spacing.interact_size.y = 26.0;
        style.spacing.menu_margin = egui::Margin::same(4);
        style.text_styles.insert(egui::TextStyle::Body, regular(TEXT_SIZE));
        style.text_styles.insert(egui::TextStyle::Button, regular(TEXT_SIZE));
        style.text_styles.insert(egui::TextStyle::Small, regular(12.0));
        style.text_styles.insert(egui::TextStyle::Heading, bold(16.0));
        style.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    });
}
