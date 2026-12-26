//! Copias de seguridad previas a cualquier cambio.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{CoreError, CoreResult};
use crate::core::storage::files;

pub const INFO_FILE: &str = "backup.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub source: PathBuf,
    pub reason: String,
    pub createdAt: String,
    /// Solo en las versiones que guarda el usuario; las copias automáticas no lo llevan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}

/// Número y nota de una versión guardada a mano.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Label {
    pub number: u32,
    pub note: String,
}

/// FNV-1a: estable entre versiones, para que cada ruta tenga siempre la misma carpeta.
fn pathHash(path: &Path) -> u64 {
    path.to_string_lossy()
        .to_lowercase()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}

/// Carpeta que reúne las copias de una ruta.
pub fn folderFor(dataDir: &Path, source: &Path) -> PathBuf {
    let label: String = source
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(40)
        .collect();
    dataDir.join("backups").join(format!("{label}-{:016x}", pathHash(source)))
}

/// Copia `source` y devuelve la carpeta de la copia.
pub fn save(dataDir: &Path, source: &Path, reason: &str) -> CoreResult<PathBuf> {
    write(dataDir, source, reason, None)
}

/// Guarda `source` como versión numerada, a continuación de la última.
pub fn saveVersion(dataDir: &Path, source: &Path, note: &str) -> CoreResult<()> {
    let last = history(dataDir, source).iter().filter_map(Version::number).max().unwrap_or(0);
    let label = Label { number: last + 1, note: note.trim().to_owned() };
    write(dataDir, source, "version", Some(label)).map(|_| ())
}

fn write(dataDir: &Path, source: &Path, reason: &str, label: Option<Label>) -> CoreResult<PathBuf> {
    let now = chrono::Local::now();
    let base = folderFor(dataDir, source);
    let stamp = now.format("%Y%m%d-%H%M%S-%3f").to_string();
    let mut folder = base.join(&stamp);
    let mut attempt = 1;
    while folder.exists() {
        folder = base.join(format!("{stamp}-{attempt}"));
        attempt += 1;
    }
    fs::create_dir_all(&folder).map_err(|e| CoreError::io(&folder, e))?;
    let content = folder.join("content");
    files::copyTree(source, &content.join(source.file_name().unwrap_or_default()), false)?;
    let info = BackupInfo {
        source: source.to_path_buf(),
        reason: reason.to_owned(),
        createdAt: now.to_rfc3339(),
        label,
    };
    let json = serde_json::to_vec_pretty(&info).map_err(|e| CoreError::io(&folder, e))?;
    files::writeAtomic(&folder.join(INFO_FILE), &json)?;
    Ok(folder)
}

/// Versión anterior de una skill.
#[derive(Debug, Clone)]
pub struct Version {
    pub info: BackupInfo,
    /// Copia de la carpeta de la skill, o del archivo del comando.
    pub content: PathBuf,
}

impl Version {
    pub fn number(&self) -> Option<u32> {
        self.info.label.as_ref().map(|label| label.number)
    }
}

/// De dónde venía una skill antes de cambiar de nombre o de lugar.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviousPath {
    source: PathBuf,
    movedAt: String,
}

const PREVIOUS_FILE: &str = "previous.json";

/// Une el historial de `old` al de `new` tras un cambio de ruta.
pub fn continueHistory(dataDir: &Path, old: &Path, new: &Path) -> CoreResult<()> {
    let path = folderFor(dataDir, new).join(PREVIOUS_FILE);
    let previous = PreviousPath { source: old.to_path_buf(), movedAt: chrono::Local::now().to_rfc3339() };
    let json = serde_json::to_vec_pretty(&previous).map_err(|e| CoreError::io(&path, e))?;
    files::writeAtomic(&path, &json)
}

/// Versiones guardadas de una ruta, de la más reciente a la más antigua.
pub fn history(dataDir: &Path, source: &Path) -> Vec<Version> {
    let mut versions = Vec::new();
    let mut visited: Vec<PathBuf> = Vec::new();
    let mut next = Some((source.to_path_buf(), None));
    while let Some((path, limit)) = next.take() {
        let folder = folderFor(dataDir, &path);
        if visited.contains(&folder) {
            break;
        }
        versions.extend(versionsIn(&folder).into_iter().filter(|version| {
            // Después de mudarse, esa ruta puede ser ya de otra skill.
            limit.is_none_or(|limit| parseTime(&version.info.createdAt).is_some_and(|time| time <= limit))
        }));
        next = fs::read(folder.join(PREVIOUS_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<PreviousPath>(&bytes).ok())
            .and_then(|previous| Some((previous.source, Some(parseTime(&previous.movedAt)?))));
        visited.push(folder);
    }
    versions.sort_by_key(|version| std::cmp::Reverse(parseTime(&version.info.createdAt)));
    versions
}

fn parseTime(text: &str) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    chrono::DateTime::parse_from_rfc3339(text).ok()
}

impl BackupInfo {
    pub fn time(&self) -> Option<std::time::SystemTime> {
        parseTime(&self.createdAt).map(Into::into)
    }
}

fn versionsIn(folder: &Path) -> Vec<Version> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| {
            let info = fs::read(entry.path().join(INFO_FILE)).ok()?;
            let info: BackupInfo = serde_json::from_slice(&info).ok()?;
            let content = fs::read_dir(entry.path().join("content")).ok()?.flatten().next()?.path();
            Some(Version { info, content })
        })
        .collect()
}
