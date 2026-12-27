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
    if roundTrips { flat } else { format!("\"{}\"", flat.replace('\\', "\\\\").replace('"', "\\\"")) }
}

fn isKeyLine(line: &str, key: &str) -> bool {
    line.strip_prefix(key).is_some_and(|rest| {
        rest.trim_start()
            .strip_prefix(':')
            .is_some_and(|after| after.is_empty() || after.starts_with([' ', '\t', '\r', '\n']))
    })
}

/// Líneas que ocupa un campo de primer nivel, con sus continuaciones.
fn fieldRange(text: &str, sections: &Sections, key: &str) -> Option<std::ops::Range<usize>> {
    let mut position = sections.yaml.start;
    let mut found: Option<std::ops::Range<usize>> = None;
    for line in text[sections.yaml.clone()].split_inclusive('\n') {
        let end = position + line.len();
        match &mut found {
            None if isKeyLine(line, key) => found = Some(position..end),
            None => {}
            // Puede ser un hueco dentro del valor: solo cuenta si luego continúa.
            Some(_) if line.trim().is_empty() => {}
            Some(range) if line.starts_with([' ', '\t']) || line.starts_with("- ") || line.trim() == "-" => {
                range.end = end;
            }
            Some(_) => break,
        }
        position = end;
    }
    found
}

/// Sustituye un campo que ya existe. Devuelve `None` si no está, y no toca
/// ningún byte fuera de las líneas de ese campo.
pub fn replaceField(text: &str, key: &str, value: &str) -> Option<String> {
    replaceLines(text, key, &quoteScalar(value))
}

fn replaceLines(text: &str, key: &str, written: &str) -> Option<String> {
    let range = fieldRange(text, &splitSections(text)?, key)?;
    let ending = if text[range.clone()].ends_with("\r\n") { "\r\n" } else { "\n" };
    Some(format!("{}{key}: {written}{ending}{}", &text[..range.start], &text[range.end..]))
}

/// Valor de un campo tal y como lo puede mostrar un formulario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Text(String),
    List(Vec<String>),
    /// Mapas y listas anidadas: se conservan, pero solo se editan como texto.
    Other,
}

fn fieldValue(value: &Yaml) -> FieldValue {
    match value {
        Yaml::Null => FieldValue::Text(String::new()),
        Yaml::Array(items) => match items.iter().map(scalarText).collect() {
            Some(items) => FieldValue::List(items),
            None => FieldValue::Other,
        },
        other => scalarText(other).map_or(FieldValue::Other, FieldValue::Text),
    }
}

fn loadMap(text: &str) -> Result<Vec<(String, Yaml)>, String> {
    let Some(sections) = splitSections(text) else {
        return if readMetadata(text).invalid { Err("---".to_owned()) } else { Ok(Vec::new()) };
    };
    let documents = YamlLoader::load_from_str(&text[sections.yaml]).map_err(|error| error.to_string())?;
    match documents.into_iter().next() {
        None | Some(Yaml::Null) => Ok(Vec::new()),
        Some(Yaml::Hash(map)) => {
            Ok(map.into_iter().map(|(key, value)| (scalarText(&key).unwrap_or_default(), value)).collect())
        }
        Some(_) => Err("campo: valor".to_owned()),
    }
}

/// Campos en el orden del archivo, o el motivo por el que el YAML no es válido.
pub fn readFields(text: &str) -> Result<Vec<(String, FieldValue)>, String> {
    Ok(loadMap(text)?.iter().map(|(key, value)| (key.clone(), fieldValue(value))).collect())
}

/// Cambia, añade o quita (con `items` vacío) un campo con una lista, un valor por
/// línea. Como `setField`, devuelve `None` si no puede conservar el resto.
pub fn setList(text: &str, key: &str, items: &[String]) -> Option<String> {
    let before = loadMap(text).ok()?;
    let exists = before.iter().any(|(name, _)| name == key);
    let sections = splitSections(text);
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut written = String::new();
    if !items.is_empty() {
        written = format!("{key}:{ending}");
        for item in items {
            let quoted = item.replace('\\', "\\\\").replace('"', "\\\"");
            written.push_str(&format!("  - \"{quoted}\"{ending}"));
        }
    }
    let changed = match sections {
        Some(sections) => {
            let end = sections.yaml.end;
            let range = if exists { fieldRange(text, &sections, key)? } else { end..end };
            format!("{}{written}{}", &text[..range.start], &text[range.end..])
        }
        None if items.is_empty() => return Some(text.to_owned()),
        None => format!("---{ending}{written}---{ending}{ending}{text}"),
    };
    // Comprobación final: solo ha cambiado ese campo y se lee lo que se pidió.
    let after = loadMap(&changed).ok()?;
    let others = |fields: &[(String, Yaml)]| -> Vec<(String, Yaml)> {
        fields.iter().filter(|(name, _)| name != key).cloned().collect()
    };
    let read = after.iter().find(|(name, _)| name == key).map(|(_, value)| fieldValue(value));
    let expected = (!items.is_empty()).then(|| FieldValue::List(items.to_vec()));
    (others(&before) == others(&after) && read == expected).then_some(changed)
}

/// Cómo se escribe un valor nuevo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Texto, con comillas si YAML lo leería como otra cosa.
    Text,
    /// Sin comillas: `true`, `false` y valores fijos.
    Plain,
}

/// Cambia, añade o quita (con `value` vacío) un campo. Devuelve `None` si no
/// puede garantizar que el resto queda igual, por ejemplo con YAML no válido.
pub fn setField(text: &str, key: &str, value: &str, style: Style) -> Option<String> {
    let before = loadMap(text).ok()?;
    let exists = before.iter().any(|(name, _)| name == key);
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let written = if style == Style::Plain { value.clone() } else { quoteScalar(&value) };
    let changed = if value.is_empty() {
        if !exists {
            return Some(text.to_owned());
        }
        let range = fieldRange(text, &splitSections(text)?, key)?;
        format!("{}{}", &text[..range.start], &text[range.end..])
    } else if exists {
        replaceLines(text, key, &written)?
    } else if let Some(sections) = splitSections(text) {
        let ending = if text[..sections.yaml.start].ends_with("\r\n") { "\r\n" } else { "\n" };
        let at = sections.yaml.end;
        format!("{}{key}: {written}{ending}{}", &text[..at], &text[at..])
    } else {
        format!("---\n{key}: {written}\n---\n\n{text}")
    };

    // Comprobación final: solo ha cambiado ese campo y se lee lo que se pidió.
    let after = loadMap(&changed).ok()?;
    let others = |fields: &[(String, Yaml)]| -> Vec<(String, Yaml)> {
        fields.iter().filter(|(name, _)| name != key).cloned().collect()
    };
    let read = after.iter().find(|(name, _)| name == key).and_then(|(_, value)| scalarText(value));
    let expected = (!value.is_empty()).then_some(value);
    (others(&before) == others(&after) && read == expected).then_some(changed)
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
        for value in ["a: b", "true", "12", "# x", "[a]", "dice \"hola\" \\ y: fin", "normal", "- x", "null"]
        {
            let text = format!("---\ndescription: {}\n---\n", quoteScalar(value));
            let metadata = readMetadata(&text);
            assert_eq!(metadata.description.as_deref(), Some(value));
            assert!(!metadata.invalid);
        }
        assert_eq!(quoteScalar("normal"), "normal");
    }

    #[test]
    fn setsAddsAndRemovesFields() {
        let text = "---\nname: a\nallowed-tools:\n- Read\n- Edit\n# nota\nhooks:\n  X: [1]\n---\ncuerpo\n";
        let changed = setField(text, "allowed-tools", "Read, Grep", Style::Text).unwrap();
        assert_eq!(
            changed,
            "---\nname: a\nallowed-tools: Read, Grep\n# nota\nhooks:\n  X: [1]\n---\ncuerpo\n"
        );
        let added = setField(text, "background", "false", Style::Plain).unwrap();
        assert_eq!(added, text.replace("[1]\n", "[1]\nbackground: false\n"));
        assert_eq!(setField(&added, "background", "", Style::Plain).unwrap(), text);
        assert_eq!(setField("hola\n", "name", "a", Style::Text).unwrap(), "---\nname: a\n---\n\nhola\n");
        assert_eq!(setField("---\n---\nx", "name", "a", Style::Text).unwrap(), "---\nname: a\n---\nx");
    }

    #[test]
    fn keepsParagraphsOfBlockValues() {
        let text = "---\ndescription: |\n  uno\n\n  dos\nname: a\n---\n";
        assert_eq!(
            setField(text, "description", "x", Style::Text).unwrap(),
            "---\ndescription: x\nname: a\n---\n"
        );
    }

    #[test]
    fn refusesWhatItCannotEditSafely() {
        for text in ["---\na: b: c\n---\n", "---\n{name: a}\n---\n", "---\n\"name\": a\n---\n"] {
            assert_eq!(setField(text, "name", "b", Style::Text), None, "{text}");
        }
    }

    #[test]
    fn readsListsAndMaps() {
        let fields = readFields("---\na: [x, 1]\nb: {c: d}\ne:\nf: yes\n---\n").unwrap();
        let expected = [
            ("a", FieldValue::List(vec!["x".into(), "1".into()])),
            ("b", FieldValue::Other),
            ("e", FieldValue::Text(String::new())),
            ("f", FieldValue::Text("yes".into())),
        ];
        assert_eq!(fields, expected.map(|(key, value)| (key.to_owned(), value)));
    }
}
