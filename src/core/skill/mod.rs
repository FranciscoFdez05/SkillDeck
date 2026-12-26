//! Modelo de una skill o comando.

pub mod frontmatter;
pub mod names;
pub mod precedence;
pub mod review;
pub mod templates;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Personal,
    /// Carpeta raíz del proyecto.
    Project(PathBuf),
    /// Descargadas de claude.ai por Claude Code.
    Synced,
    Plugin(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Skill,
    Command,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub origin: Origin,
    pub kind: Kind,
    /// Nombre de carpeta o, en comandos, ruta con dos puntos (`sub:archivo`).
    /// Es la clave que usa `skillOverrides`.
    pub key: String,
    pub name: String,
    /// Lo que se escribe en Claude Code, con la barra inicial.
    pub command: String,
    pub description: String,
    pub file: PathBuf,
    /// Carpeta de la skill, o la del comando.
    pub folder: PathBuf,
    pub modified: Option<SystemTime>,
    pub enabled: bool,
    pub linked: bool,
    pub invalidFrontmatter: bool,
    pub preview: Vec<String>,
}

impl Skill {
    pub fn isReadOnly(&self) -> bool {
        matches!(self.origin, Origin::Synced | Origin::Plugin(_))
    }

    /// Lo que se copia, mueve o borra: la carpeta entera o el archivo suelto.
    pub fn target(&self) -> &Path {
        match self.kind {
            Kind::Skill => &self.folder,
            Kind::Command => &self.file,
        }
    }

    /// Último tramo del nombre, el que se puede cambiar.
    pub fn shortName(&self) -> &str {
        self.key.rsplit(':').next().unwrap_or(&self.key)
    }

    /// Nombres con los que se puede invocar.
    pub fn answersTo(&self, invocation: &str) -> bool {
        self.key == invocation || self.command.strip_prefix('/') == Some(invocation)
    }
}
