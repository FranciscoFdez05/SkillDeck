//! Subagentes de `agents/`: lectura, revisión y plantilla.

use std::path::{Path, PathBuf};

use crate::core::skill::frontmatter::{self, FieldValue};
use crate::core::skill::review::EFFORTS;
use crate::core::storage::files;

const MAX_NAME_CHARS: usize = 256;
/// Herramientas de un subagente que solo mira.
const READ_ONLY_TOOLS: &str = "Read, Grep, Glob";

/// Campos que entiende Claude Code, escritos justo así.
const KNOWN_FIELDS: [&str; 19] = [
    "name",
    "description",
    "tools",
    "disallowedTools",
    "model",
    "permissionMode",
    "maxTurns",
    "autoCompactWindow",
    "skills",
    "mcpServers",
    "hooks",
    "memory",
    "background",
    "omitClaudeMd",
    "effort",
    "isolation",
    "color",
    "initialPrompt",
    "experimental",
];
const MODES: [&str; 7] = ["default", "acceptEdits", "auto", "dontAsk", "bypassPermissions", "plan", "manual"];
const COLORS: [&str; 8] = ["red", "blue", "green", "yellow", "purple", "orange", "pink", "cyan"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentIssue {
    /// Sin cabecera o sin `name`, es documentación para Claude Code.
    NoName,
    InvalidHeader(String),
    InvalidName,
    NoDescription,
    /// Otro archivo del mismo sitio usa ese nombre y solo se carga uno.
    Repeated(PathBuf),
    NoInstructions,
    /// Trabaja sin pedir permiso para nada.
    SkipsPermissions,
    UnknownField(String),
    InvalidValue {
        field: String,
        value: String,
    },
}

impl AgentIssue {
    /// Claude Code no carga el archivo, y no avisa.
    pub fn isFatal(&self) -> bool {
        matches!(self, Self::NoName | Self::InvalidHeader(_) | Self::InvalidName | Self::NoDescription)
    }
}

fn textOf<'a>(fields: &'a [(String, FieldValue)], key: &str) -> &'a str {
    fields
        .iter()
        .find(|(name, _)| name == key)
        .and_then(|(_, value)| match value {
            FieldValue::Text(text) => Some(text.trim()),
            _ => None,
        })
        .unwrap_or_default()
}

fn isValidName(name: &str) -> bool {
    !name.starts_with('-') && !name.contains(':') && name.chars().count() <= MAX_NAME_CHARS
}

pub fn review(text: &str) -> Vec<AgentIssue> {
    let fields = match frontmatter::readFields(text) {
        Ok(fields) => fields,
        Err(detail) => return vec![AgentIssue::InvalidHeader(detail)],
    };
    let mut issues = Vec::new();
    let name = textOf(&fields, "name");
    if name.is_empty() {
        issues.push(AgentIssue::NoName);
    } else if !isValidName(name) {
        issues.push(AgentIssue::InvalidName);
    }
    if !name.is_empty() && textOf(&fields, "description").is_empty() {
        issues.push(AgentIssue::NoDescription);
    }
    if !name.is_empty() && frontmatter::bodyOf(text).trim().is_empty() {
        issues.push(AgentIssue::NoInstructions);
    }
    for (field, value) in &fields {
        if !KNOWN_FIELDS.contains(&field.as_str()) {
            issues.push(AgentIssue::UnknownField(field.clone()));
            continue;
        }
        let FieldValue::Text(value) = value else { continue };
        let value = value.trim();
        let isValid = match field.as_str() {
            "permissionMode" => MODES.contains(&value),
            "effort" => EFFORTS.contains(&value),
            "color" => COLORS.contains(&value),
            "memory" => ["user", "project", "local"].contains(&value),
            "isolation" => value == "worktree",
            "maxTurns" => value.parse::<u32>().is_ok_and(|turns| turns > 0),
            _ => true,
        };
        if !isValid && !value.is_empty() {
            issues.push(AgentIssue::InvalidValue { field: field.clone(), value: value.to_owned() });
        } else if field == "permissionMode" && value == "bypassPermissions" {
            issues.push(AgentIssue::SkipsPermissions);
        }
    }
    issues
}

/// Subagente de un archivo, si Claude Code lo cargaría.
fn read(path: PathBuf) -> Option<Agent> {
    let text = files::readText(&path).ok()?;
    let fields = frontmatter::readFields(&text).ok()?;
    let (name, description) = (textOf(&fields, "name"), textOf(&fields, "description"));
    (!name.is_empty() && isValidName(name) && !description.is_empty()).then(|| Agent {
        name: name.to_owned(),
        description: description.to_owned(),
        path,
    })
}

/// Los de la carpeta `agents` de `base`, también en subcarpetas.
pub fn find(base: &Path) -> Vec<Agent> {
    let folder = base.join("agents");
    let found = files::listFiles(&folder, false).unwrap_or_default();
    found
        .into_iter()
        .filter(|path| files::isMarkdown(path))
        .filter_map(|path| read(folder.join(path)))
        .collect()
}

/// Archivo nuevo. `body` son las instrucciones iniciales.
pub fn template(name: &str, description: &str, readOnly: bool, body: &str) -> String {
    let description = frontmatter::quoteScalar(description);
    let tools = if readOnly { format!("tools: {READ_ONLY_TOOLS}\n") } else { String::new() };
    format!("---\nname: {name}\ndescription: {description}\n{tools}---\n\n{body}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templatesPassTheReview() {
        for description in ["Revisa el código.", "Úsalo: siempre # y \"más\""] {
            let text = template("revisor", description, true, "Eres un revisor.");
            assert_eq!(review(&text), [], "{text}");
            let fields = frontmatter::readFields(&text).unwrap();
            assert_eq!(textOf(&fields, "description"), description);
            assert_eq!(textOf(&fields, "tools"), "Read, Grep, Glob");
        }
        assert!(!template("a", "b", false, "c").contains("tools"));
    }

    #[test]
    fn findsWhatClaudeCodeIgnores() {
        assert_eq!(review("# Notas\n"), [AgentIssue::NoName]);
        assert!(matches!(review("---\nname: [\n---\nx")[..], [AgentIssue::InvalidHeader(_)]));
        assert_eq!(review("---\nname: a:b\ndescription: x\n---\nx"), [AgentIssue::InvalidName]);
        assert_eq!(review("---\nname: a\n---\n"), [AgentIssue::NoDescription, AgentIssue::NoInstructions]);
        let text = "---\nname: a\ndescription: b\nallowed-tools: Read\ncolor: negro\npermissionMode: bypassPermissions\n---\nx";
        assert_eq!(
            review(text),
            [
                AgentIssue::UnknownField("allowed-tools".into()),
                AgentIssue::InvalidValue { field: "color".into(), value: "negro".into() },
                AgentIssue::SkipsPermissions,
            ]
        );
    }

    #[test]
    fn findsOnlyTheOnesThatLoad() {
        let temporary = tempfile::tempdir().unwrap();
        let folder = temporary.path().join("agents/revision");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("a.md"), template("uno", "Hace algo.", false, "x")).unwrap();
        std::fs::write(folder.join("README.md"), "# Notas").unwrap();
        let found = find(temporary.path());
        assert_eq!(found.iter().map(|agent| agent.name.as_str()).collect::<Vec<_>>(), ["uno"]);
        assert!(find(&temporary.path().join("nada")).is_empty());
    }
}
