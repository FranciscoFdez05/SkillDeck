// CLAUDE.md y memoria automática de cada proyecto, en carpetas temporales.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::logs::{lines, message, typed};
use serde_json::json;
use skilldeck::core::claude::notes::{Place, ProjectNotes, find};
use skilldeck::core::claude::usage::{UsageData, load};

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Nombre que da Claude Code a la carpeta de un proyecto.
fn folderName(path: &Path) -> String {
    path.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

fn names(notes: &[ProjectNotes]) -> Vec<String> {
    notes
        .iter()
        .map(|found| match &found.place {
            Place::Personal => "personal".to_owned(),
            Place::Project(root) => root.file_name().unwrap().to_string_lossy().into_owned(),
            Place::Unknown(name) => format!("? {name}"),
        })
        .collect()
}

fn files(notes: &[skilldeck::core::claude::notes::Note]) -> Vec<String> {
    notes.iter().map(|note| note.path.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[test]
fn findsWhatClaudeKnowsOfEachProject() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    let claudeDir = root.join("home/.claude");
    let sessions = claudeDir.join("projects");
    let at = "2026-12-20T10:00:00.000Z";
    let logOf = |folder: &Path, cwd: &Path, command: &str| {
        let entries = [json!({"type": "summary"}), typed(command, at, &cwd.to_string_lossy())];
        write(&sessions.join(folderName(folder)).join("a.jsonl"), &lines(&entries));
    };

    write(&claudeDir.join("CLAUDE.md"), "# Para todos\n");
    // Con acento, `/init` y memoria.
    let omerta: PathBuf = root.join("Omertà");
    logOf(&omerta, &omerta, "init");
    write(&omerta.join("CLAUDE.md"), "\u{feff}# Omertà\n\nCompila con cargo.\n");
    write(&omerta.join(".claude/CLAUDE.md"), "x");
    let memory = sessions.join(folderName(&omerta)).join("memory");
    for name in ["MEMORY.md", "A.md", "z.md", "otro.txt"] {
        write(&memory.join(name), name);
    }
    // La sesión se abrió en una subcarpeta; la memoria está en la raíz.
    let repo = root.join("repo");
    logOf(&repo.join("src"), &repo.join("src"), "otra");
    write(&sessions.join(folderName(&repo)).join("memory/MEMORY.md"), "nota");
    // Sin registros no se sabe de qué proyecto es.
    write(&sessions.join("C--perdido/memory/MEMORY.md"), "nota");
    // Abierto sin dejar nada, y añadido a SkillDeck sin haberlo abierto.
    let empty = root.join("vacio");
    logOf(&empty, &empty, "otra");
    let added = root.join("anadido");
    write(&added.join("CLAUDE.md"), "x");
    // La carpeta del usuario no repite el personal.
    let home = root.join("home");
    logOf(&home, &home, "otra");

    let UsageData::Known(usage) = load(&claudeDir, &root.join("data")) else { panic!("sin usos") };
    let found = find(&claudeDir, &[added, omerta], Some(&usage));
    assert_eq!(names(&found), ["personal", "anadido", "Omertà", "repo", "? C--perdido"]);
    assert_eq!(files(&found[2].instructions), ["CLAUDE.md", "CLAUDE.md"]);
    assert_eq!(found[2].instructions[0].lines[0], "# Omertà");
    assert_eq!(files(&found[2].memory), ["MEMORY.md", "A.md", "z.md"]);
    assert!(found[2].lastInit.is_some());
    assert!(found[1].lastInit.is_none());
}

#[test]
fn staysEmptyWithoutClaudeCode() {
    let temporary = tempfile::tempdir().unwrap();
    assert!(find(&temporary.path().join("nada"), &[], None).is_empty());
    write(
        &temporary.path().join("projects/p/a.jsonl"),
        &lines(&[message("hola", "2026-12-20T10:00:00.000Z")]),
    );
    assert!(find(temporary.path(), &[], None).is_empty());
}
