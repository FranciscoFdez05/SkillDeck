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
    /// Dentro del propio Claude Code, sin archivo.
    Builtin,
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
    /// Subagente. Solo en las copias: tiene su propia pantalla y no sale en la lista.
    Agent,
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
    /// Otros nombres con los que responde. Solo en las integradas.
    pub aliases: Vec<String>,
    /// Lo que admite detrás del nombre. Solo en las integradas; las demás lo
    /// llevan en su contenido.
    pub arguments: String,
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
        Origin::Builtin => "builtin".to_owned(),
    };
    let kind = match kind {
        Kind::Skill => "skill",
        Kind::Command => "command",
        Kind::Agent => "agent",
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
            Origin::Builtin => Group::Claude,
            Origin::Synced if self.fromAnthropic => Group::Claude,
            _ => Group::Own,
        }
    }

    pub fn isReadOnly(&self) -> bool {
        matches!(self.origin, Origin::Synced | Origin::Plugin(_) | Origin::Builtin)
    }

    /// Las integradas no se pueden abrir, copiar ni exportar.
    pub fn hasFile(&self) -> bool {
        self.origin != Origin::Builtin
    }

    /// Lo que se copia, mueve o borra: la carpeta entera o el archivo suelto.
    pub fn target(&self) -> &Path {
        match self.kind {
            Kind::Skill => &self.folder,
            Kind::Command | Kind::Agent => &self.file,
        }
    }

    /// Último tramo del nombre, el que se puede cambiar.
    pub fn shortName(&self) -> &str {
        self.key.rsplit(':').next().unwrap_or(&self.key)
    }

    /// Nombres con los que se puede invocar.
    pub fn answersTo(&self, invocation: &str) -> bool {
        self.key == invocation
            || self.command.strip_prefix('/') == Some(invocation)
            || self.aliases.iter().any(|alias| alias == invocation)
    }
}
