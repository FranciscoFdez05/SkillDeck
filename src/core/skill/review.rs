//! Revisión automática de una skill. No modifica nada.

use std::path::{Component, Path};

use super::Kind;
use super::frontmatter::{self, FieldValue};

/// Límites que recomienda la documentación de Claude Code.
pub const MAX_LINES: usize = 500;
pub const MAX_LISTING_CHARS: usize = 1536;
const MIN_DESCRIPTION_WORDS: usize = 6;

/// Campos que entiende Claude Code; los demás los ignora sin avisar.
pub const KNOWN_FIELDS: [&str; 20] = [
    "name",
    "description",
    "when_to_use",
    "argument-hint",
    "arguments",
    "disable-model-invocation",
    "user-invocable",
    "allowed-tools",
    "disallowed-tools",
    "model",
    "effort",
    "context",
    "agent",
    "background",
    "hooks",
    "paths",
    "shell",
    "metadata",
    "license",
    "compatibility",
];
const BOOLEAN_FIELDS: [&str; 3] = ["disable-model-invocation", "user-invocable", "background"];
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
pub const SHELLS: [&str; 2] = ["bash", "powershell"];

/// Órdenes que publican, despliegan o borran.
pub const RISKY_COMMANDS: [&str; 30] = [
    "git push",
    "git reset --hard",
    "git clean -f",
    "git branch -d",
    "git tag -d",
    "gh release create",
    "gh release delete",
    "gh pr merge",
    "gh repo delete",
    "npm publish",
    "pnpm publish",
    "yarn publish",
    "cargo publish",
    "twine upload",
    "dotnet nuget push",
    "docker push",
    "rm -r",
    "rm -f",
    "rmdir /s",
    "del /",
    "remove-item",
    "drop table",
    "drop database",
    "truncate table",
    "terraform apply",
    "terraform destroy",
    "kubectl apply",
    "kubectl delete",
    "vercel --prod",
    "firebase deploy",
];
/// Verbos de la descripción que delatan una acción difícil de deshacer.
const RISKY_WORDS: [&str; 16] = [
    "publica",
    "publicar",
    "despliega",
    "desplegar",
    "borra",
    "borrar",
    "elimina",
    "eliminar",
    "publish",
    "publishes",
    "deploy",
    "deploys",
    "delete",
    "deletes",
    "remove",
    "removes",
];
const NEGATIONS: [&str; 9] = ["no", "nunca", "sin", "never", "not", "don't", "without", "evita", "avoid"];
const TIMING_WORDS: [&str; 13] = [
    "cuando", "cuándo", "antes", "después", "tras", "úsala", "usar", "si", "when", "before", "after", "use",
    "whenever",
];
const SUPPORT_FOLDERS: [&str; 6] =
    ["scripts/", "references/", "reference/", "assets/", "templates/", "examples/"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Tip,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueKind {
    InvalidFrontmatter(String),
    MissingDescription,
    VagueDescription,
    NoTiming,
    LongDescription(usize),
    LongFile(usize),
    MissingFile(String),
    UnknownField(String),
    InvalidValue {
        field: String,
        value: String,
    },
    /// Claude puede lanzarla sin que se lo pidan y contiene esto.
    RiskyAutomatic(String),
    BroadTools(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub severity: Severity,
    pub kind: IssueKind,
    /// Línea del archivo, desde 1.
    pub line: Option<usize>,
}

pub fn isTrue(value: &str) -> bool {
    ["true", "yes", "on", "1"].contains(&value.to_lowercase().as_str())
}

fn isBoolean(value: &str) -> bool {
    isTrue(value) || ["false", "no", "off", "0"].contains(&value.to_lowercase().as_str())
}

/// `exists` recibe rutas relativas a la carpeta de la skill.
pub fn review(text: &str, kind: Kind, exists: &dyn Fn(&str) -> bool) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut add = |severity, kind, line| issues.push(Issue { severity, kind, line });

    let fields = match frontmatter::readFields(text) {
        Ok(fields) => fields,
        Err(detail) => {
            add(Severity::Error, IssueKind::InvalidFrontmatter(detail), Some(1));
            Vec::new()
        }
    };
    let isValid = !frontmatter::readMetadata(text).invalid;
    let textOf = |key: &str| {
        fields.iter().find(|(name, _)| name == key).and_then(|(_, value)| match value {
            FieldValue::Text(text) => Some(text.trim()),
            _ => None,
        })
    };
    let lineOf = |key: &str| {
        text.lines().position(|line| line.starts_with(key) && line[key.len()..].trim_start().starts_with(':'))
    };
    let fieldLine = |key: &str| lineOf(key).map(|index| index + 1);
    // Con el YAML roto, Claude Code ignora también `disable-model-invocation`.
    let automatic = !textOf("disable-model-invocation").is_some_and(isTrue);

    let description = textOf("description").unwrap_or_default();
    if isValid {
        let words: Vec<String> = splitWords(description);
        if description.is_empty() {
            add(Severity::Warning, IssueKind::MissingDescription, None);
        } else if automatic && words.len() < MIN_DESCRIPTION_WORDS {
            add(Severity::Warning, IssueKind::VagueDescription, fieldLine("description"));
        } else if automatic
            && textOf("when_to_use").is_none_or(str::is_empty)
            && !words.iter().any(|word| TIMING_WORDS.contains(&word.as_str()))
        {
            add(Severity::Tip, IssueKind::NoTiming, fieldLine("description"));
        }
        let listing = description.chars().count() + textOf("when_to_use").map_or(0, |t| t.chars().count());
        if listing > MAX_LISTING_CHARS {
            add(Severity::Warning, IssueKind::LongDescription(listing), fieldLine("description"));
        }
    }
    for (name, value) in &fields {
        let line = fieldLine(name);
        let ignoredInCommand = kind == Kind::Command && (name == "name" || name == "paths");
        if !KNOWN_FIELDS.contains(&name.as_str()) || ignoredInCommand {
            add(Severity::Tip, IssueKind::UnknownField(name.clone()), line);
            continue;
        }
        let FieldValue::Text(value) = value else { continue };
        let valid = match name.as_str() {
            field if BOOLEAN_FIELDS.contains(&field) => isBoolean(value),
            "effort" => EFFORTS.contains(&value.as_str()),
            "context" => value == "fork",
            "shell" => SHELLS.contains(&value.as_str()),
            _ => true,
        };
        if !valid {
            let kind = IssueKind::InvalidValue { field: name.clone(), value: value.clone() };
            add(Severity::Warning, kind, line);
        }
    }
    for tool in allowedTools(&fields) {
        if isBroadTool(&tool) {
            add(Severity::Warning, IssueKind::BroadTools(tool), fieldLine("allowed-tools"));
        }
    }

    let lineCount = text.lines().count();
    if lineCount > MAX_LINES {
        add(Severity::Warning, IssueKind::LongFile(lineCount), None);
    }

    if automatic {
        let risky = splitWords(description);
        let found = risky
            .iter()
            .enumerate()
            .find(|(index, word)| RISKY_WORDS.contains(&word.as_str()) && !isNegated(&risky[..*index]));
        if let Some((_, word)) = found {
            add(Severity::Warning, IssueKind::RiskyAutomatic(word.clone()), fieldLine("description"));
        }
    }
    let bodyStart = frontmatter::splitSections(text).map_or(0, |sections| sections.bodyStart);
    let firstLine = text[..bodyStart].lines().count() + 1;
    let mut inFence = false;
    let mut seenCommands: Vec<&str> = Vec::new();
    let mut seenFiles: Vec<String> = Vec::new();
    for (index, line) in text[bodyStart..].lines().enumerate() {
        let number = Some(firstLine + index);
        if line.trim_start().starts_with("```") {
            inFence = !inFence;
            continue;
        }
        if automatic {
            let lower = line.to_lowercase();
            for command in RISKY_COMMANDS {
                let Some(at) = findCommand(&lower, command) else { continue };
                if !seenCommands.contains(&command) && !isNegated(&splitWords(&lower[..at])) {
                    seenCommands.push(command);
                    add(Severity::Warning, IssueKind::RiskyAutomatic(command.to_owned()), number);
                }
            }
        }
        for path in referencedFiles(line, inFence) {
            if !seenFiles.contains(&path) && !exists(&path) {
                add(Severity::Warning, IssueKind::MissingFile(path.clone()), number);
            }
            seenFiles.push(path);
        }
    }
    issues.sort_by_key(|issue| (issue.severity, issue.line));
    issues
}

/// Herramientas de `allowed-tools`, escritas como texto o como lista.
pub fn allowedTools(fields: &[(String, FieldValue)]) -> Vec<String> {
    match fields.iter().find(|(name, _)| name == "allowed-tools") {
        Some((_, FieldValue::Text(text))) => splitTools(text),
        Some((_, FieldValue::List(items))) => items.clone(),
        _ => Vec::new(),
    }
}

/// Permite cualquier orden sin preguntar.
pub fn isBroadTool(tool: &str) -> bool {
    ["Bash", "PowerShell", "*", "Bash(*)", "PowerShell(*)"].contains(&tool)
}

fn splitWords(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Si una de las palabras inmediatamente anteriores es una negación.
fn isNegated(before: &[String]) -> bool {
    before.iter().rev().take(4).any(|word| NEGATIONS.contains(&word.as_str()))
}

/// Posición de la orden, si empieza donde empieza una palabra.
fn findCommand(line: &str, command: &str) -> Option<usize> {
    line.match_indices(command).map(|(at, _)| at).find(|&at| {
        !line[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_')
    })
}

/// Separa `Bash(git add *), Read` sin cortar dentro de los paréntesis.
fn splitTools(text: &str) -> Vec<String> {
    let mut depth = 0usize;
    let mut tools = vec![String::new()];
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 && (c == ',' || c.is_whitespace()) {
            tools.push(String::new());
        } else if let Some(last) = tools.last_mut() {
            last.push(c);
        }
    }
    tools.retain(|tool| !tool.is_empty());
    tools
}

/// Archivos de la propia skill que menciona una línea.
fn referencedFiles(line: &str, inFence: bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut add = |path: &str| {
        let path = path.split(['#', '?']).next().unwrap_or_default().trim();
        if isLocalPath(path) {
            found.push(path.to_owned());
        }
    };
    if !inFence {
        // Enlaces de Markdown: [texto](ruta "título")
        for (at, _) in line.match_indices("](") {
            if let Some(target) = line[at + 2..].split(')').next() {
                add(target.split(" \"").next().unwrap_or_default().trim_matches(['<', '>']));
            }
        }
    }
    for (at, marker) in line.match_indices("${CLAUDE_SKILL_DIR}/") {
        let rest = &line[at + marker.len()..];
        add(rest.split(|c: char| c.is_whitespace() || "\"'`)".contains(c)).next().unwrap_or_default());
    }
    if !inFence {
        // Entre comillas invertidas solo cuentan las carpetas habituales de una skill.
        for quoted in line.split('`').skip(1).step_by(2) {
            let isSupport = SUPPORT_FOLDERS.iter().any(|folder| quoted.starts_with(folder));
            if isSupport && !quoted.contains(' ') && Path::new(quoted).extension().is_some() {
                add(quoted);
            }
        }
    }
    found
}

/// Descarta direcciones web, rutas absolutas o de red y comodines.
fn isLocalPath(path: &str) -> bool {
    let relative = Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir | Component::ParentDir));
    !path.is_empty() && relative && !path.contains([':', '*', '<', '>', '$', '{', '|'])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<IssueKind> {
        review(text, Kind::Skill, &|path| path == "scripts/hay.py")
            .into_iter()
            .map(|issue| issue.kind)
            .collect()
    }

    const GOOD: &str =
        "---\nname: a\ndescription: Resume los cambios del día cuando se lo pides al terminar.\n---\n";

    #[test]
    fn acceptsAGoodSkill() {
        assert_eq!(
            kinds(&format!("{GOOD}\nLee `scripts/hay.py` y [esto](scripts/hay.py#x) o https://a.b/c.\n")),
            []
        );
    }

    #[test]
    fn reviewsTheHeader() {
        assert!(matches!(kinds("---\na: b: c\n---\n")[..], [IssueKind::InvalidFrontmatter(_)]));
        assert_eq!(kinds("hola"), [IssueKind::MissingDescription]);
        assert_eq!(kinds("---\ndescription: Ayuda\n---\n"), [IssueKind::VagueDescription]);
        assert_eq!(kinds("---\ndescription: Ayuda\ndisable-model-invocation: true\n---\n"), []);
        let long = format!("---\ndescription: cuando {}\n---\n", "palabra ".repeat(200));
        assert!(matches!(kinds(&long)[..], [IssueKind::LongDescription(_)]));
        let odd = GOOD.replace(
            "name: a",
            "allowed_tools: x\neffort: mucho\nuser-invocable: No\nallowed-tools: Read, Bash",
        );
        let expected = [
            IssueKind::InvalidValue { field: "effort".into(), value: "mucho".into() },
            IssueKind::BroadTools("Bash".into()),
            IssueKind::UnknownField("allowed_tools".into()),
        ];
        assert_eq!(kinds(&odd), expected);
        assert_eq!(splitTools("Bash(git add *) Read,Edit"), ["Bash(git add *)", "Read", "Edit"]);
    }

    #[test]
    fn warnsAboutRiskyAutomaticActions() {
        let text = format!("{GOOD}\nNunca hagas `git push` tú solo.\n\n```\ncargo publish\n```\n");
        let issues = review(&text, Kind::Skill, &|_| true);
        assert_eq!(issues.len(), 1);
        assert_eq!(
            (issues[0].kind.clone(), issues[0].line),
            (IssueKind::RiskyAutomatic("cargo publish".into()), Some(9))
        );
        let manual = text.replace("name: a", "name: a\ndisable-model-invocation: true");
        assert_eq!(kinds(&manual), []);
        let described = GOOD.replace("Resume", "Borra");
        assert_eq!(kinds(&described), [IssueKind::RiskyAutomatic("borra".into())]);
        assert_eq!(kinds(&GOOD.replace("Resume", "Sin borrar nada, resume")), []);
    }

    #[test]
    fn findsMissingFilesAndLongTexts() {
        let text = format!(
            "{GOOD}[a](guia.md) `scripts/no.py` `docs/x.md` [b](//red/x) [c](C:/x)\n```\npython ${{CLAUDE_SKILL_DIR}}/b.py\n```\n"
        );
        let expected = ["guia.md", "scripts/no.py", "b.py"].map(|path| IssueKind::MissingFile(path.into()));
        assert_eq!(kinds(&text), expected);
        assert_eq!(kinds(&format!("{GOOD}{}", "x\n".repeat(500))), [IssueKind::LongFile(504)]);
    }
}
