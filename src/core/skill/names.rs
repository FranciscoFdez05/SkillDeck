//! Validación de los nombres que acaban siendo carpetas o archivos.

use crate::core::error::{CoreError, CoreResult};

pub const MAX_NAME_CHARS: usize = 64;

/// Claude Code nunca carga una skill propia con estos nombres, y "synced" es la
/// carpeta donde descarga las skills de claude.ai.
const CLAUDE_NAMES: [&str; 5] = ["ship", "ship-local", "steward", "synced", "anthropic-skills"];

const DEVICE_NAMES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// Acepta minúsculas, números y guiones: sin separadores, puntos ni nombres de
/// dispositivo de Windows, así que nunca puede salir de su carpeta.
pub fn validateName(name: &str) -> CoreResult<()> {
    let charsOk = name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if name.is_empty()
        || name.len() > MAX_NAME_CHARS
        || !charsOk
        || name.starts_with('-')
        || name.ends_with('-')
    {
        return Err(CoreError::InvalidName);
    }
    let numberedDevice = name.len() == 4
        && (name.starts_with("com") || name.starts_with("lpt"))
        && name.ends_with(|c: char| c.is_ascii_digit());
    if numberedDevice || DEVICE_NAMES.contains(&name) || CLAUDE_NAMES.contains(&name) {
        return Err(CoreError::ReservedName);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptsNormalNames() {
        for name in ["release", "a", "skill-2", "0-a"] {
            assert!(validateName(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn rejectsNamesThatEscapeOrBreakWindows() {
        let long = "a".repeat(MAX_NAME_CHARS + 1);
        for name in [
            "",
            "..",
            ".",
            "a/b",
            "a\\b",
            "../x",
            "C:x",
            "a b",
            "A",
            "ñ",
            "a.",
            "-a",
            "a-",
            "con",
            "nul",
            "com1",
            "lpt9",
            "synced",
            "ship",
            "anthropic-skills",
            "a:b",
            "a\0",
            long.as_str(),
        ] {
            assert!(validateName(name).is_err(), "{name:?}");
        }
    }
}
