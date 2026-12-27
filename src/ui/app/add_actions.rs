//! Añadir skills, etiquetas y favoritas.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use eframe::egui;

use super::SkillDeckApp;
use crate::core::error::{CoreError, CoreResult};
use crate::core::package;
use crate::core::skill::{Skill, draft};
use crate::core::workspace::Level;
use crate::ui::dialogs::{Dialog, ImportForm, TagsForm};
use crate::ui::i18n::errorText;
use crate::ui::views::editor::Editor;
use crate::ui::views::gallery::Filters;

impl SkillDeckApp {
    pub(super) fn createSkill(&mut self, level: &Level, replace: bool) {
        let Some(Dialog::Add(form)) = &self.dialog else { return };
        let fromTemplate = form.content.trim().is_empty();
        let text = if fromTemplate {
            Ok(form.template.text(self.config.language, &form.name, &form.description))
        } else {
            draft::complete(&form.content, &form.name, &form.description)
        };
        let result = text.and_then(|text| self.workspace.create(level, &form.name, &text, replace));
        if let Some(file) = self.finishAdding(result, replace, self.texts().created)
            // Una plantilla se abre directamente para escribir las instrucciones.
            && fromTemplate
            && let Some(skill) = self.skills.iter().find(|skill| skill.file == file)
        {
            self.editor = Editor::open(skill.clone()).ok();
        }
    }

    pub(super) fn importPackage(&mut self, level: &Level, replace: bool) {
        let Some(Dialog::Import(form)) = &self.dialog else { return };
        let result = self.workspace.import(&form.package, level, &form.name, &form.description, replace);
        self.finishAdding(result, replace, self.texts().imported);
    }

    /// Enseña la skill nueva o, si ya hay otra igual, deja la pregunta puesta.
    fn finishAdding(&mut self, result: CoreResult<PathBuf>, replace: bool, success: &str) -> Option<PathBuf> {
        if !replace && matches!(result, Err(CoreError::AlreadyExists(_))) {
            self.dialogError = None;
            match &mut self.dialog {
                Some(Dialog::Add(form)) => form.conflict = Some((form.name.clone(), form.level)),
                Some(Dialog::Import(form)) => form.conflict = Some((form.name.clone(), form.level)),
                _ => {}
            }
            return None;
        }
        let file = result.as_ref().ok().cloned();
        self.finish(result.map(|_| ()), success);
        if file.is_some() {
            // Con los filtros puestos, la nueva podría no verse.
            self.filters = Filters::default();
            self.selected.clone_from(&file);
            self.reveal = true;
        }
        file
    }

    pub(super) fn chooseImport(&mut self) {
        if let Some(path) = (self.system.pickSkill)() {
            self.openPackage(&path);
        }
    }

    /// Lee un archivo y enseña lo que contiene, sin copiar nada todavía.
    fn openPackage(&mut self, path: &Path) {
        match package::read(path) {
            Ok(package) => {
                let mut form = ImportForm {
                    name: package.name.clone(),
                    description: package.description.clone(),
                    package,
                    level: 0,
                    conflict: None,
                    shown: Some(0),
                };
                // Conserva lo que ya se había rellenado al añadirla.
                if let Some(Dialog::Add(add)) = &self.dialog {
                    form.level = add.level;
                    if !add.name.is_empty() {
                        form.name.clone_from(&add.name);
                    }
                }
                self.openDialog(Dialog::Import(form));
            }
            Err(error) => self.showProblem(errorText(self.config.language, &error)),
        }
    }

    fn showProblem(&mut self, text: String) {
        if self.dialog.is_some() {
            self.dialogError = Some(text);
        } else {
            self.notifyFailure(text);
        }
    }

    /// Archivos arrastrados a la ventana.
    pub(super) fn handleDrops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> =
            ctx.input(|input| input.raw.dropped_files.iter().map(|file| file.path().to_path_buf()).collect());
        // Con texto a medio escribir, el archivo lo sustituiría sin avisar.
        let accepts = self.editor.is_none()
            && self.claude.is_none()
            && match &self.dialog {
                None | Some(Dialog::Import(_)) => true,
                Some(Dialog::Add(form)) => form.upload || form.content.trim().is_empty(),
                _ => false,
            };
        match &dropped[..] {
            _ if !accepts => {}
            [] => {}
            [path] => self.openPackage(path),
            _ => self.showProblem(self.texts().oneFile.to_owned()),
        }
    }

    pub(super) fn assignMarks(&mut self) {
        self.marks = self.skills.iter().map(|skill| self.config.marks.of(&skill.id())).collect();
    }

    pub(super) fn toggleFavorite(&mut self, skill: &Skill) {
        self.config.marks.toggleFavorite(&skill.id());
        self.saveConfig();
        self.assignMarks();
    }

    pub(super) fn openTags(&mut self, skill: Skill, index: usize) {
        self.openDialog(Dialog::Tags(TagsForm {
            skill,
            selected: self.marks[index].tags.clone(),
            known: self.marks.iter().flat_map(|mark| mark.tags.clone()).collect(),
            input: String::new(),
        }));
    }

    pub(super) fn saveTags(&mut self, id: &str, tags: BTreeSet<String>) {
        self.config.marks.setTags(id, tags);
        self.dialog = None;
        self.notify(self.texts().tagsSaved);
        self.saveConfig();
        self.assignMarks();
    }

    /// Tras cambiar de nombre, mover o borrar, las marcas siguen a la skill. Se
    /// mira lo que hay en el disco porque la acción pudo quedarse a medias.
    pub(super) fn carryMarks(&mut self, old: &Skill, new: Option<&Skill>) {
        let exists = |id: &str| self.skills.iter().any(|skill| skill.id() == id);
        let (oldId, newId) = (old.id(), new.map(Skill::id));
        if exists(&oldId) || newId.as_deref().is_some_and(|id| !exists(id)) {
            return;
        }
        self.config.marks.carry(&oldId, newId.as_deref());
        self.saveConfig();
        self.assignMarks();
    }
}
