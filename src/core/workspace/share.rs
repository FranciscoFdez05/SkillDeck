//! Importar skills de un archivo y exportarlas en `.zip`.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Level, Workspace};
use crate::core::error::{CoreError, CoreResult};
use crate::core::package::{self, MAX_BYTES, MAX_FILES, Package, PackageProblem};
use crate::core::skill::draft;
use crate::core::skill::names::validateName;
use crate::core::skill::{Kind, Skill};
use crate::core::storage::files;

impl Workspace {
    /// Escribe los archivos de un paquete ya revisado y completa su cabecera. No
    /// ejecuta nada. Devuelve la ruta de su `SKILL.md`.
    pub fn import(
        &self,
        package: &Package,
        level: &Level,
        name: &str,
        description: &str,
        replace: bool,
    ) -> CoreResult<PathBuf> {
        validateName(name)?;
        let [main, others @ ..] = &package.files[..] else { return Err(PackageProblem::NoSkill.into()) };
        let text = main.text().ok_or(PackageProblem::NotText)?;
        let completed = draft::complete(text, name, description)?;
        let mut contents = vec![(main.path.as_str(), completed.as_bytes())];
        contents.extend(others.iter().map(|file| (file.path.as_str(), file.contents.as_slice())));
        self.place(level, name, &contents, replace)
    }

    /// Archivos que se exportarían, con su tamaño. Un enlace interno lo impide.
    pub fn exportFiles(&self, skill: &Skill) -> CoreResult<Vec<(PathBuf, u64)>> {
        if skill.kind == Kind::Command {
            return Ok(vec![("SKILL.md".into(), fileSize(&skill.file)?)]);
        }
        let mut found = Vec::new();
        let mut total = 0;
        for relative in files::listFiles(&skill.folder, true)? {
            // El historial de git de la carpeta no forma parte de la skill.
            if relative.starts_with(".git") {
                continue;
            }
            let size = fileSize(&skill.folder.join(&relative))?;
            total += size;
            found.push((relative, size));
        }
        if total > MAX_BYTES {
            return Err(PackageProblem::TooBig(MAX_BYTES).into());
        }
        if found.len() > MAX_FILES {
            return Err(PackageProblem::TooManyFiles(MAX_FILES).into());
        }
        Ok(found)
    }

    /// Guarda la skill en `destination`. Un comando se exporta como skill, que
    /// usa el mismo formato.
    pub fn export(&self, skill: &Skill, destination: &Path) -> CoreResult<()> {
        let mut contents = Vec::new();
        for (relative, _) in self.exportFiles(skill)? {
            let source = match skill.kind {
                Kind::Command | Kind::Agent => skill.file.clone(),
                Kind::Skill => skill.folder.join(&relative),
            };
            contents.push((relative, fs::read(&source).map_err(|e| CoreError::io(&source, e))?));
        }
        let bytes =
            package::build(skill.shortName(), &contents).map_err(|e| CoreError::io(destination, e))?;
        files::writeAtomic(destination, &bytes)
    }
}

fn fileSize(path: &Path) -> CoreResult<u64> {
    Ok(fs::metadata(path).map_err(|e| CoreError::io(path, e))?.len())
}
