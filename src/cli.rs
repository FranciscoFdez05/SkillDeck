//! Argumentos y carpetas de arranque.

use std::path::PathBuf;

use skilldeck::ui::app::Paths;

/// Carpetas de Claude Code y de SkillDeck. Se pueden cambiar con
/// `--claude-dir` y `--data-dir`, por ejemplo para probar sin tocar las reales.
pub fn findPaths() -> Option<Paths> {
    let home = std::env::home_dir();
    let mut claudeDir =
        std::env::var_os("CLAUDE_CONFIG_DIR").filter(|value| !value.is_empty()).map(PathBuf::from);
    let mut dataDir = std::env::var_os("LOCALAPPDATA").map(|root| PathBuf::from(root).join("SkillDeck"));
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
