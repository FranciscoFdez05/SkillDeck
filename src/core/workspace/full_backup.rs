//! Copia de seguridad de todas las skills del usuario en un solo `.zip`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::Workspace;
use crate::core::claude::blocks::OwnBlock;
use crate::core::claude::documents;
use crate::core::claude::notes::Place;
use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::{Group, Kind, Origin, Skill};
use crate::core::storage::config::{Config, Language, SortOrder, ThemeChoice};
use crate::core::storage::files;
use crate::core::storage::marks::Mark;

/// Datos de SkillDeck que acompañan a las skills en la copia.
pub(super) const MANIFEST_FILE: &str = "skilldeck.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Manifest {
    pub settings: Option<SavedSettings>,
    /// Ruta real de cada carpeta de `projects`.
    pub projects: BTreeMap<String, PathBuf>,
    /// Por su ruta dentro de la copia.
    pub skills: BTreeMap<String, SavedSkill>,
    /// Bloques propios para `CLAUDE.md` y las reglas.
    pub blocks: Vec<OwnBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSettings {
    pub language: Language,
    pub theme: ThemeChoice,
    pub sortOrder: SortOrder,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedSkill {
    #[serde(flatten)]
    pub mark: Mark,
    pub disabled: bool,
}

impl Workspace {
    /// Guarda en `destination` las skills, comandos, subagentes y bloques del usuario, sin las
    /// skills de Anthropic ni las de plugins. Cada carpeta conserva su sitio dentro de
    /// `.claude`, para poder recuperarla también copiándola. Devuelve cuántas skills guardó, o
    /// `Partial` si la copia se hizo pero hubo que omitir un enlace interno.
    pub fn backupAll(&self, skills: &[Skill], config: &Config, destination: &Path) -> CoreResult<usize> {
        let own: Vec<&Skill> = skills.iter().filter(|skill| skill.group() == Group::Own).collect();
        let agents: Vec<(Option<PathBuf>, PathBuf)> = documents::agents(&self.claudeDir, &config.projects)
            .into_iter()
            .flat_map(|group| {
                let root = match group.place {
                    Place::Project(root) => Some(root),
                    Place::Personal | Place::Unknown(_) => None,
                };
                group.documents.into_iter().map(move |document| (root.clone(), document.path))
            })
            .collect();
        let ofSkills = own.iter().filter_map(|skill| match &skill.origin {
            Origin::Project(root) => Some(root.as_path()),
            _ => None,
        });
        let projects = projectFolders(ofSkills.chain(agents.iter().filter_map(|(root, _)| root.as_deref())));
        // La lista se cierra antes de crear el `.zip`, que podría caer dentro de una skill.
        let mut entries = Vec::new();
        let mut manifest = Manifest {
            settings: Some(SavedSettings {
                language: config.language,
                theme: config.theme,
                sortOrder: config.sortOrder,
            }),
            projects: projects.iter().map(|(root, name)| (name.clone(), root.to_path_buf())).collect(),
            skills: BTreeMap::new(),
            blocks: config.blocks.clone(),
        };
        let mut omitted = None;
        for skill in &own {
            let target = skill.target();
            let inside = self.placeInBackup(skill, &projects)?;
            let saved = SavedSkill { mark: config.marks.of(&skill.id()), disabled: !skill.enabled };
            if saved != SavedSkill::default() {
                manifest.skills.insert(zipName(&inside), saved);
            }
            if skill.kind == Kind::Command {
                entries.push((target.to_path_buf(), inside));
                continue;
            }
            let found = match files::listFiles(target, true) {
                Err(CoreError::Linked(link)) => {
                    omitted.get_or_insert(link);
                    files::listFiles(target, false)?
                }
                other => other?,
            };
            entries.extend(found.into_iter().map(|file| (target.join(&file), inside.join(&file))));
        }
        for (root, path) in &agents {
            let (base, folder) = match root {
                Some(root) => (root.join(".claude"), Path::new("projects").join(&projects[root.as_path()])),
                None => (self.claudeDir.clone(), PathBuf::from("personal")),
            };
            let relative = path.strip_prefix(&base).map_err(|_| CoreError::OutsideRoot(path.clone()))?;
            entries.push((path.clone(), folder.join(".claude").join(relative)));
        }
        write(&manifest, &entries, destination)?;
        match omitted {
            Some(link) => Err(CoreError::Partial(Box::new(CoreError::Linked(link)))),
            None => Ok(own.len()),
        }
    }

    fn placeInBackup(&self, skill: &Skill, projects: &HashMap<&Path, String>) -> CoreResult<PathBuf> {
        let (root, folder) = match &skill.origin {
            Origin::Project(root) => {
                (root.join(".claude"), Path::new("projects").join(&projects[root.as_path()]).join(".claude"))
            }
            Origin::Synced => (self.claudeDir.join("skills").join("synced"), "claude.ai".into()),
            Origin::Personal | Origin::Plugin(_) | Origin::Builtin => {
                (self.claudeDir.clone(), "personal/.claude".into())
            }
        };
        let target = skill.target();
        let relative =
            target.strip_prefix(&root).map_err(|_| CoreError::OutsideRoot(target.to_path_buf()))?;
        Ok(folder.join(relative))
    }
}

/// Carpeta de cada proyecto en la copia. Dos proyectos pueden llamarse igual.
fn projectFolders<'a>(roots: impl Iterator<Item = &'a Path>) -> HashMap<&'a Path, String> {
    let mut folders = HashMap::new();
    let mut used = BTreeSet::new();
    for root in roots {
        if folders.contains_key(root) {
            continue;
        }
        let base = root.file_name().map_or("project".into(), |name| name.to_string_lossy().into_owned());
        let mut name = base.clone();
        let mut number = 2;
        while !used.insert(name.to_lowercase()) {
            name = format!("{base}-{number}");
            number += 1;
        }
        folders.insert(root, name);
    }
    folders
}

fn zipName(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Escribe en un temporal y lo renombra: un fallo no estropea una copia anterior.
fn write(manifest: &Manifest, entries: &[(PathBuf, PathBuf)], destination: &Path) -> CoreResult<()> {
    let failed = |error: io::Error| CoreError::io(destination, error);
    let parent = destination.parent().ok_or_else(|| CoreError::OutsideRoot(destination.to_path_buf()))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(failed)?;
    let mut writer = ZipWriter::new(temporary.as_file_mut());
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let json = serde_json::to_vec_pretty(manifest).map_err(|e| CoreError::io(destination, e))?;
    writer.start_file(MANIFEST_FILE, options).map_err(|e| failed(e.into()))?;
    writer.write_all(&json).map_err(failed)?;
    for (source, inside) in entries {
        let mut file = File::open(source).map_err(|e| CoreError::io(source, e))?;
        writer.start_file(zipName(inside), options).map_err(|e| failed(e.into()))?;
        io::copy(&mut file, &mut writer).map_err(|e| CoreError::io(source, e))?;
    }
    writer.finish().map_err(|e| failed(e.into()))?;
    temporary.persist(destination).map_err(|e| failed(e.error))?;
    Ok(())
}
