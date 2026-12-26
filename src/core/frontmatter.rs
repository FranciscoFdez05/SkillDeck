//! Lectura del frontmatter y cambios que solo tocan las líneas editadas.

use yaml_rust2::{Yaml, YamlLoader};

/// Partes de un `SKILL.md`, como intervalos de bytes del texto original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sections {
    /// Contenido entre los dos `---`, sin ellos.
    pub yaml: std::ops::Range<usize>,
    pub bodyStart: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metadata {
    pub name: Option<String>,
    pub description: Option<String>,
    pub hasFrontmatter: bool,
    /// Claude Code carga la skill sin metadatos cuando el YAML no es válido.
    pub invalid: bool,
}

fn isDelimiter(line: &str) -> bool {
    line.trim_end() == "---"
}

/// El frontmatter solo cuenta si `---` es la primera línea.
pub fn splitSections(text: &str) -> Option<Sections> {
    let start = if text.starts_with('\u{feff}') { 3 } else { 0 };
    let mut lines = text[start..].split_inclusive('\n');
    let first = lines.next()?;
    if !isDelimiter(first) {
        return None;
    }
    let yamlStart = start + first.len();
    let mut position = yamlStart;
    for line in lines {
        if isDelimiter(line) {
            return Some(Sections { yaml: yamlStart..position, bodyStart: position + line.len() });
        }
        position += line.len();
    }
    None
}

pub fn bodyOf(text: &str) -> &str {
    match splitSections(text) {
        Some(sections) => &text[sections.bodyStart..],
        None => text.trim_start_matches('\u{feff}'),
    }
}

fn scalarText(value: &Yaml) -> Option<String> {
    match value {
        Yaml::String(text) | Yaml::Real(text) => Some(text.clone()),
        Yaml::Integer(number) => Some(number.to_string()),
        Yaml::Boolean(flag) => Some(flag.to_string()),
        _ => None,
    }
}

pub fn readMetadata(text: &str) -> Metadata {
    let Some(sections) = splitSections(text) else {
        // Un `---` inicial sin cierre es un frontmatter roto, no uno ausente.
        let opened = text.trim_start_matches('\u{feff}').lines().next().is_some_and(isDelimiter);
        return Metadata { hasFrontmatter: opened, invalid: opened, ..Metadata::default() };
    };
    let mut metadata = Metadata { hasFrontmatter: true, ..Metadata::default() };
    match YamlLoader::load_from_str(&text[sections.yaml]) {
        Ok(documents) => match documents.first() {
            None | Some(Yaml::Null) => {}
            Some(document @ Yaml::Hash(_)) => {
                let read = |key: &str| {
                    scalarText(&document[key]).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
                };
                metadata.name = read("name");
                metadata.description = read("description");
            }
            Some(_) => metadata.invalid = true,
        },
        Err(_) => metadata.invalid = true,
    }
    metadata
}

/// Escribe un valor YAML de una línea, con comillas solo si hacen falta.
pub fn quoteScalar(value: &str) -> String {
    let flat = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let roundTrips = YamlLoader::load_from_str(&format!("k: {flat}"))
        .ok()
        .and_then(|documents| documents.into_iter().next())
        .is_some_and(|document| document["k"] == Yaml::String(flat.clone()));
    if roundTrips {
        flat
    } else {
        format!("\"{}\"", flat.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

fn isKeyLine(line: &str, key: &str) -> bool {
    line.strip_prefix(key).is_some_and(|rest| {
        rest.trim_start().strip_prefix(':').is_some_and(|after| {
            after.is_empty() || after.starts_with([' ', '\t', '\r', '\n'])
        })
    })
}

/// Sustituye un campo que ya existe. Devuelve `None` si no está, y no toca
/// ningún byte fuera de las líneas de ese campo.
pub fn replaceField(text: &str, key: &str, value: &str) -> Option<String> {
    let sections = splitSections(text)?;
    let mut position = sections.yaml.start;
    let mut found: Option<std::ops::Range<usize>> = None;
    for line in text[sections.yaml.clone()].split_inclusive('\n') {
        let end = position + line.len();
        match &mut found {
            None if isKeyLine(line, key) => found = Some(position..end),
            // Las líneas con sangría continúan el valor del campo.
            Some(range) if line.starts_with([' ', '\t']) && !line.trim().is_empty() => {
                range.end = end;
            }
            Some(_) => break,
            None => {}
        }
        position = end;
    }
    let range = found?;
    let ending = if text[range.clone()].ends_with("\r\n") { "\r\n" } else { "\n" };
    Some(format!(
        "{}{key}: {}{ending}{}",
        &text[..range.start],
        quoteScalar(value),
        &text[range.end..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readsFields() {
        let metadata = readMetadata("---\nname: a\ndescription: >\n  uno\n  dos\nraro: [1]\n---\nCuerpo");
        assert_eq!(metadata.name.as_deref(), Some("a"));
        assert_eq!(metadata.description.as_deref(), Some("uno dos"));
        assert!(!metadata.invalid);
    }

    #[test]
    fn detectsMissingAndBrokenFrontmatter() {
        assert!(!readMetadata("# Hola\n---\na: b\n---\n").hasFrontmatter);
        assert!(readMetadata("---\nname: a\nsin cierre").invalid);
        assert!(readMetadata("---\ndescription: usa: esto: mal\n---\n").invalid);
        assert!(!readMetadata("---\n---\n").invalid);
    }

    #[test]
    fn replacesOnlyTheRequestedField() {
        let text = "\u{feff}---\r\n# nota\r\nname:   'viejo'  # c\r\nx-raro: {a: 1}\r\nmetadata:\r\n  name: otro\r\n---\r\nname: cuerpo\r\n";
        let changed = replaceField(text, "name", "nuevo").unwrap();
        assert_eq!(changed, text.replace("name:   'viejo'  # c", "name: nuevo"));
    }

    #[test]
    fn replacesMultilineValueAndReportsMissing() {
        let text = "---\ndescription: |\n  uno\n  dos\nname: a\n---\n";
        assert_eq!(replaceField(text, "description", "x").unwrap(), "---\ndescription: x\nname: a\n---\n");
        assert_eq!(replaceField(text, "model", "x"), None);
    }

    #[test]
    fn quotesValuesThatYamlWouldMisread() {
        for value in ["a: b", "true", "12", "# x", "[a]", "dice \"hola\" \\ y: fin", "normal", "- x", "null"] {
            let text = format!("---\ndescription: {}\n---\n", quoteScalar(value));
            let metadata = readMetadata(&text);
            assert_eq!(metadata.description.as_deref(), Some(value));
            assert!(!metadata.invalid);
        }
        assert_eq!(quoteScalar("normal"), "normal");
    }
}
