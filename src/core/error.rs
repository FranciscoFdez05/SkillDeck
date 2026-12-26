use std::fmt;
use std::path::{Path, PathBuf};

use crate::core::package::PackageProblem;

/// Errores que la interfaz traduce al idioma elegido.
#[derive(Debug)]
pub enum CoreError {
    Io {
        path: PathBuf,
        detail: String,
    },
    InvalidName,
    ReservedName,
    AlreadyExists(PathBuf),
    ReadOnly,
    Linked(PathBuf),
    ChangedOnDisk,
    NotUtf8,
    InvalidSettings {
        path: PathBuf,
        detail: String,
    },
    OutsideRoot(PathBuf),
    /// No se puede completar la cabecera sin tocar otras líneas.
    HeaderNotEditable,
    Trash(String),
    Package(PackageProblem),
    /// La operación principal terminó, pero falló un paso posterior.
    Partial(Box<CoreError>),
}

pub type CoreResult<T> = Result<T, CoreError>;

impl CoreError {
    pub fn io(path: &Path, error: impl fmt::Display) -> Self {
        Self::Io { path: path.to_path_buf(), detail: error.to_string() }
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for CoreError {}
