//! Colores, fuentes y estilo general.

use eframe::egui::{self, Color32, CornerRadius, FontId, Shadow, Stroke, Visuals};

use crate::core::storage::config::ThemeChoice;

mod fonts;
mod palette;

pub use fonts::{bold, installFonts, regular};
pub use palette::{Palette, coverColor, palette};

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
