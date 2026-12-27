//! Pantalla «Claude Code»: instrucciones, memoria, subagentes, permisos, plugins,
//! ajustes y lo que ocupa cada sesión.

use std::path::PathBuf;

use eframe::egui::{Align, Label, Layout, RichText, Ui};

use crate::core::claude::blocks::OwnBlock;
use crate::core::claude::context_cost::Session;
use crate::core::claude::documents::{Document, DocumentGroup};
use crate::core::claude::permissions::{PermissionFile, Rule};
use crate::core::claude::plugins::{AvailablePlugin, InstalledPlugin};
use crate::core::claude::preferences::{Change, Preferences};
use crate::core::storage::backup::Version;
use crate::core::workspace::Level;
use crate::ui::components::controls::{ButtonStyle, button, tab};
use crate::ui::context::ViewContext;
use crate::ui::theme::bold;
use crate::ui::views::editor::displayed;

mod cost;
mod documents;
mod options;
mod permissions;

pub use permissions::decisionLabel;

const BOM: char = '\u{feff}';

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Instructions,
    Memory,
    Agents,
    Permissions,
    Plugins,
    Cost,
    Settings,
}

/// Archivo abierto, con lo que se está escribiendo.
pub struct OpenDocument {
    pub document: Document,
    /// Contenido exacto del disco; `None` si aún no existe.
    pub loaded: Option<String>,
    baseline: String,
    pub text: String,
    pub history: Vec<Version>,
    /// Texto seleccionado, como posiciones de caracteres.
    selection: std::ops::Range<usize>,
}

impl OpenDocument {
    pub fn new(document: Document, loaded: Option<String>, history: Vec<Version>) -> Self {
        let baseline = displayed(loaded.as_deref().unwrap_or_default());
        Self { document, loaded, text: baseline.clone(), baseline, history, selection: 0..0 }
    }

    pub fn isDirty(&self) -> bool {
        self.text != self.baseline
    }

    /// Texto listo para guardar, con la marca BOM si el archivo la tenía.
    pub fn textToSave(&self) -> String {
        let marked = self.loaded.as_ref().is_some_and(|loaded| loaded.starts_with(BOM));
        if marked { format!("{BOM}{}", self.text) } else { self.text.clone() }
    }
}

/// Adónde se quiere ir; espera si hay cambios sin guardar.
pub enum Target {
    Gallery,
    Section(Section),
    /// Por su ruta.
    Document(PathBuf),
    /// Por su ruta, en el apartado al que pertenezca.
    File(PathBuf),
    /// En la lista de skills.
    Skill(PathBuf),
    /// Pide los datos de una regla nueva en ese sitio.
    NewRule(Level),
    NewAgent(Level),
}

pub enum ClaudeAction {
    Go(Target),
    Save,
    AskDelete(Document),
    OpenFolder(PathBuf),
    /// Pone en el editor una copia anterior, sin guardarla.
    LoadVersion(usize),
    AddProject,
    /// Abre los bloques propios, con uno nuevo si se pasa.
    EditBlocks(Option<OwnBlock>),
    /// Pregunta con qué archivos se usa la regla abierta.
    AskRuleFiles,
    TogglePlugin {
        id: String,
        enabled: bool,
    },
    AskInstall(AvailablePlugin),
    /// Pide una regla de permisos para ese archivo.
    AskPermission(PermissionFile),
    RemovePermission {
        path: PathBuf,
        rule: Rule,
    },
    Change(Change),
}

pub struct ClaudePanel {
    pub section: Section,
    pub instructions: Vec<DocumentGroup>,
    pub memories: Vec<DocumentGroup>,
    pub agents: Vec<DocumentGroup>,
    /// Nombre que declara cada subagente que se carga.
    pub agentNames: Vec<(PathBuf, String)>,
    pub permissionFiles: Vec<PermissionFile>,
    pub onlyWarnings: bool,
    pub sessions: Vec<Session>,
    /// Posición en `sessions`.
    pub session: usize,
    pub open: Option<OpenDocument>,
    pub installed: Vec<InstalledPlugin>,
    pub available: Vec<AvailablePlugin>,
    /// `None` si `settings.json` no se entiende.
    pub preferences: Option<Preferences>,
    pub pending: Option<Target>,
    pub search: String,
}

impl ClaudePanel {
    pub fn new() -> Self {
        Self {
            section: Section::Instructions,
            instructions: Vec::new(),
            memories: Vec::new(),
            agents: Vec::new(),
            agentNames: Vec::new(),
            permissionFiles: Vec::new(),
            onlyWarnings: false,
            sessions: Vec::new(),
            session: 0,
            open: None,
            installed: Vec::new(),
            available: Vec::new(),
            preferences: None,
            pending: None,
            search: String::new(),
        }
    }

    pub fn isDirty(&self) -> bool {
        self.open.as_ref().is_some_and(OpenDocument::isDirty)
    }

    pub fn groups(&self) -> &[DocumentGroup] {
        match self.section {
            Section::Memory => &self.memories,
            Section::Agents => &self.agents,
            _ => &self.instructions,
        }
    }

    /// `installing` es el plugin que se está instalando.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        context: &ViewContext<'_>,
        installing: Option<&str>,
        blocks: &[OwnBlock],
    ) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, .. } = *context;
        let mut action = None;
        ui.horizontal(|ui| {
            if button(ui, palette, texts.back, ButtonStyle::Outline).clicked() {
                action = Some(ClaudeAction::Go(Target::Gallery));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(RichText::new(texts.claudeCode).font(bold(15.0))).truncate());
            });
        });
        ui.horizontal_wrapped(|ui| {
            for (section, label) in [
                (Section::Instructions, texts.claudeInstructions),
                (Section::Memory, texts.claudeMemory),
                (Section::Agents, texts.agents),
                (Section::Permissions, texts.permissions),
                (Section::Plugins, texts.plugins),
                (Section::Cost, texts.cost),
                (Section::Settings, texts.settings),
            ] {
                if tab(ui, palette, label, self.section == section).clicked() && self.section != section {
                    action = Some(ClaudeAction::Go(Target::Section(section)));
                }
            }
        });
        ui.add_space(4.0);
        let inner = match self.section {
            Section::Instructions | Section::Memory | Section::Agents => self.documents(ui, context, blocks),
            Section::Plugins => self.plugins(ui, context, installing),
            Section::Permissions => self.permissions(ui, context),
            Section::Cost => self.cost(ui, context),
            Section::Settings => self.settings(ui, context),
        };
        action.or(inner)
    }
}
