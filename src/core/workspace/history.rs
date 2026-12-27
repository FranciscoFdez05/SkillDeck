//! Versiones anteriores de una skill.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Workspace, writableLevel};
use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::{Kind, Skill};
use crate::core::storage::backup::{self, Version};
use crate::core::storage::files;

impl Workspace {
    pub fn history(&self, skill: &Skill) -> Vec<Version> {
        backup::history(&self.dataDir, skill.target())
    }

    /// Guarda el estado actual del disco como versión numerada.
    pub fn saveVersion(&self, skill: &Skill, note: &str) -> CoreResult<()> {
        writableLevel(skill)?;
        backup::saveVersion(&self.dataDir, skill.target(), note)
    }

    /// Última versión que guardó el usuario.
    pub fn latestVersion(&self, skill: &Skill) -> Option<Version> {
        self.history(skill)
            .into_iter()
            .filter(|version| version.number().is_some())
            .max_by_key(Version::number)
    }

    /// Archivos de la versión que hoy faltan o son distintos, relativos a la
    /// carpeta de la skill.
    pub fn changedFiles(&self, skill: &Skill, version: &Version) -> CoreResult<Vec<PathBuf>> {
        let differs = |saved: &Path, current: &Path| -> CoreResult<bool> {
            let bytes = fs::read(saved).map_err(|e| CoreError::io(saved, e))?;
            Ok(fs::read(current).map_or(true, |now| now != bytes))
        };
        if skill.kind == Kind::Command {
            let changed = differs(&version.content, &skill.file)?;
            return Ok(if changed { vec![fileName(&skill.file)] } else { Vec::new() });
        }
        let mut changed = Vec::new();
        for relative in files::listFiles(&version.content, false)? {
            if differs(&version.content.join(&relative), &skill.folder.join(&relative))? {
                changed.push(relative);
            }
        }
        Ok(changed)
    }

    /// Recupera los archivos de una versión, con copia previa del estado
    /// actual. Los archivos añadidos después se quedan como están.
    pub fn restore(&self, skill: &Skill, version: &Version) -> CoreResult<()> {
        writableLevel(skill)?;
        let changed = self.changedFiles(skill, version)?;
        if changed.is_empty() {
            return Ok(());
        }
        backup::save(&self.dataDir, skill.target(), "restore")?;
        for relative in changed {
            let (saved, current) = match skill.kind {
                Kind::Command | Kind::Agent => (version.content.clone(), skill.file.clone()),
                Kind::Skill => (version.content.join(&relative), skill.folder.join(&relative)),
            };
            let bytes = fs::read(&saved).map_err(|e| CoreError::io(&saved, e))?;
            files::writeAtomic(&current, &bytes)?;
        }
        Ok(())
    }
}

fn fileName(path: &Path) -> PathBuf {
    path.file_name().map(PathBuf::from).unwrap_or_default()
}

/// Texto principal (`SKILL.md` o el comando) de una versión.
pub fn versionText(skill: &Skill, version: &Version) -> CoreResult<String> {
    match skill.kind {
        Kind::Command | Kind::Agent => files::readText(&version.content),
        Kind::Skill => files::readText(&version.content.join(fileName(&skill.file))),
    }
}
