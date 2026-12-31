//! Estado de la aplicación y ciclo de dibujo. Las acciones de cada pantalla
//! están en los submódulos.

use std::cell::OnceCell;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

use eframe::egui::{self, CentralPanel, Frame, Key, Margin, Modifiers, Ui, ViewportCommand};

use super::context::ViewContext;
use super::dialogs::{AddForm, Dialog, Leave};
use super::i18n::{Texts, textsFor};
use super::theme;
use super::views::claude::ClaudePanel;
use super::views::editor::Editor;
use super::views::gallery::Filters;
use crate::core::claude::builtins::Loaded;
use crate::core::claude::discovery::{Locations, scan};
use crate::core::claude::usage::{Cost, UsageData};
use crate::core::skill::Skill;
use crate::core::skill::precedence::{Conflict, findConflicts};
use crate::core::storage::backup::Version;
use crate::core::storage::config::Config;
use crate::core::storage::marks::Mark;
use crate::core::update::UpdateError;
use crate::core::workspace::Workspace;

mod add_actions;
mod builtin_actions;
mod claude_actions;
mod cleanup_actions;
mod dialog_actions;
mod editor_actions;
mod gallery_actions;
mod notes_actions;
mod restore_actions;
mod share_actions;
mod status;
mod system;
mod tool_actions;

use claude_actions::Installation;
use status::Notice;
pub use system::System;

pub struct Paths {
    pub claudeDir: PathBuf,
    pub dataDir: PathBuf,
    /// Solo para mostrar `~` en las rutas.
    pub home: Option<PathBuf>,
}

pub struct SkillDeckApp {
    workspace: Workspace,
    system: System,
    home: Option<PathBuf>,
    config: Config,
    skills: Vec<Skill>,
    /// Las integradas en Claude Code, que no están en el disco.
    builtins: Vec<Skill>,
    builtinsJob: Option<Receiver<Loaded>>,
    conflicts: Vec<Vec<Conflict>>,
    /// Favorita y etiquetas de cada skill.
    marks: Vec<Mark>,
    /// `None` hasta que se leen los registros por primera vez.
    usage: Option<UsageData>,
    usageJob: Option<Receiver<UsageData>>,
    usageWorker: Sender<Sender<UsageData>>,
    /// Usos de cada skill, como posiciones en `usage`.
    uses: Vec<Vec<usize>>,
    /// Tokens de cada skill; `None` si no se han podido medir.
    costs: Vec<Option<Cost>>,
    /// Última versión guardada de cada skill; se rellena al ver su ficha.
    latestVersions: Vec<OnceCell<Option<Version>>>,
    filters: Filters,
    selected: Option<PathBuf>,
    /// Desplaza la lista hasta la skill elegida.
    reveal: bool,
    editor: Option<Editor>,
    /// Pantalla «Claude Code». Nunca está abierta a la vez que el editor.
    claude: Option<ClaudePanel>,
    installation: Option<Installation>,
    /// Búsqueda de versión nueva al abrir, si está activada.
    startupCheck: Option<Receiver<Result<String, UpdateError>>>,
    dialog: Option<Dialog>,
    dialogError: Option<String>,
    notice: Option<Notice>,
    wasFocused: bool,
    allowClose: bool,
}

impl SkillDeckApp {
    pub fn new(ctx: &egui::Context, paths: Paths, system: System) -> Self {
        let config = Config::load(&paths.dataDir);
        theme::installFonts(ctx);
        theme::apply(ctx, config.theme);
        let usageWorker =
            share_actions::usageWorker(ctx.clone(), paths.claudeDir.clone(), paths.dataDir.clone());
        let mut app = Self {
            workspace: Workspace { claudeDir: paths.claudeDir, dataDir: paths.dataDir, trash: system.trash },
            system,
            home: paths.home,
            config,
            skills: Vec::new(),
            builtins: Vec::new(),
            builtinsJob: None,
            conflicts: Vec::new(),
            marks: Vec::new(),
            usage: None,
            usageJob: None,
            usageWorker,
            uses: Vec::new(),
            costs: Vec::new(),
            latestVersions: Vec::new(),
            filters: Filters::default(),
            selected: None,
            reveal: false,
            editor: None,
            claude: None,
            installation: None,
            startupCheck: None,
            dialog: None,
            dialogError: None,
            notice: None,
            wasFocused: true,
            allowClose: false,
        };
        app.refresh();
        app.startBuiltins(ctx);
        if app.config.checkUpdates {
            app.startupCheck = Some(app.requestVersion(ctx));
        }
        app
    }

    fn texts(&self) -> &'static Texts {
        textsFor(self.config.language)
    }

    /// Vuelve a leer las skills del disco.
    pub fn refresh(&mut self) {
        let locations =
            Locations { claudeDir: self.workspace.claudeDir.clone(), projects: self.config.projects.clone() };
        let mut result = scan(&locations);
        self.addBuiltins(&mut result.skills);
        self.conflicts = findConflicts(&result.skills);
        self.skills = result.skills;
        self.latestVersions = vec![OnceCell::new(); self.skills.len()];
        self.assignMarks();
        self.assignUses();
        self.startUsage();
        self.reloadClaude();
        if let Some(warning) = result.warnings.first() {
            self.notifyError(warning);
        }
    }

    fn openDialog(&mut self, dialog: Dialog) {
        self.dialogError = None;
        self.dialog = Some(dialog);
    }

    fn saveConfig(&mut self) {
        if let Err(error) = self.config.save(&self.workspace.dataDir) {
            self.notifyError(&error);
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.handleShortcuts(&ctx);
        self.pollUsage();
        self.pollBuiltins();
        self.pollInstallation();
        self.pollTrial();
        self.pollStartupCheck();
        self.pollUpdate(&ctx);
        self.handleDrops(&ctx);

        self.drawStatus(ui);
        if self.editor.is_some() || self.claude.is_some() {
            let palette = theme::palette(self.config.theme);
            let frame = Frame::new().fill(palette.background).inner_margin(Margin::same(10));
            CentralPanel::default()
                .frame(frame)
                .show(ui, |ui| if self.editor.is_some() { self.drawEditor(ui) } else { self.drawClaude(ui) });
        } else {
            self.drawGallery(ui);
        }
        self.drawDialog(&ctx);
    }

    /// Va aparte del dibujo: con la ventana minimizada no se dibuja nada, pero
    /// también se puede cerrar desde la barra de tareas.
    pub fn handleWindow(&mut self, ctx: &egui::Context) {
        let (focused, closing) =
            ctx.input(|input| (input.viewport().focused.unwrap_or(true), input.viewport().close_requested()));
        // Al volver a la ventana puede haber cambios hechos desde fuera.
        if focused && !self.wasFocused {
            self.refresh();
        }
        self.wasFocused = focused;
        let dirty = self.editor.as_ref().is_some_and(Editor::isDirty)
            || self.claude.as_ref().is_some_and(ClaudePanel::isDirty);
        if closing && dirty && !self.allowClose {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            // Que se vea la pregunta.
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.openDialog(Dialog::Unsaved { leave: Leave::Quit });
        }
    }

    fn handleShortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let pressed = |modifiers, key| ctx.input_mut(|input| input.consume_key(modifiers, key));
        if self.editor.is_some() {
            if pressed(Modifiers::COMMAND, Key::S) {
                self.saveEditor(false);
            }
        } else if self.claude.is_some() {
            if pressed(Modifiers::COMMAND, Key::S) {
                self.saveDocument(false);
            }
        } else if pressed(Modifiers::COMMAND, Key::N) {
            self.openAddDialog();
        } else if pressed(Modifiers::NONE, Key::F5) {
            self.reload(ctx);
        }
    }

    fn openAddDialog(&mut self) {
        self.openDialog(Dialog::Add(AddForm::default()));
    }
}

/// Función suelta para no tomar prestada la aplicación entera al dibujar.
fn viewContext<'a>(config: &Config, home: Option<&'a PathBuf>) -> ViewContext<'a> {
    ViewContext {
        palette: theme::palette(config.theme),
        texts: textsFor(config.language),
        language: config.language,
        home,
    }
}

impl eframe::App for SkillDeckApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handleWindow(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
