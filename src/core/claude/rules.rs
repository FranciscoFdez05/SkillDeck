//! Reglas de `rules/`: con `paths` en la cabecera, Claude Code solo las lee al
//! trabajar con esos archivos.

use crate::core::skill::frontmatter::{self, FieldValue};

const FIELD: &str = "paths";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// Se lee al empezar cada sesión.
    Always,
    Files(Vec<String>),
    /// Claude Code ignora una cabecera que no entiende y lee siempre la regla.
    Invalid,
}

pub fn scopeOf(text: &str) -> Scope {
    let Ok(fields) = frontmatter::readFields(text) else { return Scope::Invalid };
    let patterns = match fields.into_iter().find(|(key, _)| key == FIELD) {
        None => Vec::new(),
        Some((_, FieldValue::List(items))) => items,
        Some((_, FieldValue::Text(line))) => splitPatterns(&line),
        Some((_, FieldValue::Other)) => return Scope::Invalid,
    };
    if patterns.is_empty() { Scope::Always } else { Scope::Files(patterns) }
}

/// Patrones escritos en varias líneas o separados por comas. Las comas de
/// `*.{ts,tsx}` son parte del patrón.
pub fn splitPatterns(written: &str) -> Vec<String> {
    let mut depth = 0usize;
    let parts = written.split(|c: char| {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '\n' => depth = 0,
            _ => {}
        }
        c == '\n' || (c == ',' && depth == 0)
    });
    let mut patterns: Vec<String> = Vec::new();
    for part in parts {
        let pattern = withSlashes(part.trim());
        if !pattern.is_empty() && !patterns.contains(&pattern) {
            patterns.push(pattern);
        }
    }
    patterns
}

/// En Windows es fácil escribir `src\**`, pero los patrones usan `/`. En `\[` y
/// `\]`, la barra indica un corchete literal y se conserva.
fn withSlashes(pattern: &str) -> String {
    let mut next = pattern.chars().skip(1);
    pattern
        .chars()
        .map(|c| match (c, next.next()) {
            ('\\', Some('[' | ']')) => c,
            ('\\', _) => '/',
            _ => c,
        })
        .collect()
}

/// Regla con otros patrones; sin ninguno, vale siempre. `None` si la cabecera no
/// se puede cambiar sin tocar lo demás.
pub fn withPatterns(text: &str, patterns: &[String]) -> Option<String> {
    let changed = frontmatter::setList(text, FIELD, patterns)?;
    // Sin campos, la cabecera sobra.
    match frontmatter::splitSections(&changed) {
        Some(sections) if patterns.is_empty() && changed[sections.yaml.clone()].trim().is_empty() => {
            Some(changed[sections.bodyStart..].trim_start_matches('\n').to_owned())
        }
        _ => Some(changed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(patterns: &[&str]) -> Vec<String> {
        patterns.iter().map(|&pattern| pattern.to_owned()).collect()
    }

    #[test]
    fn splitsPatterns() {
        let written = " *.rs, src/**/*.{ts,tsx}\n\nweb\\*.css\n*.rs";
        assert_eq!(splitPatterns(written), list(&["*.rs", "src/**/*.{ts,tsx}", "web/*.css"]));
        assert!(splitPatterns(" ,\n").is_empty());
        assert_eq!(splitPatterns("fotos \\[2024\\]\\**"), list(&["fotos \\[2024\\]/**"]));
    }

    #[test]
    fn readsEveryForm() {
        assert_eq!(scopeOf("# Regla\n"), Scope::Always);
        assert_eq!(scopeOf("---\npaths:\n---\nx"), Scope::Always);
        let expected = Scope::Files(list(&["*.{a,b}", "c/*"]));
        assert_eq!(scopeOf("---\npaths: \"*.{a,b}, c/*\"\n---\nx"), expected);
        assert_eq!(scopeOf("---\npaths:\n  - \"*.{a,b}\"\n  - c/*\n---\nx"), expected);
        // Sin comillas, YAML lee `*.rs` como otra cosa y Claude Code la descarta.
        assert_eq!(scopeOf("---\npaths: *.rs\n---\nx"), Scope::Invalid);
    }

    #[test]
    fn changesOnlyThePatterns() {
        let body = "# Rust\n\nTexto.\n";
        let rust = withPatterns(body, &list(&["*.rs"])).unwrap();
        assert_eq!(rust, format!("---\npaths:\n  - \"*.rs\"\n---\n\n{body}"));
        assert_eq!(withPatterns(&rust, &[]).unwrap(), body);
        let other = "---\npaths: a/*\nnota: b # c\n---\nx\n";
        let changed = withPatterns(other, &list(&["*.rs", "b/*"])).unwrap();
        assert_eq!(changed, "---\npaths:\n  - \"*.rs\"\n  - \"b/*\"\nnota: b # c\n---\nx\n");
        assert_eq!(withPatterns(other, &[]).unwrap(), "---\nnota: b # c\n---\nx\n");
        assert_eq!(withPatterns("---\npaths: [\n---\nx", &list(&["*.rs"])), None);
    }
}
