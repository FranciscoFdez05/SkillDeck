//! Argumentos y carpetas de arranque.

use std::path::{Path, PathBuf};

use skilldeck::ui::app::Paths;

/// Carpeta de datos: `data` junto al ejecutable en la versión portable, o la
/// del usuario de Windows si no.
fn defaultDataDir(portable: bool, exeDir: Option<&Path>, localAppData: Option<PathBuf>) -> Option<PathBuf> {
    if portable {
        exeDir.map(|folder| folder.join("data"))
    } else {
        localAppData.map(|root| root.join("SkillDeck"))
    }
}

/// Carpetas de Claude Code y de SkillDeck. Se pueden cambiar con
/// `--claude-dir` y `--data-dir`, por ejemplo para probar sin tocar las reales.
pub fn findPaths() -> Option<Paths> {
    let home = std::env::home_dir();
    let mut claudeDir =
        std::env::var_os("CLAUDE_CONFIG_DIR").filter(|value| !value.is_empty()).map(PathBuf::from);
    let exe = std::env::current_exe().ok();
    let localAppData = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let exeDir = exe.as_deref().and_then(Path::parent);
    let mut dataDir = defaultDataDir(cfg!(feature = "portable"), exeDir, localAppData);
    let mut arguments = std::env::args_os().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--claude-dir") => claudeDir = Some(arguments.next()?.into()),
            Some("--data-dir") => dataDir = Some(arguments.next()?.into()),
            _ => {}
        }
    }
    Some(Paths {
        claudeDir: claudeDir.or_else(|| Some(home.as_ref()?.join(".claude")))?,
        dataDir: dataDir?,
        home,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portableKeepsDataNextToTheProgram() {
        let exeDir = Path::new("programa");
        let local = Some(PathBuf::from("local"));
        assert_eq!(
            defaultDataDir(false, Some(exeDir), local.clone()),
            Some(Path::new("local").join("SkillDeck"))
        );
        assert_eq!(defaultDataDir(true, Some(exeDir), local), Some(exeDir.join("data")));
        assert_eq!(defaultDataDir(true, Some(exeDir), None), Some(exeDir.join("data")));
    }
}
