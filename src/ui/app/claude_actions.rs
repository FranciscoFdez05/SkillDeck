//! Acciones de la pantalla «Claude Code».

use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Ui};

use super::{SkillDeckApp, viewContext};
use crate::core::claude::assistant::AssistantError;
use crate::core::claude::blocks::OwnBlock;
use crate::core::claude::context_cost;
use crate::core::claude::documents::{Document, DocumentGroup, DocumentKind};
use crate::core::claude::permissions::{self, Decision, Rule};
use crate::core::claude::preferences::{self, Preferences};
use crate::core::claude::rules::{self, Scope};
use crate::core::claude::usage::UsageData;
use crate::core::claude::{agents, documents, notes, plugins};
use crate::core::error::{CoreError, CoreResult};
use crate::core::storage::files;
use crate::core::workspace::Level;
use crate::ui::dialogs::{AgentForm, BlocksForm, Dialog, Leave, PermissionForm, RuleForm};
use crate::ui::i18n::{assistantErrorText, errorText};
use crate::ui::views::claude::{ClaudeAction, ClaudePanel, OpenDocument, Section, Target};
use crate::ui::views::editor::displayed;

/// Plugin que se está instalando.
pub(super) struct Installation {
    id: String,
    receiver: Receiver<Result<(), AssistantError>>,
}

fn findDocument(groups: &[DocumentGroup], path: &Path) -> Option<Document> {
    groups.iter().flat_map(|group| &group.documents).find(|document| document.path == path).cloned()
}

impl SkillDeckApp {
    /// Abre la pantalla; con `path`, directamente en ese archivo.
    pub(super) fn openClaude(&mut self, path: Option<&Path>) {
        self.dialog = None;
        self.claude = Some(ClaudePanel::new());
        self.reloadClaude();
        match path {
            Some(path) => self.openFile(path),
            None => self.openFirstDocument(),
        }
    }

    /// Abre un archivo en el apartado al que pertenece. Los que no se editan
    /// aquí, como los de un plugin, se enseñan en su carpeta.
    fn openFile(&mut self, path: &Path) {
        let Some(panel) = &mut self.claude else { return };
        let sections = [
            (Section::Instructions, &panel.instructions),
            (Section::Memory, &panel.memories),
            (Section::Agents, &panel.agents),
        ];
        let found = sections.into_iter().find(|(_, groups)| findDocument(groups, path).is_some());
        match found.map(|(section, _)| section) {
            Some(section) => {
                panel.section = section;
                self.openDocument(path);
            }
            None => self.openFolder(path.parent().unwrap_or(path)),
        }
    }

    /// Vuelve a leer las listas. Lo que se está escribiendo no se toca.
    pub(super) fn reloadClaude(&mut self) {
        let Some(panel) = &mut self.claude else { return };
        let claudeDir = &self.workspace.claudeDir;
        let usage = match &self.usage {
            Some(UsageData::Known(usage)) => Some(usage),
            _ => None,
        };
        let found = notes::find(claudeDir, &self.config.projects, usage);
        panel.instructions = documents::instructions(claudeDir, &self.config.projects, &found);
        panel.memories = documents::memories(&found);
        panel.agents = documents::agents(claudeDir, &self.config.projects);
        panel.agentNames = panel
            .agents
            .iter()
            .flat_map(|group| agents::find(&group.base(claudeDir)))
            .map(|agent| (agent.path, agent.name))
            .collect();
        panel.permissionFiles = permissions::load(claudeDir, &self.config.projects);
        panel.sessions = context_cost::measure(claudeDir, &self.config.projects, &self.skills, &found);
        panel.installed = plugins::installed(claudeDir);
        panel.available = plugins::available(claudeDir);
        panel.preferences = Preferences::load(claudeDir).ok();
        // Sin cambios propios, se enseña lo que haya ahora en el disco.
        if let Some(open) = &panel.open
            && !open.isDirty()
        {
            let path = open.document.path.clone();
            match findDocument(panel.groups(), &path) {
                Some(_) => self.openDocument(&path),
                None => panel.open = None,
            }
        }
    }

    fn openDocument(&mut self, path: &Path) {
        let Some(panel) = &mut self.claude else { return };
        let Some(document) = findDocument(panel.groups(), path) else { return };
        match self.workspace.readDocument(&document) {
            Ok(loaded) => {
                let history = self.workspace.documentHistory(&document);
                panel.open = Some(OpenDocument::new(document, loaded, history));
            }
            Err(error) => {
                panel.open = None;
                self.notifyError(&error);
            }
        }
    }

    fn openFirstDocument(&mut self) {
        let first = self
            .claude
            .as_ref()
            .and_then(|panel| panel.groups().iter().flat_map(|group| &group.documents).next());
        if let Some(path) = first.map(|document| document.path.clone()) {
            self.openDocument(&path);
        }
    }

    pub(super) fn drawClaude(&mut self, ui: &mut Ui) {
        let context = viewContext(&self.config, self.home.as_ref());
        let Some(panel) = &mut self.claude else { return };
        let installing = self.installation.as_ref().map(|installation| installation.id.as_str());
        let Some(action) = panel.show(ui, &context, installing, &self.config.blocks) else { return };
        match action {
            ClaudeAction::Go(target) => {
                let dirty = panel.isDirty();
                panel.pending = Some(target);
                if dirty {
                    self.openDialog(Dialog::Unsaved { leave: Leave::InClaude });
                } else {
                    self.leaveDocument();
                }
            }
            ClaudeAction::Save => self.saveDocument(false),
            ClaudeAction::AskDelete(document) => self.openDialog(Dialog::DeleteDocument { document }),
            ClaudeAction::OpenFolder(folder) => self.openFolder(&folder),
            ClaudeAction::LoadVersion(index) => {
                if let Err(error) = self.loadVersion(index) {
                    self.notifyError(&error);
                }
            }
            ClaudeAction::EditBlocks(new) => {
                self.openDialog(Dialog::Blocks(BlocksForm::new(&self.config.blocks, new)));
            }
            ClaudeAction::AskRuleFiles => {
                let text = panel.open.as_ref().map(|open| open.text.as_str()).unwrap_or_default();
                let patterns = match rules::scopeOf(text) {
                    Scope::Files(patterns) => patterns.join("\n"),
                    Scope::Always | Scope::Invalid => String::new(),
                };
                self.openDialog(Dialog::Rule(RuleForm { level: None, name: String::new(), patterns }));
            }
            ClaudeAction::AddProject => {
                self.addProject();
                if let Some(error) = self.dialogError.take() {
                    self.notifyFailure(error);
                }
            }
            ClaudeAction::TogglePlugin { id, enabled } => {
                let result =
                    plugins::setEnabled(&self.workspace.claudeDir, &self.workspace.dataDir, &id, enabled);
                self.settingSaved(result);
            }
            ClaudeAction::AskInstall(plugin) => self.openDialog(Dialog::InstallPlugin { plugin }),
            ClaudeAction::AskPermission(file) => {
                let form = PermissionForm { path: file.path, decision: Decision::Allow, text: String::new() };
                self.openDialog(Dialog::Permission(form));
            }
            ClaudeAction::RemovePermission { path, rule } => {
                let result = permissions::remove(&self.workspace.dataDir, &path, &rule);
                self.settingSaved(result);
            }
            ClaudeAction::Change(change) => {
                let result = preferences::apply(&self.workspace.claudeDir, &self.workspace.dataDir, change);
                self.settingSaved(result);
            }
        }
    }

    fn settingSaved(&mut self, result: CoreResult<()>) {
        self.refresh();
        match result {
            Ok(()) => self.notify(self.texts().claudeSettingSaved),
            Err(error) => self.notifyError(&error),
        }
    }

    /// Va a donde se había pedido, sin guardar lo que haya escrito.
    pub(super) fn leaveDocument(&mut self) {
        let Some(panel) = &mut self.claude else { return };
        match panel.pending.take() {
            Some(Target::Gallery) => {
                self.claude = None;
                self.refresh();
            }
            Some(Target::Section(section)) => {
                panel.section = section;
                panel.open = None;
                self.openFirstDocument();
            }
            Some(Target::Document(path)) => self.openDocument(&path),
            Some(Target::File(path)) => self.openFile(&path),
            Some(Target::Skill(file)) => {
                self.claude = None;
                self.refresh();
                self.showSkill(file);
            }
            Some(Target::NewAgent(level)) => {
                let (name, description) = (String::new(), String::new());
                self.openDialog(Dialog::Agent(AgentForm { level, name, description, readOnly: false }));
            }
            Some(Target::NewRule(level)) => {
                let form = RuleForm { level: Some(level), name: String::new(), patterns: String::new() };
                self.openDialog(Dialog::Rule(form));
            }
            None => {}
        }
    }

    /// Crea la regla y la abre, lista para escribirla.
    pub(super) fn createRule(&mut self, level: &Level, name: &str, patterns: &[String]) {
        match self.workspace.createRule(level, name, patterns) {
            Ok(path) => {
                self.dialog = None;
                self.reloadDocument(&path);
                self.notify(self.texts().ruleCreated);
            }
            Err(error) => self.dialogError = Some(errorText(self.config.language, &error)),
        }
    }

    /// Crea el subagente y lo abre, listo para escribir sus instrucciones.
    pub(super) fn createAgent(&mut self) {
        let Some(Dialog::Agent(form)) = &self.dialog else { return };
        let AgentForm { level, name, description, readOnly } = form;
        let body = self.texts().agentBody;
        match self.workspace.createAgent(level, name, description, *readOnly, body) {
            Ok(path) => {
                self.dialog = None;
                self.reloadDocument(&path);
                self.notify(self.texts().agentCreated);
            }
            Err(error) => self.dialogError = Some(errorText(self.config.language, &error)),
        }
    }

    pub(super) fn addPermission(&mut self, path: &Path, rule: &Rule) {
        let result = permissions::add(&self.workspace.dataDir, path, rule);
        self.finish(result, self.texts().claudeSettingSaved);
    }

    /// Cambia la cabecera en el editor, sin guardarla.
    pub(super) fn setRuleFiles(&mut self, patterns: &[String]) {
        let Some(open) = self.claude.as_mut().and_then(|panel| panel.open.as_mut()) else { return };
        match rules::withPatterns(&open.text, patterns) {
            Some(text) => {
                open.text = text;
                self.dialog = None;
            }
            None => {
                self.dialogError = Some(errorText(self.config.language, &CoreError::HeaderNotEditable));
            }
        }
    }

    pub(super) fn saveBlocks(&mut self, blocks: Vec<OwnBlock>) {
        self.config.blocks = blocks;
        self.dialog = None;
        self.notify(self.texts().blocksSaved);
        self.saveConfig();
    }

    pub(super) fn saveDocument(&mut self, force: bool) {
        let Some(open) = self.claude.as_ref().and_then(|panel| panel.open.as_ref()) else { return };
        if !open.isDirty() && !force {
            return;
        }
        let path = open.document.path.clone();
        let isAgent = open.document.kind == DocumentKind::Agent;
        let result =
            self.workspace.saveDocument(&open.document, open.loaded.as_deref(), &open.textToSave(), force);
        match result {
            Ok(_) => {
                self.dialog = None;
                self.reloadDocument(&path);
                let texts = self.texts();
                self.notify(if isAgent { texts.agentSaved } else { texts.documentSaved });
            }
            Err(CoreError::ChangedOnDisk) => self.openDialog(Dialog::ChangedOnDisk),
            Err(error) => self.notifyError(&error),
        }
    }

    /// Descarta lo escrito y enseña lo que hay en el disco.
    fn reloadDocument(&mut self, path: &Path) {
        if let Some(panel) = &mut self.claude {
            panel.open = None;
        }
        self.reloadClaude();
        self.openDocument(path);
    }

    pub(super) fn reloadOpenDocument(&mut self) {
        let open = self.claude.as_ref().and_then(|panel| panel.open.as_ref());
        if let Some(path) = open.map(|open| open.document.path.clone()) {
            self.reloadDocument(&path);
            self.dialog = None;
        }
    }

    pub(super) fn deleteDocument(&mut self, document: &Document) {
        let result = self.workspace.deleteDocument(document);
        if let Some(panel) = &mut self.claude
            && !document.path.exists()
        {
            panel.open = None;
        }
        self.finish(result, self.texts().deleted);
        if self.claude.as_ref().is_some_and(|panel| panel.open.is_none()) {
            self.openFirstDocument();
        }
    }

    fn loadVersion(&mut self, index: usize) -> CoreResult<()> {
        let Some(open) = self.claude.as_mut().and_then(|panel| panel.open.as_mut()) else { return Ok(()) };
        if let Some(version) = open.history.get(index) {
            open.text = displayed(&files::readText(&version.content)?);
            self.notify(self.texts().versionLoaded);
        }
        Ok(())
    }

    /// Claude Code descarga el plugin en otro hilo, porque puede tardar.
    pub(super) fn installPlugin(&mut self, ctx: &egui::Context, id: String) {
        if self.installation.is_some() {
            return;
        }
        let Some(program) = (self.system.findClaude)() else {
            self.dialogError = Some(assistantErrorText(self.config.language, &AssistantError::NotInstalled));
            return;
        };
        let (sender, receiver) = channel();
        let claudeDir = self.workspace.claudeDir.clone();
        let workFolder = self.workspace.dataDir.join("claude");
        let (ctx, wanted) = (ctx.clone(), id.clone());
        std::thread::spawn(move || {
            let _ = sender.send(plugins::install(&program, &claudeDir, &workFolder, &wanted));
            ctx.request_repaint();
        });
        self.installation = Some(Installation { id, receiver });
        self.dialog = None;
    }

    pub(super) fn pollInstallation(&mut self) {
        let Some(installation) = &self.installation else { return };
        let result = match installation.receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(AssistantError::Failed(String::new())),
        };
        self.installation = None;
        self.refresh();
        match result {
            Ok(()) => self.notify(self.texts().pluginInstalled),
            Err(error) => self.notifyFailure(assistantErrorText(self.config.language, &error)),
        }
    }
}
