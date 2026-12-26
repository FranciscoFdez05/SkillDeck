//! Cambios sobre las skills. Todos hacen antes una copia de seguridad.

use std::fs;
use std::path::{Path, PathBuf};

use super::backup;
use super::error::{CoreError, CoreResult};
use super::files;
use super::frontmatter;
use super::names::validateName;
use super::overrides;
use super::skill::{Kind, Origin, Skill};

pub type TrashFn = fn(&Path) -> Result<(), String>;

/// Nivel en el que se puede escribir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Level {
    Personal,
    Project(PathBuf),
}

impl Level {
    pub fn of(origin: &Origin) -> Option<Self> {
        match origin {
            Origin::Personal => Some(Self::Personal),
            Origin::Project(root) => Some(Self::Project(root.clone())),
            Origin::Synced | Origin::Plugin(_) => None,
        }
    }

    fn project(&self) -> Option<&Path> {
        match self {
            Self::Personal => None,
            Self::Project(root) => Some(root),
        }
    }
}

pub struct Workspace {
    pub claudeDir: PathBuf,
    pub dataDir: PathBuf,
    pub trash: TrashFn,
}

pub fn systemTrash(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|error| error.to_string())
}

pub fn newSkillText(name: &str, description: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: {}\n---\n\n# {name}\n\n",
        frontmatter::quoteScalar(description)
    )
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

    pub fn create(&self, level: &Level, name: &str, text: &str) -> CoreResult<PathBuf> {
        validateName(name)?;
        let folder = self.pathFor(level, Kind::Skill, name)?;
        if fs::symlink_metadata(&folder).is_ok() {
            return Err(CoreError::AlreadyExists(folder));
        }
        let file = folder.join("SKILL.md");
        files::writeAtomic(&file, text.as_bytes())?;
        Ok(file)
    }

    /// Guarda el texto del editor. `loaded` es el contenido que se abrió: si el
    /// archivo ha cambiado desde entonces, no lo pisa salvo con `force`.
    /// Devuelve el contenido escrito.
    pub fn saveText(&self, skill: &Skill, loaded: &str, edited: &str, force: bool) -> CoreResult<String> {
        writableLevel(skill)?;
        let contents = files::restoreLineEndings(loaded, edited);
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
    fn renamedKey(skill: &Skill, newName: &str) -> String {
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
        self.carryDisabled(skill, level, &skill.key, all)
            .map_err(|error| CoreError::Partial(Box::new(error)))
    }

    pub fn setEnabled(&self, skill: &Skill, enabled: bool) -> CoreResult<()> {
        let level = writableLevel(skill)?;
        overrides::setEnabled(&self.claudeDir, &self.dataDir, level.project(), &skill.key, enabled)
    }

    /// Una skill desactivada sigue desactivada tras cambiar de nombre o de nivel.
    fn carryDisabled(&self, skill: &Skill, level: &Level, newKey: &str, all: &[Skill]) -> CoreResult<()> {
        if skill.enabled {
            return Ok(());
        }
        overrides::setEnabled(&self.claudeDir, &self.dataDir, level.project(), newKey, false)?;
        let keyStillUsed = all.iter().any(|other| {
            other.key == skill.key && other.target() != skill.target() && !other.isReadOnly()
        });
        if !keyStillUsed {
            overrides::setEnabled(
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
