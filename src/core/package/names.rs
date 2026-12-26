//! Rutas que se aceptan dentro de un `.zip`.

use std::collections::HashMap;

use super::Limits;

/// Ruta con `/`, o `None` si pudiera salir de su carpeta o Windows la leyera de
/// otra forma. No se corrige nada: una ruta rara invalida el paquete.
pub fn cleanPath(original: &str, limits: &Limits) -> Option<String> {
    let path = original.replace('\\', "/");
    let path = path.strip_suffix('/').unwrap_or(&path);
    let parts: Vec<&str> = path.split('/').collect();
    let valid = parts.len() <= limits.depth
        && path.chars().count() <= limits.pathChars
        && parts.iter().all(|part| isSafePart(part));
    valid.then(|| path.to_owned())
}

fn isSafePart(part: &str) -> bool {
    // Windows quita los puntos y espacios finales, así que `..` también cae aquí.
    let trimmed = !part.is_empty() && !part.ends_with(['.', ' ']) && !part.starts_with(' ');
    // Los caracteres que invierten el texto harían pasar `exe.md` por otra cosa.
    let isBidi = |c| matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let charsOk = !part.chars().any(|c| c.is_control() || isBidi(c) || "<>:\"|?*/\\".contains(c));
    trimmed && charsOk && !isDevice(part)
}

/// `CON`, `nul.txt`, `COM1`... no son archivos en Windows.
fn isDevice(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!((chars.next(), chars.next()), (Some('0'..='9' | '¹' | '²' | '³'), None))
        })
    });
    numbered || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str())
}

/// Rutas ya vistas. Windows no distingue mayúsculas, así que `a` y `A` chocan.
#[derive(Default)]
pub struct KnownPaths {
    /// `true` si es una carpeta.
    seen: HashMap<String, bool>,
}

impl KnownPaths {
    /// Devuelve `false` si choca con otra entrada.
    pub fn add(&mut self, path: &str, isFolder: bool) -> bool {
        let path = path.to_lowercase();
        for (at, _) in path.match_indices('/') {
            if !*self.seen.entry(path[..at].to_owned()).or_insert(true) {
                return false;
            }
        }
        match self.seen.get(&path) {
            Some(&knownFolder) => knownFolder && isFolder,
            None => {
                self.seen.insert(path, isFolder);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::SKILL_LIMITS;

    fn cleanPath(original: &str) -> Option<String> {
        super::cleanPath(original, &SKILL_LIMITS)
    }

    #[test]
    fn acceptsNormalPaths() {
        assert_eq!(cleanPath("a\\b c.md").as_deref(), Some("a/b c.md"));
        assert_eq!(cleanPath("a/.claude-plugin/").as_deref(), Some("a/.claude-plugin"));
        assert_eq!(cleanPath("consola/común.md").as_deref(), Some("consola/común.md"));
    }

    #[test]
    fn rejectsWhatWindowsReadsDifferently() {
        for bad in [
            "",
            "/",
            ".",
            "a//b",
            "a/./b",
            "a/.. /b",
            "NUL",
            "com1.md",
            "LPT¹",
            "a\0b",
            "a?",
            "a\u{202e}dm.exe",
            "\\\\?\\C:\\x",
        ] {
            assert_eq!(cleanPath(bad), None, "{bad:?}");
        }
        assert_eq!(cleanPath(&"a/".repeat(SKILL_LIMITS.depth + 1)), None);
        assert_eq!(cleanPath(&"a".repeat(SKILL_LIMITS.pathChars + 1)), None);
    }
}
