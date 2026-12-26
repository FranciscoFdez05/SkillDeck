//! Modelo de una skill o comando.

pub mod draft;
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

/// De quién es la skill, sin importar dónde esté guardada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Personales, de proyectos y las que el usuario subió a claude.ai.
    Own,
    /// Las que Anthropic incluye con Claude.
    Claude,
    Plugin,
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
    /// Viene de Anthropic, no del usuario.
    pub fromAnthropic: bool,
    pub invalidFrontmatter: bool,
    /// Contenido completo del archivo.
    pub lines: Vec<String>,
}

/// Identificador de una skill aunque todavía no esté en el disco.
pub fn skillId(origin: &Origin, kind: Kind, key: &str) -> String {
    let origin = match origin {
        Origin::Personal => "personal".to_owned(),
        Origin::Project(root) => format!("project:{}", root.display()),
        Origin::Synced => "synced".to_owned(),
        Origin::Plugin(name) => format!("plugin:{name}"),
    };
    let kind = match kind {
        Kind::Skill => "skill",
        Kind::Command => "command",
    };
    format!("{origin}|{kind}|{key}")
}

impl Skill {
    /// Identifica la skill entre lecturas del disco. No usa la ruta porque la de
    /// los plugins cambia con cada versión.
    pub fn id(&self) -> String {
        skillId(&self.origin, self.kind, &self.key)
    }

    pub fn group(&self) -> Group {
        match self.origin {
            Origin::Plugin(_) => Group::Plugin,
            Origin::Synced if self.fromAnthropic => Group::Claude,
            _ => Group::Own,
        }
    }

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
