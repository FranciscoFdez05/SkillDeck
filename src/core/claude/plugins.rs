//! Plugins de Claude Code: los instalados y los de sus catálogos.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde_json::Value;

use super::assistant::AssistantError;
use super::process::communicate;
use super::settings::{readSettings, setMember, userFile};
use crate::core::error::CoreResult;

const FIELD: &str = "enabledPlugins";
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPlugin {
    /// `nombre@catálogo`.
    pub id: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailablePlugin {
    pub id: String,
    pub description: String,
}

fn readJson(path: &Path) -> Value {
    fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

/// Plugins instalados para el usuario. Los de un solo proyecto se activan en los
/// ajustes de ese proyecto y no salen.
pub fn installed(claudeDir: &Path) -> Vec<InstalledPlugin> {
    let list = readJson(&claudeDir.join("plugins").join("installed_plugins.json"));
    let enabled = readSettings(&userFile(claudeDir)).ok().flatten().unwrap_or_default();
    let forUser = |entries: &Value| {
        let mut entries = entries.as_array().into_iter().flatten();
        entries.any(|entry| entry["scope"].as_str().is_none_or(|scope| scope == "user"))
    };
    let plugins = list["plugins"].as_object().into_iter().flatten();
    plugins
        .filter(|(_, entries)| forUser(entries))
        .map(|(id, _)| InstalledPlugin {
            id: id.clone(),
            enabled: enabled[FIELD][id.as_str()] != Value::Bool(false),
        })
        .collect()
}

/// Plugins de los catálogos que Claude Code ya ha descargado, por orden alfabético.
pub fn available(claudeDir: &Path) -> Vec<AvailablePlugin> {
    let catalogs = readJson(&claudeDir.join("plugins").join("known_marketplaces.json"));
    let mut found = Vec::new();
    for (catalog, details) in catalogs.as_object().into_iter().flatten() {
        let Some(folder) = details["installLocation"].as_str() else { continue };
        let list = readJson(&Path::new(folder).join(".claude-plugin").join("marketplace.json"));
        for plugin in list["plugins"].as_array().into_iter().flatten() {
            let id = format!("{}@{catalog}", plugin["name"].as_str().unwrap_or_default());
            if isSafeId(&id) {
                let description = plugin["description"].as_str().unwrap_or_default().to_owned();
                found.push(AvailablePlugin { id, description });
            }
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// El identificador viene de un catálogo ajeno y acaba en una línea de órdenes.
fn isSafeId(id: &str) -> bool {
    id.split_once('@').is_some_and(|(name, catalog)| {
        [name, catalog].iter().all(|part| {
            part.starts_with(|c: char| c.is_ascii_alphanumeric())
                && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
    })
}

pub fn setEnabled(claudeDir: &Path, dataDir: &Path, id: &str, enabled: bool) -> CoreResult<()> {
    setMember(dataDir, &userFile(claudeDir), FIELD, id, Some(&Value::Bool(enabled)))
}

/// Instala un plugin con el propio Claude Code, que hace sus comprobaciones.
/// Espera a que termine: hay que llamarla desde otro hilo.
pub fn install(program: &Path, claudeDir: &Path, workFolder: &Path, id: &str) -> Result<(), AssistantError> {
    if !isSafeId(id) {
        return Err(AssistantError::Failed(id.to_owned()));
    }
    fs::create_dir_all(workFolder).map_err(|error| AssistantError::Failed(error.to_string()))?;
    let mut command = Command::new(program);
    command.args(["plugin", "install", id, "--scope", "user"]).current_dir(workFolder);
    // Solo si es otra carpeta: la variable cambia también dónde se busca la sesión.
    let usual: Option<PathBuf> = std::env::home_dir().map(|home| home.join(".claude"));
    if usual.as_deref() != Some(claudeDir) {
        command.env("CLAUDE_CONFIG_DIR", claudeDir);
    }
    let (output, errors) = communicate(command, String::new(), TIMEOUT, &AtomicBool::new(false))?;
    // Lo que cuenta es que Claude Code lo tenga anotado.
    if installed(claudeDir).iter().any(|plugin| plugin.id == id) {
        return Ok(());
    }
    let detail = if errors.trim().is_empty() { output } else { errors };
    Err(AssistantError::Failed(detail.trim().chars().take(300).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listsAndTogglesPlugins() {
        let temporary = tempfile::tempdir().unwrap();
        let claude = temporary.path().join("claude");
        let catalog = temporary.path().join("catalogo");
        fs::create_dir_all(claude.join("plugins")).unwrap();
        fs::create_dir_all(catalog.join(".claude-plugin")).unwrap();
        let write = |path: PathBuf, value: Value| fs::write(path, value.to_string()).unwrap();
        write(
            claude.join("plugins/installed_plugins.json"),
            serde_json::json!({"plugins": {
                "uno@oficial": [{"scope": "user"}], "dos@oficial": [{"scope": "project"}],
            }}),
        );
        write(
            claude.join("plugins/known_marketplaces.json"),
            serde_json::json!({"oficial": {"installLocation": catalog}}),
        );
        write(
            catalog.join(".claude-plugin/marketplace.json"),
            serde_json::json!({"plugins": [
                {"name": "uno", "description": "Hace algo."}, {"name": "mal & calc"}, {"name": "--mal"},
            ]}),
        );
        assert_eq!(installed(&claude), [InstalledPlugin { id: "uno@oficial".into(), enabled: true }]);
        setEnabled(&claude, &temporary.path().join("data"), "uno@oficial", false).unwrap();
        assert!(!installed(&claude)[0].enabled);
        let expected = AvailablePlugin { id: "uno@oficial".into(), description: "Hace algo.".into() };
        assert_eq!(available(&claude), [expected], "los nombres peligrosos no se ofrecen");
    }
}
