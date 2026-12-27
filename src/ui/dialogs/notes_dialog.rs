//! `CLAUDE.md` y memoria automática de cada proyecto.

use eframe::egui::{
    Align, Button, CornerRadius, Frame, Label, Layout, Margin, RichText, ScrollArea, Stroke, Ui, vec2,
};

use super::{DialogAction, DialogView, NotesForm, NotesTab};
use crate::core::claude::notes::{Place, ProjectNotes};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{ButtonStyle, button, tab};
use crate::ui::components::source_text;
use crate::ui::i18n::formatDateTime;
use crate::ui::theme::bold;

const LIST_WIDTH: f32 = 200.0;

impl DialogView<'_> {
    pub(super) fn notes(&self, ui: &mut Ui, form: &mut NotesForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.notes);
        ui.label(texts.notesHelp);
        ui.horizontal_wrapped(|ui| {
            for (value, label) in
                [(NotesTab::Instructions, "/init · CLAUDE.md"), (NotesTab::Memory, "/memory · MEMORY.md")]
            {
                let count = form.projects.iter().filter(|project| value.includes(project)).count();
                let label = format!("{label} ({count})");
                if tab(ui, self.context.palette, &label, form.tab == value).clicked() && form.tab != value {
                    (form.tab, form.note) = (value, 0);
                }
            }
        });
        let visible: Vec<usize> =
            (0..form.projects.len()).filter(|&index| form.tab.includes(&form.projects[index])).collect();
        let Some(&first) = visible.first() else {
            let empty = match form.tab {
                NotesTab::Instructions => texts.noInstructions,
                NotesTab::Memory => texts.noMemory,
            };
            ui.add_space(8.0);
            ui.add(Label::new(empty).wrap());
            return self.closeFooter(ui);
        };
        if !visible.contains(&form.project) {
            (form.project, form.note) = (first, 0);
        }
        let size = vec2(ui.available_width(), Self::scrollHeight(ui, 230.0));
        let action = ui
            .allocate_ui_with_layout(size, Layout::left_to_right(Align::Min), |ui| {
                ui.allocate_ui_with_layout(vec2(LIST_WIDTH, size.y), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_size(vec2(LIST_WIDTH, size.y));
                    self.projectList(ui, form, &visible);
                });
                let rest = vec2(ui.available_width(), size.y);
                ui.allocate_ui_with_layout(rest, Layout::top_down(Align::Min), |ui| {
                    self.noteContent(ui, form)
                })
                .inner
            })
            .inner;
        self.closeFooter(ui).or(action)
    }

    /// Proyectos y, debajo del elegido, sus archivos.
    fn projectList(&self, ui: &mut Ui, form: &mut NotesForm, visible: &[usize]) {
        ScrollArea::vertical().id_salt("projects").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for &index in visible {
                let project = &form.projects[index];
                let chosen = index == form.project;
                let path = match &project.place {
                    Place::Project(root) => displayPath(root, self.context.home),
                    Place::Personal | Place::Unknown(_) => self.placeLabel(project),
                };
                let name = RichText::new(self.placeLabel(project)).font(bold(13.0));
                let row = ui.push_id(index, |ui| ui.add(Button::selectable(false, name).truncate())).inner;
                if row.on_hover_text(path).clicked() && !chosen {
                    (form.project, form.note) = (index, 0);
                }
                if !chosen {
                    continue;
                }
                let notes = form.tab.notesOf(project);
                ui.indent(("files", index), |ui| {
                    for (position, note) in notes.iter().enumerate() {
                        let name = note.path.file_name().unwrap_or_default().to_string_lossy();
                        // Un proyecto puede tener otro CLAUDE.md dentro de `.claude`.
                        let inner = form.tab == NotesTab::Instructions
                            && project.place != Place::Personal
                            && note.path.parent().is_some_and(|folder| folder.ends_with(".claude"));
                        let name = if inner { format!(".claude/{name}") } else { name.into_owned() };
                        let selected = position == form.note;
                        let row = ui.push_id(position, |ui| {
                            ui.add(Button::selectable(selected, name.as_str()).truncate())
                        });
                        if row.inner.on_hover_text(&name).clicked() {
                            form.note = position;
                        }
                    }
                });
            }
        });
    }

    fn placeLabel(&self, project: &ProjectNotes) -> String {
        match &project.place {
            Place::Personal => self.context.texts.personal.to_owned(),
            Place::Project(root) => {
                root.file_name().unwrap_or(root.as_os_str()).to_string_lossy().into_owned()
            }
            Place::Unknown(name) => name.clone(),
        }
    }

    fn noteContent(&self, ui: &mut Ui, form: &NotesForm) -> Option<DialogAction> {
        let (texts, palette) = (self.context.texts, self.context.palette);
        let project = &form.projects[form.project];
        let lastInit = project.lastInit.filter(|_| form.tab == NotesTab::Instructions);
        let lastInit =
            lastInit.map(|at| format!("{}: {}", texts.lastInit, formatDateTime(self.context.language, at)));
        let Some(note) = form.tab.notesOf(project).get(form.note) else {
            ui.add(Label::new(texts.initWithoutFile).wrap());
            if let Some(lastInit) = lastInit {
                self.hint(ui, &lastInit);
            }
            return None;
        };
        let muted = |text: String| Label::new(RichText::new(text).color(palette.textMuted)).truncate();
        let mut action = None;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, palette, texts.openFolder, ButtonStyle::Outline).clicked() {
                    action = note.path.parent().map(|folder| DialogAction::OpenFolder(folder.to_path_buf()));
                }
                if button(ui, palette, texts.edit, ButtonStyle::Outline).clicked() {
                    action = Some(DialogAction::EditNote(note.path.clone()));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(muted(displayPath(&note.path, self.context.home)));
                });
            });
        });
        let modified = note
            .modified
            .map(|at| format!("{}: {}", texts.modified, formatDateTime(self.context.language, at)));
        let dates: Vec<String> = modified.into_iter().chain(lastInit).collect();
        ui.add(muted(dates.join(" · ")));
        let field = Frame::new()
            .fill(palette.field)
            .stroke(Stroke::new(1.0, palette.line))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10));
        field.show(ui, |ui| {
            let area = ScrollArea::vertical().id_salt(("note", &note.path)).auto_shrink([false, false]);
            area.show(ui, |ui| {
                let width = ui.available_width() - 10.0;
                ui.label(source_text::job(&note.lines, palette, width));
            });
        });
        action
    }
}
