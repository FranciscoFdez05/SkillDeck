//! Diálogos de importar, exportar y ver los usos.

use eframe::egui::{self, Align, Label, Layout, RichText, ScrollArea, TextEdit, Ui};

use super::{DialogAction, DialogView, ImportForm, UsageDetail, levels};
use crate::core::claude::usage::Cost;
use crate::core::package::{Package, Risk, RiskKind};
use crate::core::skill::Skill;
use crate::ui::components::controls::ButtonStyle;
use crate::ui::i18n::{formatDateTime, measuredText, riskText, sizeText, tokensText, usageText, wholeNumber};
use crate::ui::theme::bold;

/// Un archivo de texto más largo se enseña recortado, y se avisa.
const MAX_SHOWN_CHARS: usize = 60_000;

impl DialogView<'_> {
    /// Alto para el contenido, de forma que los botones queden siempre a la vista.
    pub(super) fn scrollHeight(ui: &Ui, reserved: f32) -> f32 {
        (ui.ctx().content_rect().height() - reserved).max(90.0)
    }

    pub(super) fn import(&self, ui: &mut Ui, form: &mut ImportForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        let ImportForm { package, name, description, level, conflict, shown } = form;
        let replacing = conflict.as_ref() == Some(&(name.clone(), *level));
        self.title(ui, texts.importTitle);
        ui.label(texts.importSafe);
        let height = Self::scrollHeight(ui, if replacing { 400.0 } else { 345.0 });
        ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            // Margen para que la barra de desplazamiento no tape los tamaños.
            ui.set_max_width(ui.available_width() - 14.0);
            // Lo primero, para que en una ventana pequeña no haya que buscarlo.
            self.riskList(ui, &package.risks.iter().collect::<Vec<_>>());
            ui.separator();
            if package.invalidHeader {
                ui.label(RichText::new(texts.headerBroken).color(self.context.palette.danger));
            } else {
                self.descriptionField(ui, description);
                self.hint(ui, texts.headerAdded);
            }
            ui.separator();
            self.fileList(ui, package, shown);
        });
        ui.separator();
        let entered = self.nameField(ui, name);
        let options = levels(self.config);
        self.levelPicker(ui, &options, level);
        self.showError(ui);
        self.placeFooter(ui, texts.import, replacing, entered, !name.is_empty()).map(|confirmed| {
            if confirmed {
                let level = options[(*level).min(options.len() - 1)].clone();
                DialogAction::Import { level, replace: replacing }
            } else {
                DialogAction::Close
            }
        })
    }

    pub(super) fn riskList(&self, ui: &mut Ui, risks: &[&Risk]) {
        let texts = self.context.texts;
        self.fieldLabel(ui, texts.importWarnings);
        if risks.is_empty() {
            ui.label(texts.importNoWarnings);
        }
        for risk in risks {
            let severe = !matches!(risk.kind, RiskKind::Permission(_) | RiskKind::Script);
            let color = if severe { self.context.palette.danger } else { self.context.palette.text };
            let text = RichText::new(riskText(self.context.language, &risk.kind)).color(color);
            ui.add(Label::new(text).wrap());
            let place = match risk.line {
                Some(line) => format!("{} · {} {line}", risk.path, texts.line),
                None => risk.path.clone(),
            };
            self.hint(ui, &place);
        }
    }

    /// Todos los archivos, incluidos los que se quedan fuera. Al pulsar uno se
    /// ve su contenido.
    pub(super) fn fileList(&self, ui: &mut Ui, package: &Package, shown: &mut Option<usize>) {
        let texts = self.context.texts;
        self.fieldLabel(ui, &format!("{} ({})", texts.files, package.files.len()));
        self.hint(ui, texts.filesHelp);
        for (index, file) in package.files.iter().enumerate() {
            let selected = *shown == Some(index);
            if self.fileRow(ui, &file.path, file.contents.len() as u64, Some(selected)) {
                // Sin alternar: egui puede repetir el dibujo con la misma pulsación.
                *shown = Some(index);
            }
            if !selected {
                continue;
            }
            let Some(text) = file.text() else {
                ui.label(texts.binaryFile);
                continue;
            };
            let end = text.char_indices().nth(MAX_SHOWN_CHARS).map_or(text.len(), |(at, _)| at);
            let mut visible = &text[..end];
            ScrollArea::vertical().id_salt(("contents", index)).max_height(220.0).show(ui, |ui| {
                let edit = TextEdit::multiline(&mut visible).id_salt("contents").code_editor();
                ui.add(edit.desired_width(f32::INFINITY).desired_rows(1));
            });
            if end < text.len() {
                self.hint(ui, texts.cutFile);
            }
        }
        if !package.ignored.is_empty() {
            self.fieldLabel(ui, texts.ignoredFiles);
            for path in &package.ignored {
                self.hint(ui, path);
            }
        }
    }

    /// Ruta y tamaño. Con `selected`, la ruta se puede pulsar.
    fn fileRow(&self, ui: &mut Ui, path: &str, size: u64, selected: Option<bool>) -> bool {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.hint(ui, &sizeText(self.context.language, size));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| match selected {
                    Some(selected) => ui.selectable_label(selected, path).clicked(),
                    None => {
                        ui.add(Label::new(path).truncate());
                        false
                    }
                })
                .inner
            })
            .inner
        })
        .inner
    }

    pub(super) fn export(
        &self,
        ui: &mut Ui,
        skill: &Skill,
        files: &[(std::path::PathBuf, u64)],
    ) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.exportTitle);
        ui.label(RichText::new(&skill.name).font(bold(13.0)));
        ui.label(texts.exportWarning);
        self.fieldLabel(ui, &format!("{} ({})", texts.files, files.len()));
        let height = Self::scrollHeight(ui, 300.0).min(320.0);
        ScrollArea::vertical().max_height(height).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            for (path, size) in files {
                self.fileRow(ui, &path.to_string_lossy().replace('\\', "/"), *size, None);
            }
        });
        self.showError(ui);
        self.footer(ui, texts.exportStart, ButtonStyle::Primary, false, true).map(|confirmed| {
            if confirmed { DialogAction::Export { skill: skill.clone() } } else { DialogAction::Close }
        })
    }

    pub(super) fn usage(&self, ui: &mut Ui, skill: &Skill, detail: &UsageDetail) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, &format!("{}: {}", texts.usage, skill.name));
        match detail {
            UsageDetail::Loading => {
                ui.label(texts.usageLoading);
            }
            UsageDetail::Unknown => {
                ui.label(texts.usageUnknown);
            }
            UsageDetail::Known { uses, since } => {
                ui.label(usageText(self.context.language, uses.len(), *since));
                let cost = Cost::of(uses);
                match cost {
                    Some(cost) => self.costSummary(ui, cost, uses.len()),
                    None if !uses.is_empty() => self.hint(ui, texts.noTokenData),
                    None => {}
                }
                let reserved = if cost.is_some() { 440.0 } else { 300.0 };
                let height = Self::scrollHeight(ui, reserved).min(300.0);
                ScrollArea::vertical().max_height(height).show(ui, |ui| {
                    egui::Grid::new("uses").num_columns(3).spacing([24.0, 6.0]).show(ui, |ui| {
                        for used in uses {
                            ui.label(formatDateTime(self.context.language, used.time()));
                            self.hint(
                                ui,
                                if used.byClaude { texts.usedByClaude } else { texts.usedByCommand },
                            );
                            let tokens = used.tokens().map(|tokens| tokens.total());
                            ui.label(
                                tokens
                                    .map(|total| tokensText(self.context.language, total))
                                    .unwrap_or_default(),
                            );
                            ui.end_row();
                        }
                    });
                });
                self.hint(ui, texts.usageHelp);
            }
        }
        self.closeFooter(ui)
    }

    /// Total, media y desglose de los tokens.
    fn costSummary(&self, ui: &mut Ui, cost: Cost, uses: usize) {
        let texts = self.context.texts;
        let rows = [
            (texts.totalTokens, cost.tokens.total(), true),
            (texts.averageTokens, cost.average(), true),
            (texts.newInput, cost.tokens.input, false),
            (texts.cachedInput, cost.tokens.cached, false),
            (texts.writtenOutput, cost.tokens.output, false),
        ];
        egui::Grid::new("tokens").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
            for (label, count, main) in rows {
                let number = wholeNumber(self.context.language, count);
                if main {
                    ui.label(RichText::new(label).font(bold(13.0)));
                    ui.label(RichText::new(number).font(bold(13.0)));
                } else {
                    self.hint(ui, label);
                    self.hint(ui, &number);
                }
                ui.end_row();
            }
        });
        if cost.measured < uses {
            self.hint(ui, &measuredText(self.context.language, cost.measured, uses));
        }
        self.hint(ui, texts.tokensHelp);
        ui.separator();
    }
}
