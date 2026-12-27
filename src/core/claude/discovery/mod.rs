//! Búsqueda de skills y comandos en disco. Solo lee.

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::claude::settings::OverrideSet;
use crate::core::error::CoreError;
use crate::core::skill::{Kind, Origin, Skill};
use crate::core::storage::files;

mod plugins;
mod reader;
mod synced;

pub use plugins::PluginFolder;
use reader::{buildSkill, fileName, readSkill};

const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone)]
pub struct Locations {
    /// `~/.claude` o la carpeta de `CLAUDE_CONFIG_DIR`.
    pub claudeDir: PathBuf,
    pub projects: Vec<PathBuf>,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub skills: Vec<Skill>,
    pub warnings: Vec<CoreError>,
}

pub fn scan(locations: &Locations) -> Scan {
    let mut result = Scan::default();
    let claudeDir = &locations.claudeDir;

    let personal = OverrideSet::load(claudeDir, None, &mut result.warnings);
    scanLevel(claudeDir, &Origin::Personal, &personal, &mut result.skills);
    for project in &locations.projects {
        // La carpeta del usuario no es un proyecto: repetiría las personales.
        if project.join(".claude") == *claudeDir {
            continue;
        }
        let projectOverrides = OverrideSet::load(claudeDir, Some(project), &mut result.warnings);
        let origin = Origin::Project(project.clone());
        scanLevel(&project.join(".claude"), &origin, &projectOverrides, &mut result.skills);
    }
    scanSynced(claudeDir, &mut result.skills);
    plugins::scanPlugins(claudeDir, &mut result);
    result
}

/// Plugins instalados, con su carpeta.
pub fn pluginFolders(claudeDir: &Path) -> Vec<PluginFolder> {
    plugins::findPlugins(claudeDir, &mut Vec::new())
}

fn sortedEntries(folder: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    entries.sort();
    entries
}

fn scanLevel(base: &Path, origin: &Origin, levelOverrides: &OverrideSet, skills: &mut Vec<Skill>) {
    for folder in sortedEntries(&base.join("skills")) {
        let key = fileName(&folder);
        if key == "synced" || key.starts_with('.') {
            continue;
        }
        if let Some(mut skill) = readSkill(&folder, origin, "") {
            skill.enabled = levelOverrides.isEnabled(&skill.key);
            skills.push(skill);
        }
    }
    let first = skills.len();
    scanCommands(&base.join("commands"), &[], origin, "", skills);
    for skill in &mut skills[first..] {
        skill.enabled = levelOverrides.isEnabled(&skill.key);
    }
}

fn scanSynced(claudeDir: &Path, skills: &mut Vec<Skill>) {
    for bucket in sortedEntries(&claudeDir.join("skills").join("synced")) {
        let uploaded = synced::uploadedByUser(&bucket);
        for folder in sortedEntries(&bucket) {
            if let Some(mut skill) = readSkill(&folder, &Origin::Synced, "anthropic-skills:") {
                skill.fromAnthropic = !uploaded.contains(&skill.key) && !uploaded.contains(&skill.name);
                skills.push(skill);
            }
        }
    }
}

fn scanCommands(folder: &Path, parents: &[String], origin: &Origin, prefix: &str, skills: &mut Vec<Skill>) {
    if parents.len() > MAX_DEPTH {
        return;
    }
    for path in sortedEntries(folder) {
        if path.is_dir() {
            if !files::isLink(&path) {
                let mut nested = parents.to_vec();
                nested.push(fileName(&path));
                scanCommands(&path, &nested, origin, prefix, skills);
            }
        } else if path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("md")) {
            let mut parts = parents.to_vec();
            parts.push(path.file_stem().unwrap_or_default().to_string_lossy().into_owned());
            skills.push(buildSkill(
                path,
                folder.to_path_buf(),
                parts.join(":"),
                Kind::Command,
                origin,
                prefix,
            ));
        }
    }
}
