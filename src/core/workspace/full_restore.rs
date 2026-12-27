//! Lectura y restauración de la copia de todas las skills. Leer no escribe nada:
//! lo que se enseña es lo que después se restaura.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf, Prefix};

use super::full_backup::{MANIFEST_FILE, Manifest, SavedSettings, SavedSkill};
use super::{Level, Workspace};
use crate::core::claude::blocks::OwnBlock;
use crate::core::claude::settings;
use crate::core::error::{CoreError, CoreResult};
use crate::core::package::{self, BACKUP_LIMITS, MAIN_FILE, PackageFile, PackageProblem, Risk};
use crate::core::skill::Kind;
use crate::core::storage::files;

/// Skill, comando o subagente de una copia.
pub struct BackupItem {
    /// Carpeta del proyecto dentro de la copia; `None` si es personal.
    pub project: Option<String>,
    pub kind: Kind,
    pub key: String,
    pub risks: Vec<Risk>,
    pub saved: SavedSkill,
    /// Un comando o un subagente tiene un solo archivo, guardado como `SKILL.md`.
    files: Vec<PackageFile>,
}

pub struct FullBackup {
    pub items: Vec<BackupItem>,
    /// Dónde estaba cada proyecto, si la copia lo dice.
    pub projects: BTreeMap<String, Option<PathBuf>>,
    pub settings: Option<SavedSettings>,
    pub blocks: Vec<OwnBlock>,
    /// `false` en las copias antiguas, que solo llevaban las skills.
    pub hasDetails: bool,
    /// Lleva skills de claude.ai, que solo puede instalar Claude Code.
    pub hasSynced: bool,
    /// Lo que no se reconoce y no se restaura.
    pub ignored: Vec<String>,
}

/// Cómo está hoy en el disco algo de la copia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemState {
    Missing,
    Different,
    Same,
    /// En su sitio hay un enlace, que nunca se reemplaza.
    Linked,
}

pub fn readBackup(path: &Path) -> CoreResult<FullBackup> {
    let size = fs::metadata(path).map_err(|e| CoreError::io(path, e))?.len();
    if size > BACKUP_LIMITS.bytes {
        return Err(PackageProblem::TooBig(BACKUP_LIMITS.bytes).into());
    }
    let bytes = fs::read(path).map_err(|e| CoreError::io(path, e))?;
    Ok(parse(&bytes)?)
}

fn parse(bytes: &[u8]) -> Result<FullBackup, PackageProblem> {
    let mut manifest: Option<Manifest> = None;
    let mut found: BTreeMap<String, BackupItem> = BTreeMap::new();
    let mut hasSynced = false;
    let mut ignored = Vec::new();
    for file in package::unpack(bytes, &BACKUP_LIMITS)? {
        if file.path == MANIFEST_FILE {
            manifest = serde_json::from_slice(&file.contents).ok();
        } else if file.path.starts_with("claude.ai/") {
            hasSynced = true;
        } else if let Some(place) = locate(&file.path) {
            let item = found.entry(place.target).or_insert_with(|| BackupItem {
                project: place.project,
                kind: place.kind,
                key: place.key,
                risks: Vec::new(),
                saved: SavedSkill::default(),
                files: Vec::new(),
            });
            item.files.push(PackageFile { path: place.inside, contents: file.contents });
        } else {
            ignored.push(file.path);
        }
    }
    if found.is_empty() && !hasSynced && manifest.is_none() {
        return Err(PackageProblem::NotBackup);
    }
    let hasDetails = manifest.is_some();
    let mut manifest = manifest.unwrap_or_default();
    let mut items = Vec::new();
    for (target, mut item) in found {
        if !item.files.iter().any(|file| file.path.eq_ignore_ascii_case(MAIN_FILE)) {
            ignored.push(target);
            continue;
        }
        item.risks = package::findRisks(&item.files);
        for risk in &mut item.risks {
            risk.path = match item.kind {
                Kind::Skill => format!("{target}/{}", risk.path),
                Kind::Command | Kind::Agent => target.clone(),
            };
        }
        item.saved = manifest.skills.remove(&target).unwrap_or_default();
        items.push(item);
    }
    let projects = items
        .iter()
        .filter_map(|item| item.project.clone())
        .map(|name| (name.clone(), manifest.projects.remove(&name)))
        .collect();
    Ok(FullBackup {
        items,
        projects,
        settings: manifest.settings,
        blocks: manifest.blocks,
        hasDetails,
        hasSynced,
        ignored,
    })
}

struct Place {
    /// Ruta en la copia de la carpeta de la skill, o del archivo del comando.
    target: String,
    project: Option<String>,
    kind: Kind,
    key: String,
    inside: String,
}

fn locate(path: &str) -> Option<Place> {
    let parts: Vec<&str> = path.split('/').collect();
    let (project, rest) = match &parts[..] {
        ["personal", ".claude", rest @ ..] => (None, rest),
        ["projects", name, ".claude", rest @ ..] => (Some((*name).to_owned()), rest),
        _ => return None,
    };
    match rest {
        // Esa carpeta es de Claude Code, que guarda en ella las de claude.ai.
        ["skills", key, ..] if project.is_none() && key.eq_ignore_ascii_case("synced") => None,
        ["skills", key, inside @ ..] if !inside.is_empty() => Some(Place {
            target: parts[..parts.len() - inside.len()].join("/"),
            project,
            kind: Kind::Skill,
            key: (*key).to_owned(),
            inside: inside.join("/"),
        }),
        [folder @ ("commands" | "agents"), inside @ ..] => Some(Place {
            target: path.to_owned(),
            project,
            kind: if *folder == "agents" { Kind::Agent } else { Kind::Command },
            key: inside.join(":").strip_suffix(".md").filter(|key| !key.is_empty())?.to_owned(),
            inside: MAIN_FILE.to_owned(),
        }),
        _ => None,
    }
}

impl FullBackup {
    /// Carpeta de cada proyecto en este equipo: la que tenía o, si no está, la
    /// de un proyecto conocido con el mismo nombre. Faltan las que haya que elegir.
    pub fn findProjects(&self, known: &[PathBuf]) -> BTreeMap<String, PathBuf> {
        let mut found: BTreeMap<String, PathBuf> = BTreeMap::new();
        for (name, recorded) in &self.projects {
            let same = |other: &&PathBuf| recorded.as_ref().is_some_and(|path| samePath(path, other));
            let original = known
                .iter()
                .find(same)
                .or(recorded.as_ref().filter(|path| isLocal(path)))
                .filter(|path| path.is_dir());
            let byName = || {
                let mut matches = known.iter().filter(|path| {
                    path.file_name().is_some_and(|other| other.eq_ignore_ascii_case(name)) && path.is_dir()
                });
                matches.next().filter(|_| matches.next().is_none())
            };
            if let Some(folder) = original.or_else(byName)
                && !found.values().any(|other| samePath(other, folder))
            {
                found.insert(name.clone(), folder.clone());
            }
        }
        found
    }
}

pub fn samePath(a: &Path, b: &Path) -> bool {
    a.components().eq(b.components()) || a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

/// Una ruta de red escrita en la copia haría que Windows se conectara a ella
/// solo por comprobar si existe.
fn isLocal(path: &Path) -> bool {
    let mut parts = path.components();
    let onDisk = match parts.next() {
        Some(Component::Prefix(prefix)) => matches!(prefix.kind(), Prefix::Disk(_)),
        Some(Component::RootDir) => !cfg!(windows),
        _ => false,
    };
    onDisk && path.is_absolute() && !parts.any(|part| part == Component::ParentDir)
}

impl Workspace {
    pub fn backupItemState(&self, item: &BackupItem, level: &Level) -> ItemState {
        let Ok(destination) = self.pathFor(level, item.kind, &item.key) else { return ItemState::Linked };
        if fs::symlink_metadata(&destination).is_err() {
            return ItemState::Missing;
        }
        if files::isLink(&destination) {
            return ItemState::Linked;
        }
        let isEqual = |path: &Path, file: &PackageFile| fs::read(path).is_ok_and(|now| now == file.contents);
        let same = match item.kind {
            Kind::Command | Kind::Agent => isEqual(&destination, &item.files[0]),
            Kind::Skill => {
                files::listFiles(&destination, false).is_ok_and(|now| now.len() == item.files.len())
                    && item.files.iter().all(|file| isEqual(&destination.join(&file.path), file))
            }
        };
        if same { ItemState::Same } else { ItemState::Different }
    }

    /// Escribe la skill de la copia. Con `replace`, lo que haya va a la papelera
    /// y al historial. Si estaba desactivada, vuelve a quedar desactivada.
    pub fn restoreItem(&self, item: &BackupItem, level: &Level, replace: bool) -> CoreResult<()> {
        let destination = self.pathFor(level, item.kind, &item.key)?;
        let contents: Vec<(&str, &[u8])> = match item.kind {
            Kind::Command | Kind::Agent => vec![("", &item.files[0].contents)],
            Kind::Skill => {
                item.files.iter().map(|file| (file.path.as_str(), file.contents.as_slice())).collect()
            }
        };
        self.placeAt(&destination, &contents, replace)?;
        if item.saved.disabled {
            settings::setEnabled(&self.claudeDir, &self.dataDir, level.project(), &item.key, false)
                .map_err(|error| CoreError::Partial(Box::new(error)))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onlyRecognizesItsOwnFolders() {
        let key = |path: &str| locate(path).map(|place| (place.target, place.key, place.inside));
        let found = |target: &str, key: &str, inside: &str| Some((target.into(), key.into(), inside.into()));
        assert_eq!(
            key("personal/.claude/skills/Uno/a/b.md"),
            found("personal/.claude/skills/Uno", "Uno", "a/b.md")
        );
        let command = "projects/web/.claude/commands/git/ramas.md";
        assert_eq!(key(command), found(command, "git:ramas", "SKILL.md"));
        let agent = "personal/.claude/agents/revision/a.md";
        assert_eq!(key(agent), found(agent, "revision:a", "SKILL.md"));
        assert_eq!(locate(agent).unwrap().kind, Kind::Agent);
        for bad in [
            "personal/.claude/settings.json",
            "personal/.claude/skills/suelto.md",
            "personal/.claude/skills/Synced/x/SKILL.md",
            "personal/.claude/commands/a.txt",
            "personal/.claude/commands/.md",
            "projects/web/src/main.rs",
            "otro/SKILL.md",
        ] {
            assert_eq!(key(bad), None, "{bad}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn ignoresNetworkPaths() {
        assert!(isLocal(Path::new("C:\\proyectos\\web")));
        for bad in ["\\\\servidor\\carpeta", "\\\\?\\UNC\\servidor\\x", "web", "C:web", "C:\\a\\..\\b", "\\a"]
        {
            assert!(!isLocal(Path::new(bad)), "{bad}");
        }
    }
}
