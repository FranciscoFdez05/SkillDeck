//! `skillOverrides` de los `settings.json` de Claude Code. Los cambios se hacen
//! sobre el texto para no reformatear el resto del archivo.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::core::error::{CoreError, CoreResult};
use crate::core::storage::backup;
use crate::core::storage::files;

mod json_edit;

const FIELD: &str = "skillOverrides";

pub fn userFile(claudeDir: &Path) -> PathBuf {
    claudeDir.join("settings.json")
}

pub fn localFile(project: &Path) -> PathBuf {
    project.join(".claude").join("settings.local.json")
}

fn sharedFile(project: &Path) -> PathBuf {
    project.join(".claude").join("settings.json")
}

/// Contenido de un archivo de ajustes; `None` si no existe.
pub fn readSettings(path: &Path) -> CoreResult<Option<Value>> {
    if !path.exists() {
        return Ok(None);
    }
    let text = files::readText(path)?;
    parseSettings(path, &text).map(Some)
}

fn parseSettings(path: &Path, text: &str) -> CoreResult<Value> {
    let invalid = |detail: String| CoreError::InvalidSettings { path: path.to_path_buf(), detail };
    let trimmed = text.trim_start_matches('\u{feff}');
    if trimmed.trim().is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    let value: Value = serde_json::from_str(trimmed).map_err(|e| invalid(e.to_string()))?;
    if !value.is_object() || value.get(FIELD).is_some_and(|v| !v.is_object()) {
        return Err(invalid(FIELD.to_owned()));
    }
    Ok(value)
}

fn overridesIn(value: Option<Value>) -> HashMap<String, String> {
    value
        .as_ref()
        .and_then(|v| v.get(FIELD))
        .and_then(Value::as_object)
        .map(|map| map.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect())
        .unwrap_or_default()
}

/// Valores vigentes en un ámbito, del más prioritario al menos.
#[derive(Debug, Default)]
pub struct OverrideSet {
    layers: Vec<HashMap<String, String>>,
}

impl OverrideSet {
    /// Los archivos ilegibles se ignoran y se devuelven como avisos.
    pub fn load(claudeDir: &Path, project: Option<&Path>, warnings: &mut Vec<CoreError>) -> Self {
        let mut paths = Vec::new();
        if let Some(project) = project {
            paths.push(localFile(project));
            paths.push(sharedFile(project));
        }
        paths.push(userFile(claudeDir));
        let layers = paths
            .iter()
            .map(|path| match readSettings(path) {
                Ok(value) => overridesIn(value),
                Err(error) => {
                    warnings.push(error);
                    HashMap::new()
                }
            })
            .collect();
        Self { layers }
    }

    pub fn isEnabled(&self, key: &str) -> bool {
        self.layers.iter().find_map(|layer| layer.get(key)).is_none_or(|value| value != "off")
    }
}

/// Activa o desactiva `key` en el archivo de su nivel, con copia previa.
pub fn setEnabled(
    claudeDir: &Path,
    dataDir: &Path,
    project: Option<&Path>,
    key: &str,
    enabled: bool,
) -> CoreResult<()> {
    let path = project.map_or_else(|| userFile(claudeDir), localFile);
    if !enabled {
        return write(dataDir, &path, key, Some("off"));
    }
    write(dataDir, &path, key, None)?;
    // Otro archivo menos prioritario puede seguir desactivándola.
    if project.is_some() && !OverrideSet::load(claudeDir, project, &mut Vec::new()).isEnabled(key) {
        write(dataDir, &path, key, Some("on"))?;
    }
    Ok(())
}

fn write(dataDir: &Path, path: &Path, key: &str, value: Option<&str>) -> CoreResult<()> {
    let existing = if path.exists() { Some(files::readText(path)?) } else { None };
    let text = existing.as_deref().unwrap_or("");
    parseSettings(path, text)?;
    let changed = json_edit::setOverride(text, key, value);
    if changed == text {
        return Ok(());
    }
    // Red de seguridad: el resultado tiene que ser JSON válido.
    parseSettings(path, &changed)?;
    if existing.is_some() {
        backup::save(dataDir, path, "settings")?;
    }
    files::writeAtomic(path, changed.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusesInvalidSettings() {
        let temporary = tempfile::tempdir().unwrap();
        let path = userFile(temporary.path());
        for broken in ["{\"a\": 1,}", "[]", "{\"skillOverrides\": 3}"] {
            std::fs::write(&path, broken).unwrap();
            let result = setEnabled(temporary.path(), temporary.path(), None, "x", false);
            assert!(matches!(result, Err(CoreError::InvalidSettings { .. })));
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
        }
    }
}
