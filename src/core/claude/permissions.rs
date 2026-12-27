//! Reglas de permisos de los `settings.json`: qué puede hacer Claude sin
//! preguntar, qué tiene que preguntar y qué no puede hacer.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::settings::{localFile, readSettings, setListItem, sharedFile, userFile};
use crate::core::error::CoreResult;
use crate::core::skill::review::RISKY_COMMANDS;

const FIELD: &str = "permissions";
const SHELLS: [&str; 2] = ["Bash", "PowerShell"];

/// Programas que ejecutan lo que se les pase.
const RUNNERS: [&str; 30] = [
    "bash",
    "sh",
    "zsh",
    "cmd",
    "powershell",
    "pwsh",
    "python",
    "python3",
    "py",
    "node",
    "deno",
    "bun",
    "ruby",
    "perl",
    "php",
    "eval",
    "exec",
    "sudo",
    "env",
    "xargs",
    "ssh",
    "npx",
    "bunx",
    "uvx",
    "npm exec",
    "pnpm dlx",
    "yarn dlx",
    "uv run",
    "docker run",
    "docker exec",
];
/// Opciones tras las que va el código o la orden.
const CODE_FLAGS: [&str; 8] = ["-c", "-e", "-m", "-lc", "-p", "/c", "-command", "--eval"];

/// En el orden en que Claude Code las mira: gana la primera que coincide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Deny,
    Ask,
    Allow,
}

impl Decision {
    pub const ALL: [Self; 3] = [Self::Deny, Self::Ask, Self::Allow];

    fn key(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Ask => "ask",
            Self::Allow => "allow",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Vale en todos los proyectos.
    Personal,
    /// Va con el proyecto y la recibe quien lo use.
    Shared,
    /// Del usuario, solo en ese proyecto.
    Local,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub decision: Decision,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionFile {
    /// `None` para el archivo personal.
    pub project: Option<PathBuf>,
    pub reach: Reach,
    pub path: PathBuf,
    /// `None` si el archivo no se entiende.
    pub rules: Option<Vec<Rule>>,
    /// Empieza las sesiones sin pedir permiso para nada.
    pub skipsAll: bool,
}

/// Por qué una regla no sirve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleProblem {
    /// No tiene la forma `Herramienta` o `Herramienta(detalle)`.
    Malformed,
    /// Las reglas de archivos solo miran `Edit` y `Read`.
    UseInstead(&'static str),
    /// Al permitir, `*` solo vale detrás de `mcp__servidor__`.
    OpenTool,
}

/// Por qué una regla que permite es peligrosa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleRisk {
    AnyCommand,
    /// Ese programa puede ejecutar cualquier otra cosa.
    Runner(String),
    /// Incluye esta orden, que publica o borra.
    Destructive(String),
    AnyFile,
}

pub fn load(claudeDir: &Path, projects: &[PathBuf]) -> Vec<PermissionFile> {
    let mut found = vec![readFile(None, Reach::Personal, userFile(claudeDir))];
    // La carpeta del usuario no es un proyecto: repetiría lo personal.
    for root in projects.iter().filter(|root| root.join(".claude") != *claudeDir) {
        found.push(readFile(Some(root), Reach::Shared, sharedFile(root)));
        found.push(readFile(Some(root), Reach::Local, localFile(root)));
    }
    found
}

fn readFile(project: Option<&PathBuf>, reach: Reach, path: PathBuf) -> PermissionFile {
    let value = readSettings(&path).map(Option::unwrap_or_default);
    let permissions = value.as_ref().ok().map(|value| &value[FIELD]);
    PermissionFile {
        project: project.cloned(),
        reach,
        rules: permissions.and_then(rulesIn),
        // Claude Code solo hace caso a este modo en los ajustes personales.
        skipsAll: reach == Reach::Personal
            && permissions.is_some_and(|value| value["defaultMode"] == "bypassPermissions"),
        path,
    }
}

fn rulesIn(permissions: &Value) -> Option<Vec<Rule>> {
    if !permissions.is_null() && !permissions.is_object() {
        return None;
    }
    let mut rules = Vec::new();
    for decision in Decision::ALL {
        match &permissions[decision.key()] {
            Value::Null => {}
            Value::Array(items) => rules.extend(
                items.iter().filter_map(Value::as_str).map(|text| Rule { decision, text: text.to_owned() }),
            ),
            _ => return None,
        }
    }
    Some(rules)
}

/// Añade una regla, con copia previa. Si ya está, no cambia nada.
pub fn add(dataDir: &Path, path: &Path, rule: &Rule) -> CoreResult<()> {
    setListItem(dataDir, path, FIELD, rule.decision.key(), &rule.text, true)
}

pub fn remove(dataDir: &Path, path: &Path, rule: &Rule) -> CoreResult<()> {
    setListItem(dataDir, path, FIELD, rule.decision.key(), &rule.text, false)
}

/// Herramienta y, si lo lleva, lo que va entre paréntesis.
fn split(rule: &str) -> Option<(&str, Option<&str>)> {
    let (tool, detail) = match rule.split_once('(') {
        Some((tool, rest)) => (tool, Some(rest.strip_suffix(')')?)),
        None => (rule, None),
    };
    let validTool = tool.starts_with(|c: char| c.is_ascii_alphabetic() || c == '*')
        && tool.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '*' | '.'));
    (validTool && detail.is_none_or(|detail| !detail.trim().is_empty())).then_some((tool, detail))
}

pub fn problemOf(rule: &Rule) -> Option<RuleProblem> {
    let Some((tool, detail)) = split(&rule.text) else { return Some(RuleProblem::Malformed) };
    if detail.is_some_and(|detail| detail != "*") {
        match tool {
            "Write" => return Some(RuleProblem::UseInstead("Edit")),
            "Glob" | "Grep" => return Some(RuleProblem::UseInstead("Read")),
            _ => {}
        }
    }
    if rule.decision == Decision::Allow
        && let Some(star) = tool.find('*')
    {
        let server = tool[..star].strip_prefix("mcp__").and_then(|rest| rest.split_once("__"));
        if server.is_none_or(|(name, _)| name.is_empty()) {
            return Some(RuleProblem::OpenTool);
        }
    }
    None
}

/// Solo las que permiten algo pueden ser peligrosas.
pub fn riskOf(rule: &Rule) -> Option<RuleRisk> {
    if rule.decision != Decision::Allow {
        return None;
    }
    let (tool, detail) = split(&rule.text)?;
    if ["Edit", "Write", "Read"].contains(&tool) {
        let everything = detail.is_none_or(|path| ["//**", "//*", "~/**", "~/*"].contains(&path));
        return everything.then_some(RuleRisk::AnyFile);
    }
    if !SHELLS.contains(&tool) {
        return None;
    }
    let command = detail.unwrap_or("*").to_lowercase();
    // Lo que va antes del primer comodín es lo único que limita la regla.
    let (prefix, open) = match command.split_once('*') {
        Some((prefix, _)) => (prefix.trim_end().trim_end_matches(':').trim_end(), true),
        None => (command.trim(), false),
    };
    if open && prefix.is_empty() {
        return Some(RuleRisk::AnyCommand);
    }
    if open && let Some(runner) = runnerIn(prefix) {
        return Some(RuleRisk::Runner(runner.to_owned()));
    }
    RISKY_COMMANDS
        .iter()
        .find(|risky| {
            prefix.starts_with(*risky)
                || (open && risky.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(' ')))
        })
        .map(|risky| RuleRisk::Destructive((*risky).to_owned()))
}

/// Programa que ejecuta lo que venga detrás, si la regla no dice qué.
fn runnerIn(prefix: &str) -> Option<&'static str> {
    let (program, rest) = prefix.split_once(' ').unwrap_or((prefix, ""));
    let program = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let command = format!("{} {rest}", program.trim_end_matches(".exe"));
    RUNNERS.into_iter().find(|runner| {
        command.trim_end().strip_prefix(runner).is_some_and(|rest| {
            rest.is_empty() || (rest.starts_with(' ') && CODE_FLAGS.contains(&rest.trim()))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allow(text: &str) -> Rule {
        Rule { decision: Decision::Allow, text: text.to_owned() }
    }

    #[test]
    fn warnsAboutDangerousRules() {
        for any in ["Bash", "Bash(*)", "Bash(:*)", "PowerShell(* --version)"] {
            assert_eq!(riskOf(&allow(any)), Some(RuleRisk::AnyCommand), "{any}");
        }
        for (rule, runner) in [
            ("Bash(python *)", "python"),
            ("Bash(node -e:*)", "node"),
            ("Bash(/usr/bin/bash -c *)", "bash"),
            ("Bash(docker run *)", "docker run"),
            ("PowerShell(cmd.exe /c *)", "cmd"),
        ] {
            assert_eq!(riskOf(&allow(rule)), Some(RuleRisk::Runner(runner.into())), "{rule}");
        }
        for (rule, command) in [
            ("Bash(git *)", "git push"),
            ("Bash(git push:*)", "git push"),
            ("Bash(rm *)", "rm -r"),
            ("Bash(rm -rf build)", "rm -r"),
            ("PowerShell(Remove-Item *)", "remove-item"),
        ] {
            assert_eq!(riskOf(&allow(rule)), Some(RuleRisk::Destructive(command.into())), "{rule}");
        }
        for any in ["Edit", "Read(//**)", "Edit(~/**)"] {
            assert_eq!(riskOf(&allow(any)), Some(RuleRisk::AnyFile), "{any}");
        }
        for fine in [
            "Bash(git status)",
            "Bash(git log *)",
            "Bash(npm test:*)",
            "Bash(python script.py *)",
            "Bash(npx prettier *)",
            "Bash(nodemon *)",
            "Edit(/src/**)",
            "WebFetch(domain:docs.rs)",
            "mcp__github__*",
        ] {
            assert_eq!(riskOf(&allow(fine)), None, "{fine}");
        }
        assert_eq!(riskOf(&Rule { decision: Decision::Deny, text: "Bash".into() }), None);
    }

    #[test]
    fn findsRulesThatDoNothing() {
        for bad in ["", "Bash(ls) x", "Bash(ls", "Bash()", "ls -la", "(x)"] {
            assert_eq!(problemOf(&allow(bad)), Some(RuleProblem::Malformed), "{bad}");
        }
        assert_eq!(problemOf(&allow("Write(src/**)")), Some(RuleProblem::UseInstead("Edit")));
        for open in ["*", "mcp__*"] {
            assert_eq!(problemOf(&allow(open)), Some(RuleProblem::OpenTool), "{open}");
            assert_eq!(problemOf(&Rule { decision: Decision::Deny, text: open.into() }), None);
        }
        for fine in ["Bash(echo (a))", "mcp__github__get_*", "mcp__github", "Agent(Explore)", "Write"] {
            assert_eq!(problemOf(&allow(fine)), None, "{fine}");
        }
    }

    #[test]
    fn addsAndRemovesKeepingTheFile() {
        let temporary = tempfile::tempdir().unwrap();
        let (claude, web) = (temporary.path().join("home/.claude"), temporary.path().join("web"));
        std::fs::create_dir_all(&claude).unwrap();
        let path = claude.join("settings.json");
        let original = "{\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls *)\"\n    ],\n    \"defaultMode\": \"bypassPermissions\"\n  },\n  \"x\":   1\n}\n";
        std::fs::write(&path, original).unwrap();
        let data = temporary.path().join("data");
        let push = Rule { decision: Decision::Deny, text: "Bash(git push *)".into() };
        for rule in [&push, &allow("Read(\"a\")")] {
            add(&data, &path, rule).unwrap();
            // Repetirla no la duplica.
            add(&data, &path, rule).unwrap();
        }
        let files = load(&claude, &[temporary.path().join("home"), web.clone()]);
        assert_eq!(
            files.iter().map(|file| file.reach).collect::<Vec<_>>(),
            [Reach::Personal, Reach::Shared, Reach::Local]
        );
        assert!(files[0].skipsAll);
        assert_eq!(files[0].rules, Some(vec![push.clone(), allow("Bash(ls *)"), allow("Read(\"a\")")]));
        remove(&data, &path, &push).unwrap();
        remove(&data, &path, &allow("Read(\"a\")")).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);

        std::fs::write(&path, "{\"permissions\": {\"allow\": 3}}").unwrap();
        assert!(add(&data, &path, &allow("Read")).is_err());
        assert_eq!(load(&claude, &[])[0].rules, None);
        add(&data, &localFile(&web), &push).unwrap();
        assert_eq!(
            std::fs::read_to_string(localFile(&web)).unwrap(),
            "{\n  \"permissions\": {\n    \"deny\": [\n      \"Bash(git push *)\"\n    ]\n  }\n}\n"
        );
    }
}
