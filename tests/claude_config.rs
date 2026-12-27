// Instrucciones, memoria y plugins de Claude Code, en carpetas temporales.

use std::fs;
use std::path::{Path, PathBuf};

use skilldeck::core::claude::assistant::AssistantError;
use skilldeck::core::claude::documents::{Document, DocumentKind};
use skilldeck::core::claude::plugins;
use skilldeck::core::error::CoreError;
use skilldeck::core::workspace::{Level, Workspace};
use tempfile::TempDir;

fn workspace(root: &TempDir) -> Workspace {
    Workspace {
        claudeDir: root.path().join("claude"),
        dataDir: root.path().join("data"),
        trash: |path| fs::remove_file(path).map_err(|error| error.to_string()),
    }
}

fn document(kind: DocumentKind, path: PathBuf) -> Document {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    Document { kind, name, exists: path.exists(), path }
}

#[test]
fn savesInstructionsWithoutLosingAnything() {
    let root = tempfile::tempdir().unwrap();
    let workspace = workspace(&root);
    let file = document(DocumentKind::Instructions, workspace.claudeDir.join("CLAUDE.md"));
    assert_eq!(workspace.readDocument(&file).unwrap(), None);
    workspace.saveDocument(&file, None, "uno\n", false).unwrap();
    assert!(workspace.documentHistory(&file).is_empty(), "no había nada que copiar");

    // Alguien lo ha creado mientras tanto: no se pisa.
    let result = workspace.saveDocument(&file, None, "otro\n", false);
    assert!(matches!(result, Err(CoreError::ChangedOnDisk)));
    assert_eq!(fs::read_to_string(&file.path).unwrap(), "uno\n");

    fs::write(&file.path, "a\r\nb\r\n").unwrap();
    workspace.saveDocument(&file, Some("a\r\nb\r\n"), "a\nb\nc\n", false).unwrap();
    assert_eq!(fs::read_to_string(&file.path).unwrap(), "a\r\nb\r\nc\r\n");
    let history = workspace.documentHistory(&file);
    assert_eq!(fs::read_to_string(&history[0].content).unwrap(), "a\r\nb\r\n");
}

#[test]
fn deletingANoteCleansTheIndex() {
    let root = tempfile::tempdir().unwrap();
    let workspace = workspace(&root);
    let folder = workspace.claudeDir.join("projects/x/memory");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("MEMORY.md"), "- [A](a.md) — uno\n- [B](b.md) — dos\n").unwrap();
    fs::write(folder.join("a.md"), "uno").unwrap();
    let note = document(DocumentKind::Memory, folder.join("a.md"));
    workspace.deleteDocument(&note).unwrap();
    assert!(!note.path.exists());
    assert_eq!(fs::read_to_string(folder.join("MEMORY.md")).unwrap(), "- [B](b.md) — dos\n");
    assert_eq!(workspace.documentHistory(&note).len(), 1);
}

/// Un `claude` de mentira que anota el plugin si `works`, o falla si no.
#[cfg(windows)]
fn fakeInstaller(folder: &Path, works: bool) -> PathBuf {
    let done = "{\"plugins\": {\"uno@oficial\": [{\"scope\": \"user\"}]}}";
    fs::write(folder.join("done.json"), done).unwrap();
    let program = folder.join(if works { "claude.cmd" } else { "roto.cmd" });
    let script = if works {
        "@echo off\r\necho %* > \"%~dp0arguments.txt\"\r\nmkdir \"%CLAUDE_CONFIG_DIR%\\plugins\"\r\n\
         copy \"%~dp0done.json\" \"%CLAUDE_CONFIG_DIR%\\plugins\\installed_plugins.json\" > nul\r\n"
    } else {
        "@echo off\r\necho no existe 1>&2\r\nexit /b 1\r\n"
    };
    fs::write(&program, script).unwrap();
    program
}

#[cfg(windows)]
#[test]
fn installsWithClaudeCode() {
    let root = tempfile::tempdir().unwrap();
    let (claude, work) = (root.path().join("claude"), root.path().join("trabajo"));
    let broken = plugins::install(&fakeInstaller(root.path(), false), &claude, &work, "uno@oficial");
    assert_eq!(broken, Err(AssistantError::Failed("no existe".into())));
    let program = fakeInstaller(root.path(), true);
    let unsafeId = plugins::install(&program, &claude, &work, "uno@oficial & calc");
    assert!(unsafeId.is_err() && !root.path().join("arguments.txt").exists(), "no llega a ejecutarse");
    plugins::install(&program, &claude, &work, "uno@oficial").unwrap();
    let arguments = fs::read_to_string(root.path().join("arguments.txt")).unwrap();
    assert_eq!(arguments.trim(), "plugin install uno@oficial --scope user");
}

#[test]
fn createsRulesInTheirPlace() {
    let root = tempfile::tempdir().unwrap();
    let workspace = workspace(&root);
    let project = Level::Project(root.path().join("web"));
    let patterns = ["src/**/*.{ts,tsx}".to_owned()];
    let path = workspace.createRule(&project, "react", &patterns).unwrap();
    assert_eq!(path, root.path().join("web/.claude/rules/react.md"));
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text, "---\npaths:\n  - \"src/**/*.{ts,tsx}\"\n---\n\n# react\n");
    let repeated = workspace.createRule(&project, "react", &[]);
    assert!(matches!(repeated, Err(CoreError::AlreadyExists(_))));
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    assert!(matches!(workspace.createRule(&project, "../x", &[]), Err(CoreError::InvalidName)));
    let personal = workspace.createRule(&Level::Personal, "git", &[]).unwrap();
    assert_eq!(personal, workspace.claudeDir.join("rules/git.md"));
    assert_eq!(fs::read_to_string(personal).unwrap(), "# git\n");
}
