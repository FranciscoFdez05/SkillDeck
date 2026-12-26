//! Lectura de un `SKILL.md` o de un comando.

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::skill::{Kind, Origin, Skill, frontmatter};
use crate::core::storage::files;

const PREVIEW_LINES: usize = 24;
const PREVIEW_COLUMNS: usize = 240;

pub(super) fn fileName(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Skill de una carpeta, si contiene `SKILL.md`.
pub(super) fn readSkill(folder: &Path, origin: &Origin, prefix: &str) -> Option<Skill> {
    let file = folder.join("SKILL.md");
    if !file.is_file() {
        return None;
    }
    Some(buildSkill(file, folder.to_path_buf(), fileName(folder), Kind::Skill, origin, prefix))
}

pub(super) fn buildSkill(
    file: PathBuf,
    folder: PathBuf,
    key: String,
    kind: Kind,
    origin: &Origin,
    prefix: &str,
) -> Skill {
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
