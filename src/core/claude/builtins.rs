//! Skills y comandos que vienen dentro de Claude Code, como `/init`.
//!
//! No están en el disco: se le pide la lista al Claude Code instalado con el
//! mismo saludo que usan sus extensiones. No llama al modelo ni gasta cuota, y
//! `--safe-mode` evita que se ejecuten hooks o servidores MCP del usuario.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde_json::Value;

use super::assistant::{AssistantError, findClaude};
use super::process::communicate;
use crate::core::skill::{Kind, Origin, Skill};

pub type Loaded = Result<Vec<Skill>, AssistantError>;
pub type LoadFn = fn(&Path) -> Loaded;

const TIMEOUT: Duration = Duration::from_secs(60);
const REQUEST: &str =
    r#"{"type":"control_request","request_id":"skilldeck","request":{"subtype":"initialize"}}"#;

/// Las que Claude Code solo ofrece en una sesión interactiva y no incluye en su
/// respuesta: nombre, argumentos, otros nombres y descripción. Según
/// <https://code.claude.com/docs/en/commands>, sin las retiradas, las ocultas ni
/// las que dependen de una organización, de otro sistema o de una prueba gradual.
#[rustfmt::skip]
const INTERACTIVE: &[(&str, &str, &[&str], &str)] = &[
    ("add-dir", "<path>", &[], "Add a working directory for file access"),
    ("artifacts", "", &[], "List your artifacts and those shared with you, to attach, open or copy their link"),
    ("autofix-pr", "[prompt]", &[], "Start a cloud session that watches this branch's pull request and pushes fixes"),
    ("background", "[prompt]", &[], "Detach this session to keep running as a background agent"),
    ("branch", "[name]", &[], "Create a branch of this conversation to try a different direction"),
    ("btw", "[question]", &[], "Ask a side question without adding to the conversation"),
    ("bug", "[report]", &[], "Report a bug or share your conversation"),
    ("cd", "<path>", &[], "Move this session to another working directory"),
    ("changelog", "", &["release-notes"], "Browse and search the release notes of each version"),
    ("chrome", "", &[], "Configure Claude in Chrome"),
    ("claude-in-chrome", "[task]", &[], "Have Claude carry out a task in your browser"),
    ("copy", "[N]", &[], "Copy the last response to the clipboard"),
    ("desktop", "", &["app"], "Continue this session in the Claude Code Desktop app"),
    ("diff", "", &[], "Review the changes in your working tree"),
    ("exit", "", &["quit"], "Exit Claude Code"),
    ("export", "[filename]", &[], "Export this conversation as plain text"),
    ("feedback", "[report]", &[], "Send product feedback about Claude Code"),
    ("fork", "[prompt]", &[], "Copy this conversation into a new background session"),
    ("help", "", &[], "Show help and available commands"),
    ("hooks", "", &[], "View hook configurations"),
    ("ide", "", &[], "Manage IDE integrations and show their status"),
    ("install-github-app", "", &[], "Install the Claude GitHub App for a repository"),
    ("install-slack-app", "", &[], "Install the Claude Slack app"),
    ("keybindings", "", &[], "Open your keyboard shortcuts file"),
    ("login", "", &[], "Sign in to your Anthropic account"),
    ("logout", "", &[], "Sign out from your Anthropic account"),
    ("memory", "", &[], "Edit CLAUDE.md files and manage auto memory"),
    ("mobile", "", &["ios", "android"], "Show a QR code to download the Claude mobile app"),
    ("permissions", "", &[], "Manage allow, ask and deny rules for tool permissions"),
    ("plan", "[open|description]", &[], "Have Claude write a plan before it starts the work"),
    ("plugin", "[subcommand]", &[], "Manage Claude Code plugins"),
    ("powerup", "", &[], "Discover Claude Code features through quick interactive lessons"),
    ("privacy-settings", "", &[], "View and update your privacy settings"),
    ("radio", "", &[], "Open Claude FM lo-fi radio in your browser"),
    ("rate-limit-options", "", &[], "Show ways to keep working when you reach a usage limit"),
    ("remote-control", "", &["rc"], "Make this session available for Remote Control from claude.ai"),
    ("remote-env", "", &[], "Choose the default environment for cloud sessions"),
    ("resume", "[session]", &[], "Resume a conversation by ID or name, or open the session picker"),
    ("rewind", "", &["checkpoint", "undo"], "Rewind the conversation or the code to a previous point"),
    ("scroll-speed", "", &[], "Adjust the mouse wheel scroll speed"),
    ("ship", "[level] [pr] [+bot]", &[], "Commit and push your work, open a pull request if there is none, review it and watch it"),
    ("skills", "", &[], "List available skills"),
    ("status", "", &[], "Show version, model, account and connectivity"),
    ("statusline", "", &[], "Configure the status line"),
    ("steward", "[pr] [+bot]", &[], "Watch your open pull request in this session and fix what comes up"),
    ("stickers", "", &[], "Check Claude Code sticker availability"),
    ("stop", "", &[], "Stop the background session you are attached to"),
    ("subtask", "<task>", &[], "Send a subagent off with your full context; its result comes back to this conversation"),
    ("tasks", "", &["bashes"], "View and manage this session's background work"),
    ("teleport", "", &["tp"], "Pull a cloud session into this terminal"),
    ("terminal-setup", "", &[], "Install a Shift+Enter keybinding for new lines in your terminal"),
    ("theme", "", &[], "Change the color theme"),
    ("tui", "[classic|fullscreen]", &[], "Set the terminal interface renderer"),
    ("upgrade", "", &[], "Open the page to switch to a higher plan"),
    ("voice", "[hold|tap|off]", &[], "Toggle voice dictation"),
    ("web-setup", "", &[], "Connect your GitHub account for cloud sessions"),
    ("workflow-authoring", "", &[], "Load the reference for writing dynamic workflow scripts"),
    ("workflows", "", &[], "Watch, pause, resume or save workflows"),
];

/// Lista vacía si Claude Code no está instalado.
pub fn load(workFolder: &Path) -> Loaded {
    match findClaude() {
        Some(program) => ask(&program, workFolder),
        None => Ok(Vec::new()),
    }
}

pub fn ask(program: &Path, workFolder: &Path) -> Loaded {
    // Carpeta propia y vacía: Claude no ve ningún proyecto.
    fs::create_dir_all(workFolder).map_err(|error| AssistantError::Failed(error.to_string()))?;
    let mut command = Command::new(program);
    command
        .args(["-p", "--safe-mode", "--strict-mcp-config", "--no-session-persistence", "--verbose"])
        .args(["--input-format", "stream-json", "--output-format", "stream-json"])
        .current_dir(workFolder);
    let (output, _) = communicate(command, format!("{REQUEST}\n"), TIMEOUT, &AtomicBool::new(false))?;
    parse(&output).ok_or(AssistantError::Unreadable)
}

fn parse(output: &str) -> Option<Vec<Skill>> {
    let answer = output
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["type"] == "control_response")?;
    let commands = answer["response"]["response"]["commands"].as_array()?;
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut skills: Vec<Skill> = commands
        .iter()
        .filter(|command| command["builtin"] == Value::Bool(true))
        // Las que empiezan así son internas; Claude Code tampoco las enseña.
        .filter(|command| command["name"].as_str().is_some_and(|name| !name.starts_with("__")))
        .map(|command| {
            let aliases = command["aliases"].as_array().into_iter().flatten().map(text).collect();
            build(
                &text(&command["name"]),
                &text(&command["argumentHint"]),
                aliases,
                &text(&command["description"]),
            )
        })
        .collect();
    if skills.is_empty() {
        return None;
    }
    for (name, arguments, aliases, description) in INTERACTIVE {
        if !skills.iter().any(|skill| skill.answersTo(name)) {
            let aliases = aliases.iter().map(|&alias| alias.to_owned()).collect();
            skills.push(build(name, arguments, aliases, description));
        }
    }
    Some(skills)
}

pub fn build(name: &str, arguments: &str, aliases: Vec<String>, description: &str) -> Skill {
    // Solo identifica la fila. Windows no admite `<` ni `>`, así que nunca existe.
    let place = PathBuf::from("<claude-code>").join(name);
    Skill {
        origin: Origin::Builtin,
        kind: Kind::Command,
        key: name.to_owned(),
        name: name.to_owned(),
        command: format!("/{name}"),
        description: description.split_whitespace().collect::<Vec<_>>().join(" "),
        aliases,
        arguments: arguments.to_owned(),
        file: place.clone(),
        folder: place,
        modified: None,
        enabled: true,
        linked: false,
        fromAnthropic: true,
        invalidFrontmatter: false,
        lines: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readsOnlyTheBuiltInOnes() {
        let output = concat!(
            r#"{"type":"system","subtype":"hook_started"}"#,
            "\n",
            r#"{"type":"control_response","response":{"response":{"commands":["#,
            r#"{"name":"init","description":"Create  CLAUDE.md","argumentHint":"","builtin":true},"#,
            r#"{"name":"tareas","description":"x","argumentHint":"[a]","aliases":["tasks"],"builtin":true},"#,
            r#"{"name":"__interna","description":"x","builtin":true},"#,
            r#"{"name":"mia","description":"x","source":"user"}]}}}"#,
        );
        let skills = parse(output).unwrap();
        let find = |name: &str| skills.iter().find(|skill| skill.key == name);
        let init = find("init").unwrap();
        assert_eq!((init.command.as_str(), init.description.as_str()), ("/init", "Create CLAUDE.md"));
        assert!(init.isReadOnly() && !init.hasFile() && !init.file.exists());
        assert!(find("__interna").is_none() && find("mia").is_none());
        assert!(find("status").is_some(), "añade las interactivas");
        assert!(find("tasks").is_none(), "ya responde otra a ese nombre");
    }

    #[test]
    fn rejectsAnUnknownAnswer() {
        assert!(parse("").is_none());
        assert!(parse(r#"{"is_error":false,"result":"x"}"#).is_none());
        assert!(parse(r#"{"type":"control_response","response":{"response":{"commands":[]}}}"#).is_none());
    }

    #[test]
    fn interactiveNamesAreUnique() {
        let mut names: Vec<&str> = INTERACTIVE
            .iter()
            .flat_map(|(name, _, aliases, _)| aliases.iter().copied().chain([*name]))
            .collect();
        let total = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), total);
    }
}
