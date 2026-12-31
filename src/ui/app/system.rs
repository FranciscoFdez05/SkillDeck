use std::path::{Path, PathBuf};

use crate::core::claude::assistant::findClaude;
use crate::core::claude::builtins::{self, LoadFn};
use crate::core::update::{self, CheckFn, DownloadFn, Edition, InstallFn};
use crate::core::workspace::{TrashFn, systemTrash};

/// Llamadas al sistema, sustituibles en las pruebas.
#[derive(Clone, Copy)]
pub struct System {
    pub trash: TrashFn,
    pub openFolder: fn(&Path) -> std::io::Result<()>,
    pub pickFolder: fn() -> Option<PathBuf>,
    /// `.md`, `.txt` o `.zip`.
    pub pickSkill: fn() -> Option<PathBuf>,
    /// Copia de todas las skills.
    pub pickZip: fn() -> Option<PathBuf>,
    /// Recibe el nombre propuesto.
    pub saveZip: fn(&str) -> Option<PathBuf>,
    pub findClaude: fn() -> Option<PathBuf>,
    /// Skills integradas en Claude Code. Recibe una carpeta de trabajo.
    pub loadBuiltins: LoadFn,
    pub checkUpdate: CheckFn,
    /// `None` si no se puede actualizar solo.
    pub edition: fn() -> Option<Edition>,
    pub downloadUpdate: DownloadFn,
    pub installUpdate: InstallFn,
    /// Abre una página en el navegador.
    pub openPage: fn(&str) -> std::io::Result<()>,
}

impl System {
    pub fn real() -> Self {
        Self {
            trash: systemTrash,
            openFolder: |path| std::process::Command::new("explorer.exe").arg(path).spawn().map(|_| ()),
            pickFolder: || rfd::FileDialog::new().pick_folder(),
            pickSkill: || {
                rfd::FileDialog::new().add_filter("MD, TXT, ZIP", &["md", "txt", "zip"]).pick_file()
            },
            pickZip: || rfd::FileDialog::new().add_filter("ZIP", &["zip"]).pick_file(),
            saveZip: |name| {
                rfd::FileDialog::new().add_filter("ZIP", &["zip"]).set_file_name(name).save_file()
            },
            findClaude,
            loadBuiltins: builtins::load,
            checkUpdate: update::latestVersion,
            edition: Edition::current,
            downloadUpdate: update::download,
            installUpdate: update::install,
            openPage: |page| std::process::Command::new("explorer.exe").arg(page).spawn().map(|_| ()),
        }
    }
}
