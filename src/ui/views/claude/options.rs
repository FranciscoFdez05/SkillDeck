//! Plugins y ajustes de Claude Code.

use eframe::egui::{Align, Checkbox, Label, Layout, RichText, ScrollArea, TextEdit, Ui};

use super::{ClaudeAction, ClaudePanel};
use crate::core::claude::preferences::Change;
use crate::ui::components::controls::strongFont;
use crate::ui::components::controls::{ButtonStyle, button, dropdown, groupBox};
use crate::ui::context::ViewContext;
use crate::ui::i18n::moreText;

/// Hay catálogos con cientos de plugins; el resto se encuentra buscando.
const MAX_SHOWN: usize = 40;

/// Valor que se guarda y texto con el que se muestra.
type Options = [(Option<&'static str>, &'static str)];

impl ClaudePanel {
    pub(super) fn plugins(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        installing: Option<&str>,
    ) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, language, .. } = *context;
        let mut action = None;
        ScrollArea::vertical().id_salt("plugins").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            groupBox(ui, palette, texts.installedPlugins, |ui| {
                if self.installed.is_empty() {
                    ui.label(texts.noPlugins);
                }
                for plugin in &self.installed {
                    let mut enabled = plugin.enabled;
                    if ui.add(Checkbox::new(&mut enabled, &plugin.id)).changed() {
                        action = Some(ClaudeAction::TogglePlugin { id: plugin.id.clone(), enabled });
                    }
                }
                ui.add(Label::new(RichText::new(texts.pluginsNote).color(palette.textMuted)).wrap());
            });
            groupBox(ui, palette, texts.availablePlugins, |ui| {
                if self.available.is_empty() {
                    ui.add(Label::new(texts.noCatalog).wrap());
                    return;
                }
                if let Some(id) = installing {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("{} {id}", texts.installing));
                    });
                }
                let search = TextEdit::singleline(&mut self.search)
                    .id_salt("pluginSearch")
                    .hint_text(RichText::new(texts.searchHint).color(palette.textMuted))
                    .desired_width(f32::INFINITY);
                ui.add(search);
                let wanted = self.search.trim().to_lowercase();
                let found: Vec<_> = self
                    .available
                    .iter()
                    .filter(|plugin| !self.installed.iter().any(|installed| installed.id == plugin.id))
                    .filter(|plugin| {
                        plugin.id.to_lowercase().contains(&wanted)
                            || plugin.description.to_lowercase().contains(&wanted)
                    })
                    .collect();
                for plugin in found.iter().take(MAX_SHOWN) {
                    ui.separator();
                    ui.push_id(&plugin.id, |ui| {
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let install = ui.add_enabled_ui(installing.is_none(), |ui| {
                                    button(ui, palette, texts.install, ButtonStyle::Outline)
                                });
                                if install.inner.clicked() {
                                    action = Some(ClaudeAction::AskInstall((*plugin).clone()));
                                }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.add(
                                        Label::new(RichText::new(&plugin.id).font(strongFont())).truncate(),
                                    );
                                });
                            });
                        });
                        ui.add(Label::new(&plugin.description).truncate()).on_hover_text(&plugin.description);
                    });
                }
                if found.is_empty() {
                    ui.label(texts.noPluginResults);
                } else if found.len() > MAX_SHOWN {
                    ui.separator();
                    ui.label(moreText(language, found.len() - MAX_SHOWN));
                }
            });
        });
        action
    }

    pub(super) fn settings(&self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, .. } = *context;
        let Some(current) = &self.preferences else {
            ui.add(Label::new(texts.settingsBroken).wrap());
            return None;
        };
        let mut change = None;
        ScrollArea::vertical().id_salt("claudeSettings").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width((ui.available_width() - 14.0).min(720.0));
            let help = |ui: &mut Ui, text: &str| {
                ui.add(Label::new(RichText::new(text).color(palette.textMuted)).wrap());
                ui.add_space(8.0);
            };
            help(ui, texts.claudeSettingsHelp);
            groupBox(ui, palette, texts.claudeMemory, |ui| {
                let mut on = current.autoMemory;
                if ui.add(Checkbox::new(&mut on, texts.autoMemory)).changed() {
                    change = Some(Change::AutoMemory(on));
                }
                help(ui, texts.autoMemoryHelp);
            });
            groupBox(ui, palette, texts.claudeAnswers, |ui| {
                let languages =
                    [(None, texts.byDefault), (Some("spanish"), "Español"), (Some("english"), "English")];
                if let Some(value) =
                    choice(ui, context, texts.answerLanguage, current.language.as_deref(), &languages)
                {
                    change = Some(Change::Language(value));
                }
                help(ui, texts.answerLanguageHelp);
                let styles = [
                    (None, texts.byDefault),
                    (Some("Concise"), texts.styleConcise),
                    (Some("Proactive"), texts.styleProactive),
                    (Some("Explanatory"), texts.styleExplanatory),
                    (Some("Learning"), texts.styleLearning),
                ];
                if let Some(value) =
                    choice(ui, context, texts.outputStyle, current.outputStyle.as_deref(), &styles)
                {
                    change = Some(Change::OutputStyle(value));
                }
                help(ui, texts.outputStyleHelp);
                let efforts = [
                    (None, texts.byDefault),
                    (Some("low"), texts.effortLow),
                    (Some("medium"), texts.effortMedium),
                    (Some("high"), texts.effortHigh),
                    (Some("xhigh"), texts.effortVeryHigh),
                ];
                if let Some(value) = choice(ui, context, texts.effort, current.effort.as_deref(), &efforts) {
                    change = Some(Change::Effort(value));
                }
                help(ui, texts.effortHelp);
            });
            groupBox(ui, palette, "Git", |ui| {
                let mut on = current.attribution;
                if ui.add(Checkbox::new(&mut on, texts.attribution)).changed() {
                    change = Some(Change::Attribution(on));
                }
                help(ui, texts.attributionHelp);
            });
        });
        change.map(ClaudeAction::Change)
    }
}

/// Desplegable de un ajuste; devuelve el valor recién elegido. Uno escrito a mano
/// que no esté entre las opciones se muestra como «Otro» y se respeta.
fn choice(
    ui: &mut Ui,
    context: &ViewContext<'_>,
    name: &str,
    current: Option<&str>,
    options: &Options,
) -> Option<Option<&'static str>> {
    let same = |value: Option<&str>| match (value, current) {
        (Some(value), Some(current)) => value.eq_ignore_ascii_case(current),
        (value, current) => value == current,
    };
    let custom = options.len();
    let before = options.iter().position(|(value, _)| same(*value)).unwrap_or(custom);
    let mut selected = before;
    let mut positions: Vec<usize> = (0..options.len()).collect();
    if before == custom {
        positions.push(custom);
    }
    ui.horizontal(|ui| {
        ui.label(name);
        dropdown(ui, name, &mut selected, &positions, |position| {
            options.get(position).map_or(context.texts.otherValue, |(_, label)| label)
        });
    });
    (selected != before).then(|| options[selected].0)
}
