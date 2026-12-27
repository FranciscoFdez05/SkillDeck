//! Barra de estado: avisos recientes o, si no hay, un resumen.

use std::time::{Duration, Instant};

use eframe::egui::{Frame, Label, Margin, Panel, RichText, Ui};

use super::SkillDeckApp;
use crate::core::error::CoreError;
use crate::core::storage::files::displayPath;
use crate::ui::i18n::{countText, errorText};
use crate::ui::theme;

pub(super) struct Notice {
    text: String,
    isError: bool,
    until: Instant,
}

impl SkillDeckApp {
    pub(super) fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some(Notice {
            text: text.into(),
            isError: false,
            until: Instant::now() + Duration::from_secs(5),
        });
    }

    pub(super) fn notifyError(&mut self, error: &CoreError) {
        self.notifyFailure(errorText(self.config.language, error));
    }

    pub(super) fn notifyFailure(&mut self, text: String) {
        self.notice = Some(Notice { text, isError: true, until: Instant::now() + Duration::from_secs(12) });
    }

    pub(super) fn drawStatus(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        self.notice.take_if(|notice| now >= notice.until);
        let palette = theme::palette(self.config.theme);
        let texts = self.texts();
        let text = match (&self.notice, &self.editor) {
            (Some(notice), _) => {
                ui.ctx().request_repaint_after(notice.until - now);
                let color = if notice.isError { palette.danger } else { palette.good };
                RichText::new(&notice.text).color(color)
            }
            (None, Some(editor)) => {
                RichText::new(displayPath(&editor.skill.file, self.home.as_ref())).color(palette.textMuted)
            }
            (None, None) if self.claude.is_some() => RichText::new(texts.claudeCode).color(palette.textMuted),
            (None, None) => {
                let order = self.config.sortOrder;
                let shown = self
                    .filters
                    .apply(&self.skills, &self.conflicts, &self.uses, &self.costs, &self.marks, order)
                    .len();
                RichText::new(countText(self.config.language, shown)).color(palette.textMuted)
            }
        };
        let frame = Frame::new().fill(palette.bar).inner_margin(Margin::symmetric(12, 1));
        Panel::bottom("status").frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                // Si no cabe, el texto completo sale al pasar el ratón.
                ui.add(Label::new(text).truncate());
            });
        });
    }
}
