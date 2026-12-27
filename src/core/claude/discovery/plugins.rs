//! Skills y comandos de los plugins instalados.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::reader::{fileName, readSkill};
use super::{Scan, scanCommands, sortedEntries};
use crate::core::claude::settings;
use crate::core::error::CoreError;
use crate::core::skill::{Origin, Skill};

/// Carpeta de un plugin instalado.
pub struct PluginFolder {
    pub folder: PathBuf,
    pub name: String,
    pub enabled: bool,
}

pub(super) fn scanPlugins(claudeDir: &Path, result: &mut Scan) {
    for plugin in findPlugins(claudeDir, &mut result.warnings) {
        scanPlugin(&plugin, &mut result.skills);
    }
}

pub(super) fn findPlugins(claudeDir: &Path, warnings: &mut Vec<CoreError>) -> Vec<PluginFolder> {
    let mut found = Vec::new();
    let pluginsDir = claudeDir.join("plugins");
    let enabledPlugins = settings::readSettings(&settings::userFile(claudeDir))
        .ok()
        .flatten()
        .and_then(|value| value.get("enabledPlugins").cloned())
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
                        found.push(readPlugin(path, fallback, enabled));
                    }
                }
            }
            None => {
                warnings.push(CoreError::InvalidSettings { path: installed, detail: "plugins".to_owned() });
            }
        }
    }
    // Plugins sincronizados desde claude.ai: synced/<cuenta>/<plugin>.
    for bucket in sortedEntries(&pluginsDir.join("synced")) {
        for folder in sortedEntries(&bucket) {
            if folder.is_dir() {
                let fallback = fileName(&folder);
                found.push(readPlugin(folder, &fallback, true));
            }
        }
    }
    found
}

fn readPlugin(root: PathBuf, fallbackName: &str, enabled: bool) -> PluginFolder {
    let manifest = fs::read(root.join(".claude-plugin").join("plugin.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let name = manifest.as_ref().and_then(|m| m["name"].as_str()).unwrap_or(fallbackName).to_owned();
    PluginFolder { folder: root, name, enabled }
}

fn scanPlugin(plugin: &PluginFolder, skills: &mut Vec<Skill>) {
    let PluginFolder { folder: root, name, enabled } = plugin;
    let origin = Origin::Plugin(name.clone());
    let prefix = format!("{name}:");
    let first = skills.len();
    skills.extend(readSkill(root, &origin, &prefix));
    for folder in sortedEntries(&root.join("skills")) {
        skills.extend(readSkill(&folder, &origin, &prefix));
    }
    scanCommands(&root.join("commands"), &[], &origin, &prefix, skills);
    for skill in &mut skills[first..] {
        skill.enabled = *enabled;
    }
}
