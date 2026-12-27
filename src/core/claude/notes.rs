//! Lo que Claude sabe de cada proyecto: los `CLAUDE.md`, que crea `/init`, y las
//! notas de la memoria automática, que se gestionan con `/memory`. Solo lee.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use super::usage::{Usage, isInside};
use crate::core::storage::files;

/// Registros y líneas que se miran, como mucho, para saber la ruta de un proyecto.
const MAX_LOGS: usize = 5;
const MAX_LINES: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// Lo que vale para todos los proyectos.
    Personal,
    Project(PathBuf),
    /// Carpeta de Claude Code cuyo proyecto no se ha podido averiguar.
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub path: PathBuf,
    pub lines: Vec<String>,
    pub modified: Option<SystemTime>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectNotes {
    pub place: Place,
    /// `CLAUDE.md` y sus variantes.
    pub instructions: Vec<Note>,
    /// Notas de la memoria automática, con el índice primero.
    pub memory: Vec<Note>,
    /// Último `/init` que consta en los registros.
    pub lastInit: Option<SystemTime>,
}

/// Proyectos con algo que enseñar: los que Claude Code ha abierto y los añadidos
/// a SkillDeck. Primero lo personal y después por nombre.
pub fn find(claudeDir: &Path, projects: &[PathBuf], usage: Option<&Usage>) -> Vec<ProjectNotes> {
    let folders = sessionFolders(claudeDir);
    let mut known: Vec<PathBuf> = projects.to_vec();
    known.extend(folders.iter().flat_map(|folder| workingFolders(folder)));

    let mut found: Vec<ProjectNotes> = Vec::new();
    for folder in &folders {
        let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // La memoria es de la raíz del repositorio, aunque la sesión se abra más adentro.
        let root = known.iter().flat_map(|path| path.ancestors()).find(|path| isFolderOf(&name, path));
        let memory = readMemory(&folder.join("memory"));
        found.push(match root {
            Some(root) => project(claudeDir, root, memory, usage),
            None => {
                ProjectNotes { place: Place::Unknown(name), instructions: Vec::new(), memory, lastInit: None }
            }
        });
    }
    for root in projects {
        let repeated =
            |other: &ProjectNotes| matches!(&other.place, Place::Project(path) if isSame(path, root));
        if !found.iter().any(repeated) {
            found.push(project(claudeDir, root, Vec::new(), usage));
        }
    }
    found.retain(|notes| {
        !notes.instructions.is_empty() || !notes.memory.is_empty() || notes.lastInit.is_some()
    });
    found.sort_by_key(|notes| match &notes.place {
        Place::Project(root) => root.file_name().unwrap_or_default().to_string_lossy().to_lowercase(),
        Place::Personal | Place::Unknown(_) => String::from(char::MAX),
    });
    if let Some(note) = readNote(claudeDir.join("CLAUDE.md")) {
        let personal = ProjectNotes {
            place: Place::Personal,
            instructions: vec![note],
            memory: Vec::new(),
            lastInit: None,
        };
        found.insert(0, personal);
    }
    found
}

fn project(claudeDir: &Path, root: &Path, memory: Vec<Note>, usage: Option<&Usage>) -> ProjectNotes {
    let inner = root.join(".claude");
    let mut files = vec![root.join("CLAUDE.md"), root.join("CLAUDE.local.md")];
    // En la carpeta del usuario sería el personal, que va aparte.
    if !isSame(&inner, claudeDir) {
        files.push(inner.join("CLAUDE.md"));
    }
    // Los usos van del más reciente al más antiguo.
    let lastInit = usage
        .and_then(|usage| usage.uses.iter().find(|used| used.name == "init" && isSame(used.cwd(), root)))
        .map(|used| used.time());
    ProjectNotes {
        place: Place::Project(root.to_path_buf()),
        instructions: files.into_iter().filter_map(readNote).collect(),
        memory,
        lastInit,
    }
}

pub(super) fn isSame(a: &Path, b: &Path) -> bool {
    isInside(a, b) && isInside(b, a)
}

fn sessionFolders(claudeDir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(claudeDir.join("projects"));
    let mut folders: Vec<PathBuf> = entries
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders
}

/// Claude Code nombra la carpeta con la ruta, cambiando por guiones todo lo que
/// no sean letras sin acento o números. No se puede deshacer, pero sí comparar.
fn isFolderOf(name: &str, path: &Path) -> bool {
    let text = path.to_string_lossy();
    let expected: String = text.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    expected.eq_ignore_ascii_case(name)
}

/// Carpetas de trabajo que constan en los registros de un proyecto.
fn workingFolders(folder: &Path) -> Vec<PathBuf> {
    let logs = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    logs.filter(|path| path.extension().is_some_and(|extension| extension == "jsonl"))
        .take(MAX_LOGS)
        .filter_map(|log| firstWorkingFolder(&log))
        .collect()
}

fn firstWorkingFolder(log: &Path) -> Option<PathBuf> {
    let reader = BufReader::new(fs::File::open(log).ok()?);
    reader.split(b'\n').map_while(Result::ok).take(MAX_LINES).find_map(|line| {
        let entry: Value = serde_json::from_slice(&line).ok()?;
        entry["cwd"].as_str().filter(|cwd| !cwd.is_empty()).map(PathBuf::from)
    })
}

fn readMemory(folder: &Path) -> Vec<Note> {
    let mut notes: Vec<Note> = files::listFiles(folder, false)
        .unwrap_or_default()
        .into_iter()
        .filter(|path| path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("md")))
        .filter_map(|path| readNote(folder.join(path)))
        .collect();
    notes.sort_by_key(|note| note.path != folder.join("MEMORY.md"));
    notes
}

fn readNote(path: PathBuf) -> Option<Note> {
    let bytes = fs::read(&path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let lines = text.trim_start_matches('\u{feff}').lines().map(str::to_owned).collect();
    let modified = fs::metadata(&path).and_then(|metadata| metadata.modified()).ok();
    Some(Note { path, lines, modified })
}
