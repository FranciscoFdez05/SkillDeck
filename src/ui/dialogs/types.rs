use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::SystemTime;

use crate::core::claude::assistant::Job;
use crate::core::claude::blocks::OwnBlock;
use crate::core::claude::documents::Document;
use crate::core::claude::notes::{Note, ProjectNotes};
use crate::core::claude::permissions::{Decision, Rule};
use crate::core::claude::plugins::AvailablePlugin;
use crate::core::claude::trial::Choice;
use crate::core::claude::usage::Use;
use crate::core::cleanup::{Candidate, History};
use crate::core::package::Package;
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::skill::templates::Template;
use crate::core::storage::config::{Language, ThemeChoice};
use crate::core::update::{Download, Edition, UpdateError};
use crate::core::workspace::{BackupItem, FullBackup, ItemState, Level};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NameChange {
    Duplicate,
    Rename,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    ToGallery,
    /// A otro archivo o apartado de la pantalla «Claude Code».
    InClaude,
    Quit,
}

/// Skill nueva que se está escribiendo.
pub struct AddForm {
    pub name: String,
    pub description: String,
    /// Última descripción propuesta: si coincide, no se ha tocado a mano.
    pub proposed: String,
    pub content: String,
    pub level: usize,
    pub template: Template,
    /// Se va a subir un archivo en vez de escribirla.
    pub upload: bool,
    /// Nombre y ubicación donde ya hay otra, para preguntar antes de reemplazarla.
    pub conflict: Option<(String, usize)>,
}

impl Default for AddForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            proposed: String::new(),
            content: String::new(),
            level: 0,
            template: Template::Blank,
            upload: false,
            conflict: None,
        }
    }
}

pub struct TagsForm {
    pub skill: Skill,
    pub selected: BTreeSet<String>,
    /// Todas las que hay en uso, más las que se acaban de escribir.
    pub known: BTreeSet<String>,
    pub input: String,
}

/// Skill leída de un archivo, a falta de confirmar.
pub struct ImportForm {
    pub package: Package,
    pub name: String,
    pub description: String,
    pub level: usize,
    pub conflict: Option<(String, usize)>,
    /// Archivo cuyo contenido se está viendo.
    pub shown: Option<usize>,
}

/// Contenido nuevo para una skill que ya existe.
pub struct ReplaceForm {
    pub skill: Skill,
    /// Se va a subir un archivo en vez de pegar el texto.
    pub upload: bool,
    pub content: String,
    pub package: Option<Package>,
    /// Archivos actuales que no están en el paquete.
    pub removed: Vec<String>,
    /// Archivo cuyo contenido se está viendo.
    pub shown: Option<usize>,
}

impl ReplaceForm {
    pub fn new(skill: Skill) -> Self {
        Self {
            skill,
            upload: false,
            content: String::new(),
            package: None,
            removed: Vec::new(),
            shown: Some(0),
        }
    }
}

/// Copia de todas las skills, a falta de confirmar.
pub struct RestoreForm {
    pub backup: FullBackup,
    /// Carpeta en este equipo de cada proyecto que se ha encontrado o elegido.
    pub folders: BTreeMap<String, PathBuf>,
    /// Estado de cada skill; `None` si falta la carpeta de su proyecto.
    pub states: Vec<Option<ItemState>>,
    pub selected: Vec<bool>,
    /// Recuperar también los ajustes de SkillDeck.
    pub settings: bool,
    /// Añadir también los bloques propios.
    pub blocks: bool,
}

impl RestoreForm {
    pub fn levelOf(&self, item: &BackupItem) -> Option<Level> {
        match &item.project {
            None => Some(Level::Personal),
            Some(name) => self.folders.get(name).cloned().map(Level::Project),
        }
    }
}

/// Skills propuestas para desactivar.
pub struct CleanupForm {
    pub candidates: Vec<Candidate>,
    pub history: History,
    pub selected: Vec<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NotesTab {
    /// `CLAUDE.md`, que crea `/init`.
    Instructions,
    /// Memoria automática, que se gestiona con `/memory`.
    Memory,
}

impl NotesTab {
    pub fn notesOf(self, project: &ProjectNotes) -> &[Note] {
        match self {
            Self::Instructions => &project.instructions,
            Self::Memory => &project.memory,
        }
    }

    /// Un `/init` sin archivo también se enseña, para que no parezca que falta.
    pub fn includes(self, project: &ProjectNotes) -> bool {
        !self.notesOf(project).is_empty() || (self == Self::Instructions && project.lastInit.is_some())
    }
}

/// Lo que Claude sabe de cada proyecto.
pub struct NotesForm {
    pub projects: Vec<ProjectNotes>,
    pub tab: NotesTab,
    /// Posición en `projects`.
    pub project: usize,
    /// Archivo elegido de ese proyecto.
    pub note: usize,
}

/// Archivos con los que se usa una regla.
pub struct RuleForm {
    /// Dónde crearla; `None` si es la que ya está abierta.
    pub level: Option<Level>,
    pub name: String,
    pub patterns: String,
}

/// Subagente nuevo.
pub struct AgentForm {
    pub level: Level,
    pub name: String,
    pub description: String,
    /// Solo puede leer y buscar.
    pub readOnly: bool,
}

/// Regla de permisos nueva para un archivo de ajustes.
pub struct PermissionForm {
    pub path: PathBuf,
    pub decision: Decision,
    pub text: String,
}

/// Prueba de qué skill se activa. Al cerrar el diálogo se cancela.
#[derive(Default)]
pub struct TrialForm {
    pub level: usize,
    pub request: String,
    pub job: Option<Job<Choice>>,
    /// Respuesta y archivo de la skill elegida.
    pub result: Option<(Choice, Option<PathBuf>)>,
}

pub enum UpdateState {
    Checking(Receiver<Result<String, UpdateError>>),
    /// Última versión publicada y cómo instalarla, si se puede.
    Done(Result<String, UpdateError>, Option<Edition>),
    /// Al cerrar el diálogo se cancela.
    Downloading {
        version: String,
        edition: Edition,
        job: Download,
    },
}

/// Bloques propios. Hasta guardar se trabaja sobre una copia.
pub struct BlocksForm {
    pub blocks: Vec<OwnBlock>,
    pub selected: usize,
}

impl BlocksForm {
    /// Con `new`, o si no hay ninguno, empieza por uno nuevo.
    pub fn new(saved: &[OwnBlock], new: Option<OwnBlock>) -> Self {
        let mut blocks = saved.to_vec();
        let adding = new.is_some() || blocks.is_empty();
        if adding {
            blocks.push(new.unwrap_or_default());
        }
        let selected = if adding { blocks.len() - 1 } else { 0 };
        Self { blocks, selected }
    }

    /// Los que se guardarían: sin los que se han dejado en blanco.
    pub fn result(&self) -> Vec<OwnBlock> {
        self.blocks.iter().map(OwnBlock::trimmed).filter(|block| *block != OwnBlock::default()).collect()
    }
}

pub enum UsageDetail {
    Loading,
    Unknown,
    Known { uses: Vec<Use>, since: Option<SystemTime> },
}

pub enum Dialog {
    Add(AddForm),
    Name { skill: Skill, name: String, change: NameChange },
    Transfer { skill: Skill, level: usize, moving: bool },
    Delete { skill: Skill },
    Conflicts { skill: Skill, others: Vec<(Skill, Conflict)> },
    Unsaved { leave: Leave },
    ChangedOnDisk,
    Assistant { wishes: String },
    Restore,
    Import(ImportForm),
    Replace(ReplaceForm),
    RestoreBackup(RestoreForm),
    Cleanup(CleanupForm),
    Notes(NotesForm),
    DeleteDocument { document: Document },
    InstallPlugin { plugin: AvailablePlugin },
    Rule(RuleForm),
    Agent(AgentForm),
    Permission(PermissionForm),
    Trial(TrialForm),
    Update(UpdateState),
    Blocks(BlocksForm),
    Export { skill: Skill, files: Vec<(PathBuf, u64)> },
    Tags(TagsForm),
    Usage { skill: Skill, detail: UsageDetail },
    Settings,
    About,
    Licenses,
}

pub enum DialogAction {
    Close,
    /// Los datos se leen del diálogo abierto.
    Create {
        level: Level,
        replace: bool,
    },
    ChooseFile,
    SetTags {
        id: String,
        tags: BTreeSet<String>,
    },
    ApplyName {
        skill: Skill,
        name: String,
        change: NameChange,
    },
    Transfer {
        skill: Skill,
        level: Level,
        moving: bool,
    },
    Delete {
        skill: Skill,
    },
    Discard(Leave),
    StartAssistant {
        wishes: String,
    },
    RestoreVersion,
    Import {
        level: Level,
        replace: bool,
    },
    /// Con los datos del diálogo abierto.
    ReplaceContents,
    Export {
        skill: Skill,
    },
    ReplaceOnDisk,
    ReloadFromDisk,
    SetLanguage(Language),
    SetTheme(ThemeChoice),
    SetCheckUpdates(bool),
    AddProject,
    RemoveProject(PathBuf),
    OpenBackups,
    OpenFolder(PathBuf),
    /// `CLAUDE.md` o nota de la memoria que se quiere cambiar.
    EditNote(PathBuf),
    DeleteDocument(Document),
    CreateRule {
        level: Level,
        name: String,
        patterns: Vec<String>,
    },
    /// Con los datos del diálogo abierto.
    CreateAgent,
    AddPermission {
        path: PathBuf,
        rule: Rule,
    },
    /// Con los datos del diálogo abierto.
    StartTrial,
    CheckUpdates,
    DownloadUpdate,
    OpenReleases,
    /// Para la regla abierta.
    SetRuleFiles(Vec<String>),
    SaveBlocks(Vec<OwnBlock>),
    /// Por su identificador.
    InstallPlugin(String),
    ChooseProjectFolder(String),
    DisableSelected,
    /// Por su archivo.
    ShowSkill(PathBuf),
    RestoreBackup,
}
