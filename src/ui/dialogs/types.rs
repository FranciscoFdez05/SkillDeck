use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::SystemTime;

use crate::core::claude::usage::Use;
use crate::core::cleanup::{Candidate, History};
use crate::core::package::Package;
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::skill::templates::Template;
use crate::core::storage::config::{Language, ThemeChoice};
use crate::core::workspace::{BackupItem, FullBackup, ItemState, Level};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NameChange {
    Duplicate,
    Rename,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    ToGallery,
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
    RestoreBackup(RestoreForm),
    Cleanup(CleanupForm),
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
    Export {
        skill: Skill,
    },
    ReplaceOnDisk,
    ReloadFromDisk,
    SetLanguage(Language),
    SetTheme(ThemeChoice),
    AddProject,
    RemoveProject(PathBuf),
    OpenBackups,
    ChooseProjectFolder(String),
    DisableSelected,
    /// Por su archivo.
    ShowSkill(PathBuf),
    RestoreBackup,
}
