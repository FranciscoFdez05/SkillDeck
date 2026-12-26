use std::path::{Path, PathBuf};

use crate::core::skill::Origin;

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

    pub(super) fn project(&self) -> Option<&Path> {
        match self {
            Self::Personal => None,
            Self::Project(root) => Some(root),
        }
    }
}
