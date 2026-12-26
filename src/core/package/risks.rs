//! Lo que conviene mirar antes de importar una skill ajena. Ante la duda, avisa.

use super::{MAIN_FILE, PackageFile};
use crate::core::skill::frontmatter::{self, FieldValue};
use crate::core::skill::review::{allowedTools, isBroadTool};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskKind {
    /// Orden que Claude Code ejecuta al cargar la skill, antes de que Claude la lea.
    AutoCommand(String),
    /// Hooks del frontmatter: órdenes que se lanzan solas.
    Hooks,
    /// La carpeta se carga como plugin, con hooks y servidores propios.
    PluginFile,
    /// Cualquier orden sin preguntar.
    BroadPermission(String),
    Permission(String),
    /// Con el YAML roto no se sabe qué pide.
    UnreadableHeader,
    Script,
    Program,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Risk {
    pub kind: RiskKind,
    /// Ruta dentro de la skill.
    pub path: String,
    /// Línea, desde 1.
    pub line: Option<usize>,
}

const SCRIPT_EXTENSIONS: [&str; 41] = [
    "sh",
    "bash",
    "zsh",
    "fish",
    "ksh",
    "ps1",
    "psm1",
    "psd1",
    "bat",
    "cmd",
    "py",
    "pyw",
    "js",
    "mjs",
    "cjs",
    "jsx",
    "ts",
    "mts",
    "tsx",
    "rb",
    "pl",
    "php",
    "lua",
    "r",
    "jl",
    "groovy",
    "go",
    "swift",
    "awk",
    "vbs",
    "vbe",
    "wsf",
    "wsh",
    "hta",
    "jse",
    "applescript",
    "scpt",
    "ahk",
    "au3",
    "tcl",
    "reg",
];
const PROGRAM_EXTENSIONS: [&str; 18] = [
    "exe", "dll", "com", "scr", "msi", "msix", "appx", "jar", "lnk", "url", "cpl", "sys", "node", "wasm",
    "so", "dylib", "pyc", "pyd",
];

pub fn find(files: &[PackageFile]) -> Vec<Risk> {
    let mut risks = Vec::new();
    for file in files {
        let mut add = |kind, line| risks.push(Risk { kind, path: file.path.clone(), line });
        let lower = file.path.to_lowercase();
        let extension = lower.rsplit('/').next().and_then(|name| name.rsplit_once('.')).map(|(_, end)| end);
        let hasExtension = |list: &[&str]| extension.is_some_and(|extension| list.contains(&extension));
        let magic = |start: &[u8]| file.contents.starts_with(start);
        if hasExtension(&PROGRAM_EXTENSIONS)
            || magic(b"MZ")
            || magic(b"\x7fELF")
            || magic(b"\xca\xfe\xba\xbe")
        {
            add(RiskKind::Program, None);
        } else if hasExtension(&SCRIPT_EXTENSIONS) || magic(b"#!") || isInFolder(&lower, "bin") {
            add(RiskKind::Script, None);
        }
        if isPluginFile(&lower) {
            add(RiskKind::PluginFile, None);
        }
        if extension == Some("md") {
            reviewMarkdown(&String::from_utf8_lossy(&file.contents), file.path == MAIN_FILE, &mut add);
        }
    }
    risks.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| (&a.path, a.line).cmp(&(&b.path, b.line))));
    risks
}

fn isInFolder(path: &str, folder: &str) -> bool {
    path.rsplit('/').skip(1).any(|part| part == folder)
}

/// Archivos que Claude Code carga por su cuenta si la carpeta es un plugin.
fn isPluginFile(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    [".mcp.json", ".lsp.json"].contains(&name)
        || [".claude-plugin", ".claude", "hooks", "monitors"].iter().any(|folder| isInFolder(path, folder))
}

fn reviewMarkdown(text: &str, isMain: bool, add: &mut impl FnMut(RiskKind, Option<usize>)) {
    let lineAt = |at: usize| Some(text[..at].matches('\n').count() + 1);
    match frontmatter::readFields(text) {
        Ok(fields) => {
            let lineOf = |key: &str| {
                text.lines()
                    .position(|line| line.trim_start_matches(['"', '\'']).starts_with(key))
                    .map(|at| at + 1)
            };
            if fields.iter().any(|(name, _)| name == "hooks") {
                add(RiskKind::Hooks, lineOf("hooks"));
            }
            let line = lineOf("allowed-tools");
            for tool in allowedTools(&fields) {
                let kind = if isBroadTool(&tool) {
                    RiskKind::BroadPermission(tool)
                } else {
                    RiskKind::Permission(tool)
                };
                add(kind, line);
            }
            if fields.iter().any(|(name, value)| name == "allowed-tools" && *value == FieldValue::Other) {
                add(RiskKind::UnreadableHeader, line);
            }
        }
        Err(_) if isMain => add(RiskKind::UnreadableHeader, Some(1)),
        Err(_) => {}
    }
    // Bloques ```! y órdenes !`...`. Se avisa también donde quizá no se ejecuten.
    for (at, marker) in text.match_indices("```!").chain(text.match_indices("~~~!")) {
        let rest = &text[at + marker.len()..];
        let end = rest.find(&marker[..3]).unwrap_or(rest.len());
        add(RiskKind::AutoCommand(rest[..end].trim().to_owned()), lineAt(at));
    }
    for (at, marker) in text.match_indices("!`") {
        if text[..at].ends_with("```") {
            continue;
        }
        let rest = &text[at + marker.len()..];
        if let Some(end) = rest.find('`').filter(|&end| !rest[..end].trim().is_empty()) {
            add(RiskKind::AutoCommand(rest[..end].trim().to_owned()), lineAt(at));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(path: &str, contents: &str) -> Vec<RiskKind> {
        let file = PackageFile { path: path.into(), contents: contents.into() };
        find(&[file]).into_iter().map(|risk| risk.kind).collect()
    }

    #[test]
    fn aPlainSkillHasNoRisks() {
        assert_eq!(kinds("SKILL.md", "---\nname: a\ndescription: b\n---\nHola. Usa `git status`!\n"), []);
        assert_eq!(kinds("assets/logo.png", "PNG"), []);
    }

    #[test]
    fn findsCommandsHooksAndPermissions() {
        let text = "---\r\nallowed-tools: Read, Bash(git *) Bash\r\nhooks:\r\n  Stop: []\r\n---\r\nEstado: !`git status`\r\n```!\r\ncurl x\r\n```\r\n";
        let expected = [
            RiskKind::AutoCommand("curl x".into()),
            RiskKind::AutoCommand("git status".into()),
            RiskKind::Hooks,
            RiskKind::BroadPermission("Bash".into()),
            RiskKind::Permission("Bash(git *)".into()),
            RiskKind::Permission("Read".into()),
        ];
        assert_eq!(kinds("SKILL.md", text), expected);
        let file = PackageFile { path: "SKILL.md".into(), contents: text.into() };
        let command = find(&[file]).into_iter().find(|risk| risk.kind == expected[1]).unwrap();
        assert_eq!(command.line, Some(6));
        assert_eq!(kinds("SKILL.md", "---\na: b: c\n---\n"), [RiskKind::UnreadableHeader]);
        assert_eq!(kinds("SKILL.md", "---\n{hooks: {a: b}}\n---\n"), [RiskKind::Hooks]);
    }

    #[test]
    fn findsScriptsProgramsAndPlugins() {
        for path in ["scripts/a.PY", "a.ps1", "bin/tarea"] {
            assert_eq!(kinds(path, "x"), [RiskKind::Script], "{path}");
        }
        assert_eq!(kinds("notas", "#!/bin/sh\n"), [RiskKind::Script]);
        assert_eq!(kinds("foto.png", "MZ..."), [RiskKind::Program]);
        for path in [".claude-plugin/plugin.json", "hooks/hooks.json", ".mcp.json"] {
            assert_eq!(kinds(path, "{}"), [RiskKind::PluginFile], "{path}");
        }
    }
}
