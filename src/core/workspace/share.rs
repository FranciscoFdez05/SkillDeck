//! Importar skills de un archivo y exportarlas en `.zip`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::{Level, Workspace, requireOwned};
use crate::core::error::{CoreError, CoreResult};
use crate::core::package::{self, MAX_BYTES, MAX_FILES, Package, PackageProblem};
use crate::core::skill::draft;
use crate::core::skill::frontmatter;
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

    /// Cambia el texto principal de una skill que ya existe. Los demás archivos
    /// se quedan como están.
    pub fn updateText(&self, skill: &Skill, text: &str) -> CoreResult<()> {
        let (current, readable) = match files::readText(&skill.file) {
            Ok(current) => (current, true),
            // Un archivo dañado también se puede sustituir.
            Err(CoreError::NotUtf8) => (String::new(), false),
            Err(error) => return Err(error),
        };
        let updated = updatedText(skill, &current, &text.replace("\r\n", "\n"))?;
        self.saveText(skill, &current, &updated, !readable).map(|_| ())
    }

    /// Cambia el contenido de una skill por el de un archivo ya revisado. Un
    /// `.zip` sustituye la carpeta entera; lo demás, solo el texto principal.
    pub fn updateFrom(&self, skill: &Skill, package: &Package) -> CoreResult<()> {
        let [main, others @ ..] = &package.files[..] else { return Err(PackageProblem::NoSkill.into()) };
        let text = main.text().ok_or(PackageProblem::NotText)?;
        if !package.wholeFolder || skill.kind != Kind::Skill {
            return self.updateText(skill, text);
        }
        requireOwned(skill)?;
        let current = files::readText(&skill.file).unwrap_or_default();
        let updated = updatedText(skill, &current, text)?;
        let mut contents = vec![(main.path.as_str(), updated.as_bytes())];
        contents.extend(others.iter().map(|file| (file.path.as_str(), file.contents.as_slice())));
        self.placeAt(&skill.folder, &contents, true)
    }

    /// Archivos de la skill que desaparecerían al sustituirla por el paquete.
    pub fn removedBy(&self, skill: &Skill, package: &Package) -> CoreResult<Vec<String>> {
        if !package.wholeFolder || skill.kind != Kind::Skill {
            return Ok(Vec::new());
        }
        let kept: HashSet<String> = package.files.iter().map(|file| file.path.to_lowercase()).collect();
        let current = files::listFiles(&skill.folder, false)?;
        let paths = current.iter().map(|path| path.to_string_lossy().replace('\\', "/"));
        Ok(paths.filter(|path| !kept.contains(&path.to_lowercase())).collect())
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

/// Texto nuevo con el nombre que ya tenía la skill y, si no trae descripción, con
/// la anterior. Un comando no necesita cabecera, así que se deja tal cual.
fn updatedText(skill: &Skill, current: &str, text: &str) -> CoreResult<String> {
    if skill.kind != Kind::Skill {
        return Ok(text.to_owned());
    }
    let old = frontmatter::readMetadata(current);
    let name = old.name.unwrap_or_else(|| skill.shortName().to_owned());
    let trimmed = text.trim_start_matches(|c: char| c == '\u{feff}' || c.is_whitespace());
    let description = frontmatter::readMetadata(trimmed)
        .description
        .or(old.description)
        .unwrap_or_else(|| draft::proposeDescription(text));
    draft::complete(text, &name, &description)
}

fn fileSize(path: &Path) -> CoreResult<u64> {
    Ok(fs::metadata(path).map_err(|e| CoreError::io(path, e))?.len())
}
