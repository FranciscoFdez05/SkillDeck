//! Diálogos de la pantalla «Claude Code»: reglas y bloques propios.

use eframe::egui::{Button, Label, RichText, ScrollArea, TextEdit, Ui, vec2};

use super::{BlocksForm, DialogAction, DialogView, RuleForm};
use crate::core::claude::blocks::OwnBlock;
use crate::core::claude::rules::splitPatterns;
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::theme::bold;

const LIST_WIDTH: f32 = 170.0;

impl DialogView<'_> {
    /// Regla nueva o, sin ubicación, los archivos de la que está abierta.
    pub(super) fn rule(&self, ui: &mut Ui, form: &mut RuleForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        let isNew = form.level.is_some();
        self.title(ui, if isNew { texts.ruleTitle } else { texts.ruleFilesTitle });
        let mut entered = false;
        if let Some(level) = &form.level {
            ui.label(RichText::new(self.levelLabel(level)).font(bold(13.0)));
            entered = self.nameField(ui, &mut form.name);
        }
        let label = ui.label(texts.rulePatterns);
        let edit = TextEdit::multiline(&mut form.patterns)
            .id_salt("patterns")
            .hint_text("*.rs")
            .desired_rows(3)
            .desired_width(f32::INFINITY);
        ui.add(edit).labelled_by(label.id);
        self.hint(ui, texts.rulePatternsHelp);
        self.showError(ui);
        let confirm = if isNew { texts.create } else { texts.ruleApply };
        let ready = !isNew || !form.name.is_empty();
        self.footer(ui, confirm, ButtonStyle::Primary, entered, ready).map(|confirmed| {
            let patterns = splitPatterns(&form.patterns);
            match &form.level {
                _ if !confirmed => DialogAction::Close,
                Some(level) => {
                    DialogAction::CreateRule { level: level.clone(), name: form.name.clone(), patterns }
                }
                None => DialogAction::SetRuleFiles(patterns),
            }
        })
    }

    /// Lista de bloques a un lado y el elegido al otro.
    pub(super) fn blocks(&self, ui: &mut Ui, form: &mut BlocksForm) -> Option<DialogAction> {
        let (texts, palette) = (self.context.texts, self.context.palette);
        self.title(ui, texts.ownBlocks);
        self.hint(ui, texts.ownBlocksHelp);
        ui.add_space(4.0);
        let height = Self::scrollHeight(ui, 260.0).min(320.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(LIST_WIDTH);
                let list = ScrollArea::vertical().id_salt("blockList").max_height(height - 34.0);
                list.show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (index, block) in form.blocks.iter().enumerate() {
                        let title = if block.title.trim().is_empty() { texts.untitled } else { &block.title };
                        let row = Button::selectable(index == form.selected, title).truncate();
                        if ui.push_id(index, |ui| ui.add(row)).inner.clicked() {
                            form.selected = index;
                        }
                    }
                });
                if button(ui, palette, texts.newBlock, ButtonStyle::Outline).clicked() {
                    form.blocks.push(OwnBlock::default());
                    form.selected = form.blocks.len() - 1;
                }
            });
            ui.vertical(|ui| {
                let Some(block) = form.blocks.get_mut(form.selected) else { return };
                let label = ui.label(texts.blockTitle);
                let title = TextEdit::singleline(&mut block.title)
                    .id_salt(("blockTitle", form.selected))
                    .desired_width(f32::INFINITY);
                ui.add(title).labelled_by(label.id);
                let label = ui.label(texts.content);
                let textHeight = (height - 130.0).max(60.0);
                let area =
                    ScrollArea::vertical().id_salt(("blockArea", form.selected)).max_height(textHeight);
                area.show(ui, |ui| {
                    let text = TextEdit::multiline(&mut block.text)
                        .id_salt(("blockText", form.selected))
                        .desired_width(f32::INFINITY)
                        .min_size(vec2(0.0, textHeight));
                    ui.add(text).labelled_by(label.id);
                });
                if button(ui, palette, texts.remove, ButtonStyle::Danger).clicked() {
                    form.blocks.remove(form.selected);
                    form.selected = form.selected.min(form.blocks.len().saturating_sub(1));
                }
            });
        });
        let result = form.result();
        let repeated = |block: &OwnBlock| {
            result.iter().filter(|other| other.title.to_lowercase() == block.title.to_lowercase()).count() > 1
        };
        let ready = result.iter().all(|block| block.isComplete() && !repeated(block));
        if !ready {
            ui.add(Label::new(texts.blocksIncomplete).wrap());
        }
        self.showError(ui);
        let changed = result != self.config.blocks;
        self.footer(ui, texts.save, ButtonStyle::Primary, false, ready && changed)
            .map(|confirmed| if confirmed { DialogAction::SaveBlocks(result) } else { DialogAction::Close })
    }
}
