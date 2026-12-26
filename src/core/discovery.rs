//! Búsqueda de skills y comandos en disco. Solo lee.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::error::CoreError;
use super::files;
use super::frontmatter;
use super::overrides::{self, OverrideSet};
use super::skill::{Kind, Origin, Skill};

const PREVIEW_LINES: usize = 16;
const PREVIEW_COLUMNS: usize = 160;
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
    scanPlugins(claudeDir, &mut result);
    result
}

fn sortedEntries(folder: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    entries.sort();
    entries
}

fn fileName(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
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
        for folder in sortedEntries(&bucket) {
            skills.extend(readSkill(&folder, &Origin::Synced, "anthropic-skills:"));
        }
    }
}

/// Skill de una carpeta, si contiene `SKILL.md`.
fn readSkill(folder: &Path, origin: &Origin, prefix: &str) -> Option<Skill> {
    let file = folder.join("SKILL.md");
    if !file.is_file() {
        return None;
    }
    Some(build(file, folder.to_path_buf(), fileName(folder), Kind::Skill, origin, prefix))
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
            skills.push(build(path, folder.to_path_buf(), parts.join(":"), Kind::Command, origin, prefix));
        }
    }
}

fn build(file: PathBuf, folder: PathBuf, key: String, kind: Kind, origin: &Origin, prefix: &str) -> Skill {
    let text = fs::read(&file).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let metadata = frontmatter::readMetadata(&text);
    let body = frontmatter::bodyOf(&text);
    // Los comandos no admiten el campo `name`.
    let name = metadata.name.filter(|_| kind == Kind::Skill).unwrap_or_else(|| key.clone());
    let description = metadata
        .description
        .or_else(|| body.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_owned))
        .unwrap_or_default();
    // Las versiones recientes no repiten el prefijo si `name` ya lo lleva.
    let command = if name.starts_with(prefix) { format!("/{name}") } else { format!("/{prefix}{name}") };
    Skill {
        origin: origin.clone(),
        kind,
        command,
        description: description.split_whitespace().collect::<Vec<_>>().join(" "),
        modified: fs::metadata(&file).and_then(|m| m.modified()).ok(),
        enabled: true,
        linked: files::isLink(match kind {
            Kind::Skill => &folder,
            Kind::Command => &file,
        }),
        invalidFrontmatter: metadata.invalid,
        preview: text
            .trim_start_matches('\u{feff}')
            .lines()
            .take(PREVIEW_LINES)
            .map(|line| line.chars().take(PREVIEW_COLUMNS).collect())
            .collect(),
        key,
        name,
        file,
        folder,
    }
}

fn scanPlugins(claudeDir: &Path, result: &mut Scan) {
    let pluginsDir = claudeDir.join("plugins");
    let enabledPlugins = overrides::readSettings(&overrides::userFile(claudeDir))
        .ok()
        .flatten()
        .and_then(|settings| settings.get("enabledPlugins").cloned())
        .unwrap_or(Value::Null);

    let installed = pluginsDir.join("installed_plugins.json");
    if installed.exists() {
        match fs::read(&installed).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) {
            Some(value) => {
                for (id, entries) in value["plugins"].as_object().into_iter().flatten() {
                    let mut paths: Vec<PathBuf> = entries
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|entry| entry["installPath"].as_str().map(PathBuf::from))
                        .collect();
                    paths.sort();
                    paths.dedup();
                    let enabled = enabledPlugins[id.as_str()] != Value::Bool(false);
                    let fallback = id.split('@').next().unwrap_or(id);
                    for path in paths {
                        scanPlugin(&path, fallback, enabled, &mut result.skills);
                    }
                }
            }
            None => result.warnings.push(CoreError::InvalidSettings {
                path: installed,
                detail: "plugins".to_owned(),
            }),
        }
    }
    // Plugins sincronizados desde claude.ai: synced/<cuenta>/<plugin>.
    for bucket in sortedEntries(&pluginsDir.join("synced")) {
        for folder in sortedEntries(&bucket) {
            if folder.is_dir() {
                scanPlugin(&folder, &fileName(&folder), true, &mut result.skills);
            }
        }
    }
}

fn scanPlugin(root: &Path, fallbackName: &str, enabled: bool, skills: &mut Vec<Skill>) {
    let manifest = fs::read(root.join(".claude-plugin").join("plugin.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let name = manifest.as_ref().and_then(|m| m["name"].as_str()).unwrap_or(fallbackName).to_owned();
    let origin = Origin::Plugin(name.clone());
    let prefix = format!("{name}:");
    let first = skills.len();
    skills.extend(readSkill(root, &origin, &prefix));
    for folder in sortedEntries(&root.join("skills")) {
        skills.extend(readSkill(&folder, &origin, &prefix));
    }
    scanCommands(&root.join("commands"), &[], &origin, &prefix, skills);
    for skill in &mut skills[first..] {
        skill.enabled = enabled;
    }
}
