//! Editor de una skill: texto y campos a un lado; vista previa, revisión e
//! historial al otro.

use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, TextEdit, Ui};

use crate::core::claude::assistant::Job;
use crate::core::error::CoreResult;
use crate::core::skill::Skill;
use crate::core::skill::frontmatter;
use crate::core::skill::review::{Issue, review};
use crate::core::storage::backup::Version;
use crate::core::storage::files;
use crate::ui::components::controls::{ButtonStyle, button, tab as tabButton};
use crate::ui::components::markdown;
use crate::ui::context::ViewContext;
use crate::ui::i18n::Texts;
use crate::ui::theme::bold;

mod compare;
mod fields;
mod panels;

pub use compare::{Comparison, Purpose};
use fields::FieldsForm;

const BOM: char = '\u{feff}';
const TWO_PANELS_FROM: f32 = 900.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Text,
    Fields,
    Preview,
    Review,
    Versions,
    History,
}

const LEFT_TABS: [Tab; 2] = [Tab::Text, Tab::Fields];
const RIGHT_TABS: [Tab; 4] = [Tab::Preview, Tab::Review, Tab::Versions, Tab::History];

pub struct Editor {
    pub skill: Skill,
    /// Contenido exacto del archivo al abrirlo o guardarlo.
    pub loaded: String,
    /// El mismo contenido tal y como se muestra, para saber si hay cambios.
    baseline: String,
    pub text: String,
    /// Se vacía para volver a leerlo del disco.
    pub history: Option<Vec<Version>>,
    /// Nota de la versión que se va a guardar.
    pub versionNote: String,
    pub comparison: Option<Comparison>,
    /// Petición a Claude en marcha; mientras dura no se puede escribir.
    pub job: Option<Job>,
    left: Tab,
    right: Tab,
    /// Pestaña visible cuando solo cabe un panel.
    single: Tab,
    form: FieldsForm,
    issues: Vec<Issue>,
    reviewedText: Option<String>,
    targetLine: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Back,
    Save,
    OpenFolder,
    LoadHistory,
    SaveVersion,
    CompareVersion(usize),
    AskRestore,
    AskReplace,
    AskAssistant,
    CancelAssistant,
    ApplyProposal,
}

/// Contenido de un archivo como se muestra: sin BOM y con saltos `\n`.
pub fn displayed(contents: &str) -> String {
    contents.trim_start_matches(BOM).replace("\r\n", "\n")
}

impl Editor {
    pub fn open(skill: Skill) -> CoreResult<Self> {
        let loaded = files::readText(&skill.file)?;
        let baseline = displayed(&loaded);
        Ok(Self {
            skill,
            text: baseline.clone(),
            baseline,
            loaded,
            history: None,
            versionNote: String::new(),
            comparison: None,
            job: None,
            left: Tab::Text,
            right: Tab::Preview,
            single: Tab::Text,
            form: FieldsForm::default(),
            issues: Vec::new(),
            reviewedText: None,
            targetLine: None,
        })
    }

    pub fn isDirty(&self) -> bool {
        self.text != self.baseline
    }

    /// Texto listo para guardar, con la marca BOM si el archivo la tenía.
    pub fn textToSave(&self) -> String {
        if self.loaded.starts_with(BOM) { format!("{BOM}{}", self.text) } else { self.text.clone() }
    }

    pub fn markSaved(&mut self, contents: String) {
        self.baseline = displayed(&contents);
        self.loaded = contents;
        self.history = None;
    }

    /// Abre directamente una pestaña.
    pub fn showTab(&mut self, tab: Tab) {
        if LEFT_TABS.contains(&tab) {
            self.left = tab;
        } else {
            self.right = tab;
        }
        self.single = tab;
    }

    /// Avisos del texto actual. Solo se recalculan cuando cambia.
    pub fn issues(&mut self) -> &[Issue] {
        if self.reviewedText.as_deref() != Some(&self.text) {
            let folder = &self.skill.folder;
            self.issues = review(&self.text, self.skill.kind, &|path| folder.join(path).exists());
            self.reviewedText = Some(self.text.clone());
        }
        &self.issues
    }

    pub fn show(&mut self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<EditorAction> {
        let mut action = self.header(ui, context);
        if self.job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(context.texts.assistantWorking);
                if button(ui, context.palette, context.texts.cancel, ButtonStyle::Outline).clicked() {
                    action = Some(EditorAction::CancelAssistant);
                }
            });
        }
        let canRestore = !self.skill.isReadOnly() && !self.isDirty();
        if let Some(comparison) = &mut self.comparison {
            return comparison.show(ui, context, canRestore).or(action);
        }
        if ui.available_width() >= TWO_PANELS_FROM {
            ui.columns(2, |columns| {
                let left = self.panel(&mut columns[0], context, &LEFT_TABS, self.left);
                let right = self.panel(&mut columns[1], context, &RIGHT_TABS, self.right);
                action = left.or(right).or(action);
            });
        } else {
            let tabs = [Tab::Text, Tab::Fields, Tab::Preview, Tab::Review, Tab::Versions, Tab::History];
            action = self.panel(ui, context, &tabs, self.single).or(action);
        }
        action
    }

    fn header(&mut self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<EditorAction> {
        let ViewContext { palette, texts, .. } = *context;
        let readOnly = self.skill.isReadOnly();
        // Durante una comparación solo queda volver al editor.
        let editing = self.comparison.is_none();
        let mut action = None;
        ui.horizontal(|ui| {
            if button(ui, palette, texts.back, ButtonStyle::Outline).clicked() {
                action = Some(EditorAction::Back);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !readOnly && editing {
                    let canSave = self.isDirty() && self.job.is_none();
                    let save = ui
                        .add_enabled_ui(canSave, |ui| button(ui, palette, texts.save, ButtonStyle::Primary))
                        .inner;
                    if save.clicked() {
                        action = Some(EditorAction::Save);
                    }
                    let improve = ui
                        .add_enabled_ui(self.job.is_none(), |ui| {
                            button(ui, palette, texts.improve, ButtonStyle::Outline)
                        })
                        .inner;
                    if improve.clicked() {
                        action = Some(EditorAction::AskAssistant);
                    }
                    // Con cambios sin guardar, se perderían al sustituirlo.
                    let canReplace = !self.isDirty() && self.job.is_none();
                    let replace = ui
                        .add_enabled_ui(canReplace, |ui| {
                            button(ui, palette, texts.replaceContents, ButtonStyle::Outline)
                        })
                        .inner;
                    if replace.clicked() {
                        action = Some(EditorAction::AskReplace);
                    }
                }
                if editing && button(ui, palette, texts.openFolder, ButtonStyle::Outline).clicked() {
                    action = Some(EditorAction::OpenFolder);
                }
                let status = if readOnly {
                    texts.readOnly
                } else if self.isDirty() {
                    texts.unsaved
                } else {
                    ""
                };
                ui.label(RichText::new(status).color(palette.textMuted));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&self.skill.name).font(bold(15.0))).truncate());
                });
            });
        });
        action
    }

    fn panel(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        tabs: &[Tab],
        current: Tab,
    ) -> Option<EditorAction> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            for &tab in tabs {
                let mut label = tabLabel(context.texts, tab).to_owned();
                if tab == Tab::Review && !self.issues().is_empty() {
                    label = format!("{label} ({})", self.issues.len());
                }
                if tabButton(ui, context.palette, &label, tab == current).clicked() {
                    self.showTab(tab);
                }
            }
        });
        let height = ui.available_height();
        let scroll = ScrollArea::vertical().id_salt(current as usize).auto_shrink([false, false]);
        scroll.show(ui, |ui| match current {
            Tab::Text => self.textPanel(ui, height),
            Tab::Fields => {
                let enabled = !self.skill.isReadOnly() && self.job.is_none();
                // Margen para que la barra de desplazamiento no tape los campos.
                ui.set_max_width(ui.available_width() - 14.0);
                self.form.show(ui, context, self.skill.kind, &mut self.text, enabled);
            }
            Tab::Preview => {
                ui.set_max_width(ui.available_width() - 14.0);
                let field =
                    egui::Frame::new().fill(context.palette.field).corner_radius(4).inner_margin(10.0);
                field.stroke(egui::Stroke::new(1.0, context.palette.outline)).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    markdown::show(ui, context.palette, frontmatter::bodyOf(&self.text));
                });
            }
            Tab::Review => {
                self.issues();
                if let Some(line) = panels::showReview(ui, context, &self.issues) {
                    self.targetLine = Some(line);
                    self.showTab(Tab::Text);
                }
            }
            Tab::Versions => {
                ui.set_max_width(ui.available_width() - 14.0);
                let (readOnly, dirty) = (self.skill.isReadOnly(), self.isDirty());
                match &self.history {
                    Some(versions) => {
                        let note = (!readOnly).then_some(&mut self.versionNote);
                        action = panels::showVersions(ui, context, versions, note, dirty);
                    }
                    None => action = Some(EditorAction::LoadHistory),
                }
            }
            Tab::History => match &self.history {
                Some(versions) => action = panels::showHistory(ui, context, versions),
                None => action = Some(EditorAction::LoadHistory),
            },
        });
        action
    }

    fn textPanel(&mut self, ui: &mut Ui, height: f32) {
        let readOnly = self.skill.isReadOnly() || self.job.is_some();
        // Con `&str` el texto se puede seleccionar y copiar, pero no cambiar.
        let mut readable = self.text.as_str();
        let edit =
            if readOnly { TextEdit::multiline(&mut readable) } else { TextEdit::multiline(&mut self.text) };
        let output = edit
            .id_salt("skillText")
            .font(FontId::monospace(13.0))
            .margin(egui::Margin::same(8))
            .lock_focus(true)
            .desired_width(f32::INFINITY)
            .min_size(egui::vec2(0.0, height))
            .show(ui);
        let response = &output.response;
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, !readOnly, &self.skill.command)
        });
        if let Some(line) = self.targetLine.take() {
            let start: usize =
                self.text.split_inclusive('\n').take(line - 1).map(|line| line.chars().count()).sum();
            let cursor = egui::text::CCursor::new(start);
            let rect = output.galley.pos_from_cursor(cursor).translate(output.galley_pos.to_vec2());
            ui.scroll_to_rect(rect, Some(Align::Center));
            let mut state = output.state.clone();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cursor)));
            state.store(ui.ctx(), output.response.id);
            output.response.request_focus();
        }
    }
}

fn tabLabel(texts: &Texts, tab: Tab) -> &'static str {
    match tab {
        Tab::Text => texts.tabText,
        Tab::Fields => texts.tabFields,
        Tab::Preview => texts.tabPreview,
        Tab::Review => texts.tabReview,
        Tab::Versions => texts.versions,
        Tab::History => texts.tabHistory,
    }
}
