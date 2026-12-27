//! Lo que ocupa cada sesión antes de escribir nada.

use eframe::egui::{Align, Button, Label, Layout, RichText, ScrollArea, Ui};

use super::{ClaudeAction, ClaudePanel, Target};
use crate::core::claude::context_cost::{Item, Part};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{groupBox, tab};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{sessionText, tokensText};
use crate::ui::theme::bold;

/// 1 % de un contexto de 200.000 tokens, lo que Claude Code reserva para la lista.
const LISTING_BUDGET: usize = 2000;

impl ClaudePanel {
    pub(super) fn cost(&mut self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, language, home } = *context;
        let mut action = None;
        ui.add(Label::new(RichText::new(texts.costHelp).color(palette.textMuted)).wrap());
        ui.horizontal_wrapped(|ui| {
            for (index, session) in self.sessions.iter().enumerate() {
                let name = match &session.project {
                    None => texts.outsideProjects.to_owned(),
                    Some(root) => root.file_name().unwrap_or(root.as_os_str()).to_string_lossy().into_owned(),
                };
                let chosen = ui.push_id(index, |ui| tab(ui, palette, &name, index == self.session)).inner;
                if chosen.clicked() {
                    self.session = index;
                }
            }
        });
        let Some(session) = self.sessions.get(self.session).or(self.sessions.first()) else { return action };
        ui.label(RichText::new(sessionText(language, session.total())).font(bold(15.0)));
        ScrollArea::vertical().id_salt("cost").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            for part in Part::ALL {
                let items: Vec<&Item> = session.of(part).collect();
                if items.is_empty() {
                    continue;
                }
                let (label, help) = match part {
                    Part::Instructions => (texts.claudeInstructions, texts.costInstructions),
                    Part::Rules => (texts.costRules, texts.costRulesHelp),
                    Part::Memory => (texts.claudeMemory, texts.costMemory),
                    Part::Skills => (texts.costSkills, texts.costSkillsHelp),
                    Part::Agents => (texts.agents, texts.costAgents),
                };
                let total: usize = items.iter().map(|item| item.tokens).sum();
                let title = format!("{label} · {}", tokensText(language, total as u64));
                groupBox(ui, palette, &title, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(Label::new(RichText::new(help).color(palette.textMuted)).wrap());
                    if part == Part::Skills && total > LISTING_BUDGET {
                        ui.add(Label::new(RichText::new(texts.costListing).color(palette.danger)).wrap());
                    }
                    for (index, item) in items.into_iter().enumerate() {
                        let name = match part {
                            Part::Skills | Part::Agents => item.name.clone(),
                            _ => displayPath(&item.path, home),
                        };
                        let clicked = ui.push_id(index, |ui| {
                            ui.horizontal(|ui| {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(tokensText(language, item.tokens as u64));
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        ui.add(Button::selectable(false, name).truncate()).clicked()
                                    })
                                    .inner
                                })
                                .inner
                            })
                            .inner
                        });
                        if clicked.inner {
                            let path = item.path.clone();
                            action = Some(ClaudeAction::Go(match part {
                                Part::Skills => Target::Skill(path),
                                _ => Target::File(path),
                            }));
                        }
                    }
                });
            }
        });
        action
    }
}
