//! Copias de seguridad previas a cualquier cambio.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{CoreError, CoreResult};
use crate::core::storage::files;

pub const INFO_FILE: &str = "backup.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub source: PathBuf,
    pub reason: String,
    pub createdAt: String,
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
    let info =
        BackupInfo { source: source.to_path_buf(), reason: reason.to_owned(), createdAt: now.to_rfc3339() };
    let json = serde_json::to_vec_pretty(&info).map_err(|e| CoreError::io(&folder, e))?;
    files::writeAtomic(&folder.join(INFO_FILE), &json)?;
    Ok(folder)
}
