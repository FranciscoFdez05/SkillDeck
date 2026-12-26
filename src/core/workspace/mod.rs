//! Cambios sobre las skills. Todos hacen antes una copia de seguridad.

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::claude::settings;
use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::frontmatter;
use crate::core::skill::names::validateName;
use crate::core::skill::{Kind, Skill};
use crate::core::storage::backup;
use crate::core::storage::files;
use crate::core::storage::line_endings::restoreLineEndings;

mod full_backup;
mod full_restore;
mod history;
mod level;
mod share;

pub use full_restore::{BackupItem, FullBackup, ItemState, readBackup, samePath};
pub use history::versionText;
pub use level::Level;

pub type TrashFn = fn(&Path) -> Result<(), String>;

pub struct Workspace {
    pub claudeDir: PathBuf,
    pub dataDir: PathBuf,
    pub trash: TrashFn,
}

pub fn systemTrash(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|error| error.to_string())
}

fn writableLevel(skill: &Skill) -> CoreResult<Level> {
    Level::of(&skill.origin).ok_or(CoreError::ReadOnly)
}

/// Un enlace apunta a una carpeta que puede ser de otro sitio: no se mueve ni borra.
fn requireOwned(skill: &Skill) -> CoreResult<Level> {
    if skill.linked {
        return Err(CoreError::Linked(skill.target().to_path_buf()));
    }
    writableLevel(skill)
}

impl Workspace {
    fn base(&self, level: &Level, kind: Kind) -> PathBuf {
        let root = match level {
            Level::Personal => self.claudeDir.clone(),
            Level::Project(root) => root.join(".claude"),
        };
        root.join(match kind {
            Kind::Skill => "skills",
            Kind::Command => "commands",
        })
    }

    /// Ruta de una clave en un nivel, siempre dentro de su carpeta.
    fn pathFor(&self, level: &Level, kind: Kind, key: &str) -> CoreResult<PathBuf> {
        let base = self.base(level, kind);
        let path = match kind {
            Kind::Skill => base.join(key),
            Kind::Command => {
                let mut path = base.clone();
                path.extend(key.split(':'));
                let mut fileName = path.file_name().unwrap_or_default().to_owned();
                fileName.push(".md");
                path.with_file_name(fileName)
            }
        };
        files::ensureInside(&base, &path)?;
        Ok(path)
    }

    /// Skill nueva con solo su `SKILL.md`. Devuelve la ruta de ese archivo.
    pub fn create(&self, level: &Level, name: &str, text: &str, replace: bool) -> CoreResult<PathBuf> {
        self.place(level, name, &[("SKILL.md", text.as_bytes())], replace)
    }

    /// Escribe una skill entera. Si ya hay algo con ese nombre, falla salvo con
    /// `replace`, que guarda una copia y manda lo anterior a la papelera.
    fn place(
        &self,
        level: &Level,
        name: &str,
        contents: &[(&str, &[u8])],
        replace: bool,
    ) -> CoreResult<PathBuf> {
        validateName(name)?;
        let folder = self.pathFor(level, Kind::Skill, name)?;
        self.placeAt(&folder, contents, replace)?;
        Ok(folder.join("SKILL.md"))
    }

    /// Escribe una carpeta, o un archivo suelto si su única ruta está vacía.
    fn placeAt(&self, destination: &Path, contents: &[(&str, &[u8])], replace: bool) -> CoreResult<()> {
        let exists = fs::symlink_metadata(destination).is_ok();
        if exists && !replace {
            return Err(CoreError::AlreadyExists(destination.to_path_buf()));
        }
        if files::isLink(destination) {
            return Err(CoreError::Linked(destination.to_path_buf()));
        }
        let name = destination.file_name().unwrap_or_default();
        // Se prepara aparte: si algo falla, no queda una skill a medias.
        fs::create_dir_all(&self.dataDir).map_err(|e| CoreError::io(&self.dataDir, e))?;
        let staging = tempfile::Builder::new()
            .prefix("import-")
            .tempdir_in(&self.dataDir)
            .map_err(|e| CoreError::io(&self.dataDir, e))?;
        let prepared = staging.path().join(name);
        for (relative, bytes) in contents {
            if relative.is_empty() {
                files::writeAtomic(&prepared, bytes)?;
                continue;
            }
            let path = prepared.join(relative);
            files::ensureInside(&prepared, &path)?;
            files::writeAtomic(&path, bytes)?;
        }
        if !exists {
            return files::copyTree(&prepared, destination, true);
        }
        let saved = backup::save(&self.dataDir, destination, "replace")?;
        (self.trash)(destination).map_err(CoreError::Trash)?;
        if let Err(error) = files::copyTree(&prepared, destination, true) {
            // Se deja como estaba; si tampoco se puede, queda en la papelera.
            let _ = files::copyTree(&saved.join("content").join(name), destination, false);
            return Err(error);
        }
        Ok(())
    }

    /// Guarda el texto del editor. `loaded` es el contenido que se abrió: si el
    /// archivo ha cambiado desde entonces, no lo pisa salvo con `force`.
    /// Devuelve el contenido escrito.
    pub fn saveText(&self, skill: &Skill, loaded: &str, edited: &str, force: bool) -> CoreResult<String> {
        writableLevel(skill)?;
        let contents = restoreLineEndings(loaded, edited);
        if !force {
            let current = files::readText(&skill.file)?;
            if current != loaded {
                return Err(CoreError::ChangedOnDisk);
            }
            if contents == current {
                return Ok(contents);
            }
        }
        if skill.file.exists() {
            backup::save(&self.dataDir, skill.target(), "edit")?;
        }
        files::writeAtomic(&skill.file, contents.as_bytes())?;
        Ok(contents)
    }

    /// Clave con el último tramo cambiado (`sub:a` pasa a `sub:b`).
    pub fn renamedKey(skill: &Skill, newName: &str) -> String {
        match skill.key.rsplit_once(':') {
            Some((parents, _)) => format!("{parents}:{newName}"),
            None => newName.to_owned(),
        }
    }

    /// Texto con `name` actualizado, o `None` si no hay que cambiar nada.
    fn renamedText(skill: &Skill, newName: &str) -> CoreResult<Option<String>> {
        if skill.kind == Kind::Command {
            return Ok(None);
        }
        let text = files::readText(&skill.file)?;
        Ok(frontmatter::replaceField(&text, "name", newName).filter(|changed| *changed != text))
    }

    pub fn duplicate(&self, skill: &Skill, newName: &str) -> CoreResult<()> {
        validateName(newName)?;
        let level = writableLevel(skill)?;
        let text = Self::renamedText(skill, newName)?;
        let destination = self.pathFor(&level, skill.kind, &Self::renamedKey(skill, newName))?;
        files::copyTree(skill.target(), &destination, true)?;
        match text {
            Some(text) => files::writeAtomic(&destination.join("SKILL.md"), text.as_bytes()),
            None => Ok(()),
        }
    }

    pub fn rename(&self, skill: &Skill, newName: &str, all: &[Skill]) -> CoreResult<()> {
        validateName(newName)?;
        let level = requireOwned(skill)?;
        let newKey = Self::renamedKey(skill, newName);
        let destination = self.pathFor(&level, skill.kind, &newKey)?;
        let text = Self::renamedText(skill, newName)?;
        // En Windows, un cambio solo de mayúsculas "existe" pero es el mismo archivo.
        let sameFile = skill.key.eq_ignore_ascii_case(&newKey);
        if !sameFile && fs::symlink_metadata(&destination).is_ok() {
            return Err(CoreError::AlreadyExists(destination));
        }
        backup::save(&self.dataDir, skill.target(), "rename")?;
        if skill.key != newKey {
            fs::rename(skill.target(), &destination).map_err(|e| CoreError::io(skill.target(), e))?;
        }
        let finish = || {
            if let Some(text) = text {
                files::writeAtomic(&destination.join("SKILL.md"), text.as_bytes())?;
            }
            if skill.key != newKey {
                backup::continueHistory(&self.dataDir, skill.target(), &destination)?;
                self.carryDisabled(skill, &level, &newKey, all)?;
            }
            Ok(())
        };
        finish().map_err(|error| CoreError::Partial(Box::new(error)))
    }

    pub fn delete(&self, skill: &Skill) -> CoreResult<()> {
        requireOwned(skill)?;
        backup::save(&self.dataDir, skill.target(), "delete")?;
        (self.trash)(skill.target()).map_err(CoreError::Trash)
    }

    /// Copia a otro nivel. Vale también para skills de solo lectura.
    pub fn copyTo(&self, skill: &Skill, level: &Level) -> CoreResult<()> {
        let destination = self.pathFor(level, skill.kind, &skill.key)?;
        files::copyTree(skill.target(), &destination, true)
    }

    pub fn moveTo(&self, skill: &Skill, level: &Level, all: &[Skill]) -> CoreResult<()> {
        requireOwned(skill)?;
        let source = skill.target();
        let destination = self.pathFor(level, skill.kind, &skill.key)?;
        if fs::symlink_metadata(&destination).is_ok() {
            return Err(CoreError::AlreadyExists(destination));
        }
        backup::save(&self.dataDir, source, "move")?;
        let parent = destination.parent().unwrap_or(&destination);
        fs::create_dir_all(parent).map_err(|e| CoreError::io(parent, e))?;
        if fs::rename(source, &destination).is_err() {
            // Otra unidad: se copia todo y solo entonces se retira el original.
            files::copyTree(source, &destination, true)?;
            (self.trash)(source).map_err(|e| CoreError::Partial(Box::new(CoreError::Trash(e))))?;
        }
        backup::continueHistory(&self.dataDir, source, &destination)
            .and_then(|()| self.carryDisabled(skill, level, &skill.key, all))
            .map_err(|error| CoreError::Partial(Box::new(error)))
    }

    pub fn setEnabled(&self, skill: &Skill, enabled: bool) -> CoreResult<()> {
        let level = writableLevel(skill)?;
        settings::setEnabled(&self.claudeDir, &self.dataDir, level.project(), &skill.key, enabled)
    }

    /// Una skill desactivada sigue desactivada tras cambiar de nombre o de nivel.
    fn carryDisabled(&self, skill: &Skill, level: &Level, newKey: &str, all: &[Skill]) -> CoreResult<()> {
        if skill.enabled {
            return Ok(());
        }
        settings::setEnabled(&self.claudeDir, &self.dataDir, level.project(), newKey, false)?;
        let keyStillUsed = all
            .iter()
            .any(|other| other.key == skill.key && other.target() != skill.target() && !other.isReadOnly());
        if !keyStillUsed {
            settings::setEnabled(
                &self.claudeDir,
                &self.dataDir,
                writableLevel(skill)?.project(),
                &skill.key,
                true,
            )?;
        }
        Ok(())
    }
}
