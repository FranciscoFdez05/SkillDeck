//! Lista de archivos y editor de texto.

use std::path::PathBuf;

use eframe::egui::{
    self, Align, Button, FontId, Frame, Label, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui,
    UiBuilder, WidgetInfo, vec2,
};

use super::{ClaudeAction, ClaudePanel, OpenDocument, Section, Target};
use crate::core::claude::agents::{self, AgentIssue};
use crate::core::claude::blocks::{Block, OwnBlock};
use crate::core::claude::documents::{DocumentKind, MAX_LINES};
use crate::core::claude::notes::Place;
use crate::core::claude::rules::{Scope, scopeOf};
use crate::core::storage::files::displayPath;
use crate::core::workspace::Level;
use crate::ui::components::controls::{ButtonStyle, button, compactMenu, strongFont};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{agentIssueText, formatDateTime, linesText};

/// Con menos ancho, la lista va encima del texto.
const SIDE_BY_SIDE_FROM: f32 = 760.0;
const LIST_WIDTH: f32 = 230.0;
const MAX_VERSIONS: usize = 15;

impl ClaudePanel {
    pub(super) fn documents(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        blocks: &[OwnBlock],
    ) -> Option<ClaudeAction> {
        let texts = context.texts;
        let (help, empty) = match self.section {
            Section::Memory => (texts.memoryHelp, texts.noMemory),
            Section::Agents => (texts.agentsHelp, texts.noAgents),
            _ => (texts.instructionsHelp, texts.chooseDocument),
        };
        let repeated = self.repeatedAgent();
        ui.add(Label::new(RichText::new(help).color(context.palette.textMuted)).wrap());
        ui.add_space(4.0);
        let area = ui.available_rect_before_wrap();
        let (list, content) = if area.width() >= SIDE_BY_SIDE_FROM {
            let (list, rest) = area.split_left_right_at_x(area.left() + LIST_WIDTH);
            (list, rest.with_min_x(rest.left() + 10.0))
        } else {
            let (list, rest) = area.split_top_bottom_at_y(area.top() + area.height() * 0.3);
            (list, rest.with_min_y(rest.top() + 8.0))
        };
        let layout = Layout::top_down(Align::Min);
        let chosen = ui
            .scope_builder(UiBuilder::new().id_salt("files").max_rect(list).layout(layout), |ui| {
                self.fileList(ui, context)
            })
            .inner;
        let edited = ui
            .scope_builder(UiBuilder::new().id_salt("text").max_rect(content).layout(layout), |ui| {
                match &mut self.open {
                    Some(open) => open.show(ui, context, blocks, repeated),
                    None => {
                        ui.add(Label::new(empty).wrap());
                        None
                    }
                }
            })
            .inner;
        chosen.or(edited)
    }

    /// Otro archivo del mismo sitio que declara el nombre del que está abierto.
    fn repeatedAgent(&self) -> Option<PathBuf> {
        let path = &self.open.as_ref()?.document.path;
        let nameOf = |path: &PathBuf| {
            self.agentNames.iter().find(|(other, _)| other == path).map(|(_, name)| name.as_str())
        };
        let name = nameOf(path)?;
        let group = self.agents.iter().find(|group| group.documents.iter().any(|file| file.path == *path))?;
        let others = group.documents.iter().filter(|file| file.path != *path);
        others.map(|file| &file.path).find(|other| nameOf(other) == Some(name)).cloned()
    }

    fn fileList(&self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, home, .. } = *context;
        let current = self.open.as_ref().map(|open| &open.document.path);
        let mut action = None;
        ScrollArea::vertical().id_salt("fileList").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 12.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (index, group) in self.groups().iter().enumerate() {
                let (label, path) = match &group.place {
                    Place::Personal => (texts.personalAll.to_owned(), None),
                    Place::Project(root) => {
                        let name = root.file_name().unwrap_or(root.as_os_str());
                        (name.to_string_lossy().into_owned(), Some(displayPath(root, home)))
                    }
                    Place::Unknown(name) => (name.clone(), None),
                };
                if index > 0 {
                    ui.add_space(8.0);
                }
                let title = ui.add(Label::new(RichText::new(&label).font(strongFont())).truncate());
                if let Some(path) = path {
                    title.on_hover_text(path);
                }
                for document in &group.documents {
                    let mut name = RichText::new(&document.name);
                    if !document.exists {
                        name = RichText::new(format!("{} ({})", document.name, texts.notCreated))
                            .color(palette.textMuted);
                    }
                    let selected = current == Some(&document.path);
                    let row = ui.push_id(&document.path, |ui| {
                        // A todo el ancho, con el nombre a la izquierda.
                        ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                            ui.add(Button::selectable(selected, name).truncate())
                        })
                        .inner
                    });
                    if row.inner.clicked() && !selected {
                        action = Some(ClaudeAction::Go(Target::Document(document.path.clone())));
                    }
                }
                let level = match &group.place {
                    Place::Personal => Some(Level::Personal),
                    Place::Project(root) => Some(Level::Project(root.clone())),
                    Place::Unknown(_) => None,
                };
                if self.section != Section::Memory
                    && let Some(level) = level
                {
                    let (label, help, target) = if self.section == Section::Agents {
                        (texts.newAgent, texts.newAgentHelp, Target::NewAgent(level))
                    } else {
                        (texts.newRule, texts.newRuleHelp, Target::NewRule(level))
                    };
                    let link = RichText::new(label).color(palette.accent);
                    let row = ui.push_id(("newRule", index), |ui| {
                        ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                            ui.add(Button::selectable(false, link).truncate())
                        })
                        .inner
                    });
                    if row.inner.on_hover_text(help).clicked() {
                        action = Some(ClaudeAction::Go(target));
                    }
                }
            }
            if self.section != Section::Memory {
                ui.add_space(10.0);
                if button(ui, palette, texts.addProject, ButtonStyle::Outline).clicked() {
                    action = Some(ClaudeAction::AddProject);
                }
            }
        });
        action
    }
}

impl OpenDocument {
    fn selected(&self) -> String {
        self.text.chars().skip(self.selection.start).take(self.selection.len()).collect()
    }

    /// Bloques de ejemplo, los del usuario y cómo crear más.
    fn blockMenu(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        blocks: &[OwnBlock],
    ) -> Option<ClaudeAction> {
        let ViewContext { texts, language, .. } = *context;
        let mut action = None;
        compactMenu(ui, 220.0);
        for block in Block::ALL {
            let missing = !block.isIn(&self.text, language);
            if ui.add_enabled(missing, Button::new(block.title(language))).clicked() {
                self.text = block.addTo(&self.text, language);
                ui.close();
            }
        }
        ui.separator();
        for (index, block) in blocks.iter().enumerate() {
            let missing = !block.isIn(&self.text);
            // Puede llamarse igual que uno de ejemplo.
            let row = ui.push_id(index, |ui| ui.add_enabled(missing, Button::new(&block.title)));
            if row.inner.clicked() {
                self.text = block.addTo(&self.text);
                ui.close();
            }
        }
        if !blocks.is_empty() {
            ui.separator();
        }
        let selected = self.selected();
        let hasSelection = !selected.trim().is_empty();
        if ui.add_enabled(hasSelection, Button::new(texts.blockFromSelection)).clicked() {
            action = Some(ClaudeAction::EditBlocks(Some(OwnBlock::fromSelection(&selected))));
            ui.close();
        }
        if ui.button(texts.menuBlocks).clicked() {
            action = Some(ClaudeAction::EditBlocks(None));
            ui.close();
        }
        action
    }

    /// `repeated` es otro subagente con el mismo nombre.
    fn show(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        blocks: &[OwnBlock],
        repeated: Option<PathBuf>,
    ) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, language, home } = *context;
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            let save =
                ui.add_enabled_ui(self.isDirty(), |ui| button(ui, palette, texts.save, ButtonStyle::Primary));
            if save.inner.clicked() {
                action = Some(ClaudeAction::Save);
            }
            if matches!(self.document.kind, DocumentKind::Instructions | DocumentKind::Rule) {
                let menu = ui.menu_button(texts.addBlock, |ui| self.blockMenu(ui, context, blocks));
                menu.response.on_hover_text(texts.addBlockHelp);
                action = menu.inner.flatten().or(action.take());
            }
            if self.document.kind == DocumentKind::Rule
                && button(ui, palette, texts.ruleFiles, ButtonStyle::Outline).clicked()
            {
                action = Some(ClaudeAction::AskRuleFiles);
            }
            // Cargar una copia sustituiría lo que se está escribiendo.
            let hasHistory = !self.history.is_empty() && !self.isDirty();
            ui.add_enabled_ui(hasHistory, |ui| {
                ui.menu_button(texts.tabHistory, |ui| {
                    compactMenu(ui, 180.0);
                    for (index, version) in self.history.iter().take(MAX_VERSIONS).enumerate() {
                        let time = version.info.time();
                        let date = time.map(|time| formatDateTime(language, time)).unwrap_or_default();
                        if ui.push_id(index, |ui| ui.button(date)).inner.clicked() {
                            action = Some(ClaudeAction::LoadVersion(index));
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(texts.documentHistoryHelp);
            });
            if self.document.exists {
                if button(ui, palette, texts.openFolder, ButtonStyle::Outline).clicked() {
                    let folder = self.document.path.parent().map(PathBuf::from).unwrap_or_default();
                    action = Some(ClaudeAction::OpenFolder(folder));
                }
                if button(ui, palette, texts.delete, ButtonStyle::Danger).clicked() {
                    action = Some(ClaudeAction::AskDelete(self.document.clone()));
                }
            }
        });
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let state = if self.isDirty() { format!("{} · ", texts.unsaved) } else { String::new() };
                let long = self.document.isTooLong(&self.text);
                let color = if long { palette.danger } else { palette.textMuted };
                let lines = self.text.lines().count();
                let limited =
                    self.document.kind == DocumentKind::Instructions || self.document.isMemoryIndex();
                let limit = limited.then_some(MAX_LINES);
                ui.label(RichText::new(format!("{state}{}", linesText(language, lines, limit))).color(color));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let path = RichText::new(displayPath(&self.document.path, home)).color(palette.textMuted);
                    ui.add(Label::new(path).truncate());
                });
            });
        });
        let warning = match (self.document.isTooLong(&self.text), self.document.name.as_str()) {
            (true, _) if self.document.isMemoryIndex() => Some(texts.indexTooLong),
            (true, _) => Some(texts.instructionsTooLong),
            (false, "CLAUDE.local.md") => Some(texts.localHelp),
            _ => None,
        };
        if let Some(warning) = warning {
            ui.add(Label::new(warning).wrap());
        }
        if self.document.kind == DocumentKind::Rule {
            let (text, color) = match scopeOf(&self.text) {
                Scope::Always => (texts.ruleAlways.to_owned(), palette.text),
                Scope::Files(patterns) => {
                    (format!("{}: {}", texts.ruleOnlyWith, patterns.join(" · ")), palette.text)
                }
                Scope::Invalid => (texts.ruleInvalid.to_owned(), palette.danger),
            };
            ui.add(Label::new(RichText::new(text).color(color)).wrap());
        }
        if self.document.kind == DocumentKind::Agent {
            let mut issues = agents::review(&self.text);
            issues.extend(repeated.map(AgentIssue::Repeated));
            for issue in &issues {
                let color = if issue.isFatal() { palette.danger } else { palette.text };
                let text = RichText::new(agentIssueText(language, issue, home)).color(color);
                ui.add(Label::new(text).wrap());
            }
        }
        Frame::new().stroke(Stroke::new(1.0, palette.line)).corner_radius(4).show(ui, |ui| {
            let height = ui.available_height();
            ScrollArea::vertical().id_salt(&self.document.path).auto_shrink([false, false]).show(ui, |ui| {
                let hint = match self.document.kind {
                    DocumentKind::Instructions | DocumentKind::Rule => texts.instructionsHint,
                    DocumentKind::Memory | DocumentKind::Agent => "",
                };
                let output = TextEdit::multiline(&mut self.text)
                    .id_salt("documentText")
                    .font(FontId::monospace(13.0))
                    .margin(Margin::same(8))
                    .hint_text(RichText::new(hint).color(palette.textMuted))
                    .lock_focus(true)
                    .desired_width(f32::INFINITY)
                    .min_size(vec2(0.0, height))
                    .show(ui);
                // Al abrir el menú, el texto pierde el foco y la selección: vale la última.
                if output.response.has_focus()
                    && let Some(range) = output.state.cursor.char_range()
                {
                    let (a, b) = (usize::from(range.primary.index), usize::from(range.secondary.index));
                    self.selection = a.min(b)..a.max(b);
                }
                output.response.widget_info(|| {
                    WidgetInfo::labeled(egui::Role::MultilineTextInput, true, &self.document.name)
                });
            });
        });
        action
    }
}
