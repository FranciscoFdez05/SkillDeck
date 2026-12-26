//! Avisos breves en la parte inferior.

use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, Frame, Id, Margin, RichText};

use super::SkillDeckApp;
use crate::core::error::CoreError;
use crate::ui::i18n::errorText;
use crate::ui::theme;

pub(super) struct Toast {
    text: String,
    isError: bool,
    until: Instant,
}

impl SkillDeckApp {
    pub(super) fn notify(&mut self, text: impl Into<String>) {
        self.toast =
            Some(Toast { text: text.into(), isError: false, until: Instant::now() + Duration::from_secs(4) });
    }

    pub(super) fn notifyError(&mut self, error: &CoreError) {
        self.notifyFailure(errorText(self.config.language, error));
    }

    pub(super) fn notifyFailure(&mut self, text: String) {
        self.toast = Some(Toast { text, isError: true, until: Instant::now() + Duration::from_secs(9) });
    }

    pub(super) fn drawToast(&mut self, ctx: &egui::Context) {
        let Some(toast) = &self.toast else { return };
        let now = Instant::now();
        if now >= toast.until {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(toast.until - now);
        let palette = theme::palette(self.config.theme);
        let textColor = if toast.isError { Color32::from_rgb(0xFF, 0xB9, 0xBD) } else { Color32::WHITE };
        egui::Area::new(Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -22.0])
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(0x22, 0x10, 0x29))
                    .stroke(egui::Stroke::new(1.0, palette.outline))
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(18, 11))
                    .show(ui, |ui| {
                        ui.set_max_width(560.0);
                        ui.label(RichText::new(&toast.text).color(textColor));
                    });
            });
    }
}
