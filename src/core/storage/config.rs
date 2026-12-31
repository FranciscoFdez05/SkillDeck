use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::claude::blocks::OwnBlock;
use crate::core::error::{CoreError, CoreResult};
use crate::core::storage::files;
use crate::core::storage::marks::Marks;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    Spanish,
    English,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeChoice {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SortOrder {
    Name,
    Newest,
    MostUsed,
    MostTokens,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub language: Language,
    pub theme: ThemeChoice,
    pub sortOrder: SortOrder,
    pub projects: Vec<PathBuf>,
    /// Buscar una versión nueva al abrir. Se conecta a GitHub, así que se elige.
    pub checkUpdates: bool,
    pub marks: Marks,
    /// Bloques propios para `CLAUDE.md` y las reglas.
    pub blocks: Vec<OwnBlock>,
}

impl Default for Config {
    fn default() -> Self {
        let spanish = sys_locale::get_locale().is_none_or(|locale| locale.starts_with("es"));
        Self {
            language: if spanish { Language::Spanish } else { Language::English },
            theme: ThemeChoice::Light,
            sortOrder: SortOrder::Name,
            projects: Vec::new(),
            checkUpdates: false,
            marks: Marks::default(),
            blocks: Vec::new(),
        }
    }
}

impl Config {
    fn file(dataDir: &Path) -> PathBuf {
        dataDir.join("config.json")
    }

    /// Un archivo dañado se aparta en vez de perderse al guardar.
    pub fn load(dataDir: &Path) -> Self {
        let path = Self::file(dataDir);
        let Ok(bytes) = std::fs::read(&path) else { return Self::default() };
        serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            let _ = std::fs::rename(&path, path.with_extension("json.bad"));
            Self::default()
        })
    }

    pub fn save(&self, dataDir: &Path) -> CoreResult<()> {
        let path = Self::file(dataDir);
        let json = serde_json::to_vec_pretty(self).map_err(|e| CoreError::io(&path, e))?;
        files::writeAtomic(&path, &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn savesLoadsAndKeepsBrokenFiles() {
        let temporary = tempfile::tempdir().unwrap();
        let config = Config { theme: ThemeChoice::Light, projects: vec!["x".into()], ..Config::default() };
        config.save(temporary.path()).unwrap();
        assert_eq!(Config::load(temporary.path()), config);
        std::fs::write(temporary.path().join("config.json"), "{roto").unwrap();
        assert_eq!(Config::load(temporary.path()), Config::default());
        assert!(temporary.path().join("config.json.bad").exists());
    }
}
