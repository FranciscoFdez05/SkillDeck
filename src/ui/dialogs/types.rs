use std::path::PathBuf;

use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::skill::templates::Template;
use crate::core::storage::config::{Language, ThemeChoice};
use crate::core::workspace::Level;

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

pub enum Dialog {
    New { name: String, description: String, level: usize, template: Template },
    Name { skill: Skill, name: String, change: NameChange },
    Transfer { skill: Skill, level: usize, moving: bool },
    Delete { skill: Skill },
    Conflicts { skill: Skill, others: Vec<(Skill, Conflict)> },
    Unsaved { leave: Leave },
    ChangedOnDisk,
    Assistant { wishes: String },
    Restore,
    Settings,
}

pub enum DialogAction {
    Close,
    Create { name: String, description: String, level: Level, template: Template },
    ApplyName { skill: Skill, name: String, change: NameChange },
    Transfer { skill: Skill, level: Level, moving: bool },
    Delete { skill: Skill },
    Discard(Leave),
    StartAssistant { wishes: String },
    RestoreVersion,
    ReplaceOnDisk,
    ReloadFromDisk,
    SetLanguage(Language),
    SetTheme(ThemeChoice),
    AddProject,
    RemoveProject(PathBuf),
    OpenBackups,
}
