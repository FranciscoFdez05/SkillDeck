//! Comparación a pantalla completa: propuesta de la IA o versión anterior.

use std::path::PathBuf;

use eframe::egui::{Label, RichText, ScrollArea, Ui};

use super::EditorAction;
use crate::core::diff::{self, Block};
use crate::core::storage::backup::Version;
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::components::diff_view;
use crate::ui::context::ViewContext;
use crate::ui::theme::bold;

pub enum Purpose {
    /// Cambios propuestos por Claude, con su resumen.
    Proposal { summary: String },
    /// Versión guardada y archivos auxiliares que también cambiarían.
    Version { version: Version, otherFiles: Vec<PathBuf> },
}

pub struct Comparison {
    pub blocks: Vec<Block>,
    pub purpose: Purpose,
}

impl Comparison {
    pub fn show(&mut self, ui: &mut Ui, context: &ViewContext<'_>, canRestore: bool) -> Option<EditorAction> {
        let ViewContext { palette, texts, .. } = *context;
        let mut action = None;
        let isProposal = matches!(self.purpose, Purpose::Proposal { .. });
        match &self.purpose {
            Purpose::Proposal { summary } => {
                ui.label(RichText::new(texts.proposalTitle).font(bold(17.0)));
                ui.add(Label::new(summary).wrap());
                ui.horizontal_wrapped(|ui| {
                    if button(ui, palette, texts.applySelected, ButtonStyle::Primary).clicked() {
                        action = Some(EditorAction::ApplyProposal);
                    }
                    if button(ui, palette, texts.selectAll, ButtonStyle::Outline).clicked() {
                        diff::setAll(&mut self.blocks, true);
                    }
                    if button(ui, palette, texts.selectNone, ButtonStyle::Outline).clicked() {
                        diff::setAll(&mut self.blocks, false);
                    }
                });
                ui.label(RichText::new(texts.proposalHelp).color(palette.textMuted));
            }
            Purpose::Version { otherFiles, .. } => {
                ui.label(RichText::new(texts.versionTitle).font(bold(17.0)));
                ui.label(RichText::new(texts.versionHelp).color(palette.textMuted));
                let differs = diff::hasChanges(&self.blocks) || !otherFiles.is_empty();
                if !differs {
                    ui.label(texts.sameVersion);
                } else if canRestore {
                    if button(ui, palette, texts.restore, ButtonStyle::Primary).clicked() {
                        action = Some(EditorAction::AskRestore);
                    }
                } else {
                    ui.label(texts.restoreNeedsSave);
                }
                if !otherFiles.is_empty() {
                    let names: Vec<String> =
                        otherFiles.iter().map(|path| path.display().to_string()).collect();
                    ui.add(Label::new(format!("{} {}", texts.otherFilesChange, names.join(", "))).wrap());
                }
            }
        }
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            diff_view::show(ui, context, &mut self.blocks, isProposal);
        });
        action
    }
}
