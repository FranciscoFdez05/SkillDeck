//! Barra de menús y menú de una skill.

use eframe::egui::{Button, MenuBar, RichText, Separator, Ui};

use super::{GalleryAction, GalleryView, SkillAction};
use crate::ui::components::controls::compactMenu;

impl GalleryView<'_> {
    pub(super) fn menuBar(&self, ui: &mut Ui, current: Option<usize>) -> Option<GalleryAction> {
        let texts = self.context.texts;
        let mut action = None;
        MenuBar::new().ui(ui, |ui| {
            let mut item = |ui: &mut Ui, label: &str, shortcut: &str, value: GalleryAction| {
                if ui.add(Button::new(label).shortcut_text(shortcut)).clicked() {
                    action = Some(value);
                    ui.close();
                }
            };
            ui.menu_button(texts.menuFile, |ui| {
                compactMenu(ui, 220.0);
                item(ui, texts.menuAdd, "Ctrl+N", GalleryAction::AddSkill);
                item(ui, texts.menuImport, "", GalleryAction::Import);
                separator(ui);
                item(ui, texts.menuBackup, "", GalleryAction::BackupAll);
                item(ui, texts.menuRestore, "", GalleryAction::RestoreBackup);
                separator(ui);
                item(ui, texts.quit, "", GalleryAction::Quit);
            });
            ui.menu_button(texts.menuSkill, |ui| {
                compactMenu(ui, 190.0);
                match current {
                    Some(index) => {
                        if let Some(chosen) = self.skillMenu(ui, index) {
                            action = Some(GalleryAction::Skill(index, chosen));
                        }
                    }
                    None => {
                        ui.label(texts.noResults);
                    }
                }
            });
            let mut item = |ui: &mut Ui, label: &str, shortcut: &str, value: GalleryAction| {
                if ui.add(Button::new(label).shortcut_text(shortcut)).clicked() {
                    action = Some(value);
                    ui.close();
                }
            };
            ui.menu_button(texts.menuTools, |ui| {
                compactMenu(ui, 220.0);
                item(ui, texts.refresh, "F5", GalleryAction::Refresh);
                item(ui, texts.menuCleanup, "", GalleryAction::Cleanup);
                item(ui, texts.menuTrial, "", GalleryAction::Trial);
                item(ui, texts.menuClaude, "", GalleryAction::Claude);
                item(ui, texts.menuNotes, "", GalleryAction::Notes);
                item(ui, texts.openBackups, "", GalleryAction::OpenBackups);
                separator(ui);
                item(ui, texts.menuSettings, "", GalleryAction::Settings);
            });
            ui.menu_button(texts.menuHelp, |ui| {
                compactMenu(ui, 160.0);
                item(ui, texts.menuUpdates, "", GalleryAction::CheckUpdates);
                item(ui, texts.menuLicenses, "", GalleryAction::Licenses);
                item(ui, texts.about, "", GalleryAction::About);
            });
        });
        action
    }

    /// Todo lo que se puede hacer con una skill. También sale con el botón derecho.
    pub(super) fn skillMenu(&self, ui: &mut Ui, index: usize) -> Option<SkillAction> {
        let texts = self.context.texts;
        let skill = &self.skills[index];
        let writable = !skill.isReadOnly();
        let owned = writable && !skill.linked;
        let hasFile = skill.hasFile();
        let mut action = None;
        let mut item = |ui: &mut Ui, enabled: bool, label: &str, value: SkillAction| {
            let mut text = RichText::new(label);
            if value == SkillAction::Delete {
                text = text.color(self.context.palette.danger);
            }
            if ui.add_enabled(enabled, Button::new(text)).clicked() {
                action = Some(value);
                ui.close();
            }
        };
        let favorite = self.marks[index].favorite;
        item(ui, hasFile, if writable { texts.menuEdit } else { texts.menuView }, SkillAction::Edit);
        item(ui, writable, texts.menuUpdate, SkillAction::Replace);
        item(ui, writable, texts.menuVersions, SkillAction::ShowVersions);
        item(ui, true, texts.copyCommand, SkillAction::CopyCommand);
        separator(ui);
        item(
            ui,
            true,
            if favorite { texts.removeFavorite } else { texts.addFavorite },
            SkillAction::Favorite,
        );
        item(ui, true, texts.editTags, SkillAction::Tags);
        item(ui, writable, if skill.enabled { texts.disable } else { texts.enable }, SkillAction::Toggle);
        separator(ui);
        item(ui, hasFile, texts.copyTo, SkillAction::Copy);
        item(ui, owned, texts.moveTo, SkillAction::Move);
        item(ui, writable, texts.duplicate, SkillAction::Duplicate);
        item(ui, owned, texts.rename, SkillAction::Rename);
        item(ui, hasFile, texts.exportTo, SkillAction::Export);
        separator(ui);
        item(ui, true, texts.usage, SkillAction::ShowUsage);
        item(ui, owned, texts.delete, SkillAction::Delete);
        action
    }
}

fn separator(ui: &mut Ui) {
    ui.add(Separator::default().spacing(5.0));
}
