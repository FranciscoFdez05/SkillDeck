use std::path::{Path, PathBuf};

use crate::core::claude::assistant::findClaude;
use crate::core::workspace::{TrashFn, systemTrash};

/// Llamadas al sistema, sustituibles en las pruebas.
#[derive(Clone, Copy)]
pub struct System {
    pub trash: TrashFn,
    pub openFolder: fn(&Path) -> std::io::Result<()>,
    pub pickFolder: fn() -> Option<PathBuf>,
    pub findClaude: fn() -> Option<PathBuf>,
}

impl System {
    pub fn real() -> Self {
        Self {
            trash: systemTrash,
            openFolder: |path| std::process::Command::new("explorer.exe").arg(path).spawn().map(|_| ()),
            pickFolder: || rfd::FileDialog::new().pick_folder(),
            findClaude,
        }
    }
}
