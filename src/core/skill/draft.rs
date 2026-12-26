//! Ayuda para completar una skill nueva: cabecera, descripción y nombre.

use super::frontmatter::{self, Style};
use super::names::{MAX_NAME_CHARS, validateName};
use crate::core::error::{CoreError, CoreResult};

const MAX_PROPOSED_CHARS: usize = 200;

/// Añade o ajusta `name` y `description`. Un campo que ya dice lo mismo no se
/// toca, y con el YAML roto el texto se queda como está: no hay forma segura de
/// completarlo.
pub fn complete(text: &str, name: &str, description: &str) -> CoreResult<String> {
    let trimmed = text.trim_start_matches(|c: char| c == '\u{feff}' || c.is_whitespace());
    let metadata = frontmatter::readMetadata(text);
    // Un hueco antes del primer `---` impediría que contara como cabecera.
    let mut current = if metadata.hasFrontmatter {
        text.to_owned()
    } else if frontmatter::splitSections(trimmed).is_some() {
        trimmed.to_owned()
    } else {
        let text = text.trim_start_matches('\u{feff}');
        let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
        format!("---{ending}---{ending}{ending}{text}")
    };
    let metadata = frontmatter::readMetadata(&current);
    if metadata.invalid {
        return Ok(current);
    }
    let description = flatten(description);
    let known = flatten(metadata.description.as_deref().unwrap_or_default());
    for (key, value, same) in [
        ("name", name, metadata.name.as_deref() == Some(name)),
        ("description", &description, known == description),
    ] {
        if !same {
            current = frontmatter::setField(&current, key, value, Style::Text)
                .ok_or(CoreError::HeaderNotEditable)?;
        }
    }
    Ok(current)
}

fn flatten(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// La descripción que ya trae el texto o, si no tiene, su primer párrafo.
pub fn proposeDescription(text: &str) -> String {
    let text = text.trim_start_matches(|c: char| c == '\u{feff}' || c.is_whitespace());
    if let Some(description) = frontmatter::readMetadata(text).description {
        return flatten(&description);
    }
    let mut heading = String::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut inCode = false;
    for line in frontmatter::bodyOf(text).lines().map(str::trim) {
        if line.starts_with("```") || line.starts_with("~~~") {
            inCode = !inCode;
        }
        let isProse = !inCode && !line.is_empty() && !line.starts_with(['#', '`', '~', '|', '<', '!', '-']);
        if isProse {
            paragraph.push(plainText(line));
        } else if !paragraph.is_empty() {
            break;
        } else if heading.is_empty() && line.starts_with('#') && !inCode {
            heading = plainText(line.trim_start_matches('#'));
        }
    }
    let proposal = if paragraph.is_empty() { heading } else { paragraph.join(" ") };
    shorten(&flatten(&proposal))
}

/// Sin las marcas de Markdown que sobran en una descripción.
fn plainText(line: &str) -> String {
    line.trim_start_matches(['>', '*', '+', ' ']).replace("**", "").replace('`', "")
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_PROPOSED_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(MAX_PROPOSED_CHARS).collect();
    // Mejor una frase entera; si no la hay, hasta la última palabra completa.
    match cut.rfind(". ").or_else(|| cut.rfind(' ')) {
        Some(at) => cut[..=at].trim_end().to_owned(),
        None => cut,
    }
}

/// El nombre que trae el texto, si es válido.
pub fn proposeName(text: &str) -> Option<String> {
    let text = text.trim_start_matches(|c: char| c == '\u{feff}' || c.is_whitespace());
    frontmatter::readMetadata(text).name.filter(|name| validateName(name).is_ok())
}

/// Convierte "Revisar Código (1)" en `revisar-codigo-1`, o vacío si no queda nada válido.
pub fn nameFrom(title: &str) -> String {
    let mut name = String::new();
    for c in title.to_lowercase().chars() {
        let plain = match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if plain.is_ascii_lowercase() || plain.is_ascii_digit() {
            name.push(plain);
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }
    name.truncate(MAX_NAME_CHARS);
    let name = name.trim_end_matches('-');
    if validateName(name).is_ok() { name.to_owned() } else { String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addsOnlyWhatIsMissing() {
        assert_eq!(
            complete("Hola\n", "a", "Usa: esto").unwrap(),
            "---\nname: a\ndescription: \"Usa: esto\"\n---\n\nHola\n"
        );
        assert_eq!(
            complete("\u{feff}Hola\r\n", "a", "b").unwrap(),
            "---\r\nname: a\r\ndescription: b\r\n---\r\n\r\nHola\r\n"
        );
        let full =
            "\u{feff}---\r\nname: a\r\ndescription: >\r\n  uno\r\n  dos\r\nraro: {x: 1}\r\n---\r\nHola";
        assert_eq!(complete(full, "a", "uno dos").unwrap(), full);
        assert_eq!(complete("\n\n---\nraro: 1\n---\nx", "a", "").unwrap(), "---\nraro: 1\nname: a\n---\nx");
        let broken = "---\na: b: c\n---\n";
        assert_eq!(complete(broken, "a", "b").unwrap(), broken);
    }

    #[test]
    fn proposesDescriptions() {
        assert_eq!(proposeDescription("---\ndescription: >\n  a\n  b\n---\nOtra"), "a b");
        assert_eq!(
            proposeDescription("# Notas\n\n```\ncodigo\n```\n\nOrdena las **notas**\nde `hoy`.\n\nMás."),
            "Ordena las notas de hoy."
        );
        assert_eq!(proposeDescription("## Solo un título\n\n- uno\n"), "Solo un título");
        assert_eq!(proposeDescription(""), "");
        let long = proposeDescription(&format!("Primera frase. {}", "palabra ".repeat(60)));
        assert_eq!(long, "Primera frase.");
        assert!(proposeDescription(&"ñ".repeat(500)).chars().count() <= MAX_PROPOSED_CHARS);
    }

    #[test]
    fn proposesNames() {
        assert_eq!(nameFrom("Revisar Código (1)"), "revisar-codigo-1");
        assert_eq!(nameFrom("../../CON"), "");
        assert_eq!(nameFrom("日本"), "");
        assert_eq!(nameFrom(&"a-".repeat(60)).len(), MAX_NAME_CHARS - 1);
        assert_eq!(proposeName("---\nname: a\n---\n").as_deref(), Some("a"));
        assert_eq!(proposeName("---\nname: ../a\n---\n"), None);
    }
}
