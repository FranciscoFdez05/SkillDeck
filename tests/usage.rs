// Recuento de usos sobre registros de ejemplo en carpetas temporales.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::logs::{called, failed, lines, message, typed};
use serde_json::{Value, json};
use skilldeck::core::claude::discovery::{Locations, scan};
use skilldeck::core::claude::usage::{Usage, UsageData, assign, load};
use tempfile::TempDir;

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self { root: tempfile::tempdir().unwrap() }
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn log(&self, name: &str, entries: &[Value]) {
        self.write(&format!("claude/projects/p/{name}.jsonl"), &lines(entries));
    }

    fn load(&self) -> UsageData {
        load(&self.path("claude"), &self.path("data"))
    }

    fn known(&self) -> Usage {
        match self.load() {
            UsageData::Known(usage) => usage,
            UsageData::Unknown => panic!("sin datos"),
        }
    }

    fn names(&self) -> Vec<String> {
        self.known().uses.into_iter().map(|used| used.name).collect()
    }
}

const DAY: &str = "2026-12-2";

fn at(day: u8) -> String {
    format!("{DAY}{day}T10:00:00.000Z")
}

#[test]
fn countsRealUsesOnce() {
    let fixture = Fixture::new();
    let mut copy = called("t1", "resumen", &at(3), "C:/x");
    copy["type"] = json!("api-request-blob");
    let mut meta = typed("resumen", &at(4), "C:/x");
    meta["isMeta"] = json!(true);
    let first = [
        message("hola", &at(2)),
        called("t1", "resumen", &at(3), "C:/x"),
        copy,
        meta,
        message("Mira esto: <command-name>/resumen</command-name> y \"Skill\"", &at(4)),
        called("t2", "resumen", &at(4), "C:/x"),
        failed("t2", &at(4)),
        typed("sub:otro", &at(5), "C:/x"),
    ];
    fixture.log("a", &first);
    // Al continuar una sesión, Claude Code copia los mensajes anteriores.
    fixture.log("b", &first[..2]);
    fixture.log("c/subagents/d", &[called("t3", "resumen", &at(6), "C:/x")]);
    assert_eq!(fixture.names(), ["resumen", "sub:otro", "resumen"]);
    let usage = fixture.known();
    assert_eq!(usage.uses.iter().map(|used| used.byClaude).collect::<Vec<_>>(), [true, false, true]);
    let since = chrono::DateTime::parse_from_rfc3339(&at(2)).unwrap();
    assert_eq!(usage.since, Some(since.into()));
}

#[test]
fn neverInventsData() {
    let fixture = Fixture::new();
    assert_eq!(fixture.load(), UsageData::Unknown, "sin registros");
    fixture.log("a", &[json!({"kind": "otro formato", "text": "x"})]);
    assert_eq!(fixture.load(), UsageData::Unknown, "formato desconocido");
    fixture.log("a", &[message("hola", &at(2))]);
    assert_eq!(fixture.names(), Vec::<String>::new());

    // Una llamada que ya no se entiende invalida el recuento entero.
    let mut odd = called("t1", "x", &at(3), "C:/x");
    odd["message"]["content"][0]["input"] = json!({"skillName": "x"});
    fixture.log("b", &[called("t0", "x", &at(3), "C:/x"), odd.clone()]);
    assert_eq!(fixture.load(), UsageData::Unknown);
    assert_eq!(fixture.load(), UsageData::Unknown, "también desde lo guardado");
    fixture.log("b", &[odd, failed("t1", &at(3))]);
    assert_eq!(fixture.names(), Vec::<String>::new());
    let mut undated = typed("x", &at(3), "C:/x");
    undated["timestamp"] = json!("ayer");
    fixture.log("c", &[undated]);
    assert_eq!(fixture.load(), UsageData::Unknown);
}

#[test]
fn keepsWhatClaudeCodeDeletesAndReadsWhatGrows() {
    let fixture = Fixture::new();
    fixture.log("a", &[called("t1", "uno", &at(2), "C:/x")]);
    // La última línea está a medias: la sesión sigue abierta.
    fixture.write(
        "claude/projects/p/b.jsonl",
        &format!("{}{{\"type\":\"user\",\"x\":\"<command-name>", lines(&[message("a", &at(3))])),
    );
    assert_eq!(fixture.names(), ["uno"]);
    fs::remove_file(fixture.path("claude/projects/p/a.jsonl")).unwrap();
    fixture.log("b", &[message("a", &at(3)), typed("dos", &at(4), "C:/x")]);
    assert_eq!(fixture.names(), ["dos", "uno"]);
    fs::write(fixture.path("data/usage.json"), "{roto").unwrap();
    assert_eq!(fixture.names(), ["dos"]);
}

#[test]
fn givesEachUseToTheSkillThatRan() {
    let fixture = Fixture::new();
    let project = fixture.path("web");
    fixture.write("claude/skills/comun/SKILL.md", "a");
    fixture.write("web/.claude/skills/comun/SKILL.md", "a");
    fixture.write("web/.claude/skills/propia/SKILL.md", "a");
    fixture.write("claude/commands/sub/otro.md", "a");
    let inside = project.join("src").to_string_lossy().to_uppercase();
    fixture.log(
        "a",
        &[
            typed("comun", &at(2), &inside),
            typed("propia", &at(3), &inside),
            typed("propia", &at(4), "C:/fuera"),
            typed("sub:otro", &at(5), "C:/fuera"),
            typed("clear", &at(6), &inside),
        ],
    );
    let skills =
        scan(&Locations { claudeDir: fixture.path("claude"), projects: vec![project.clone()] }).skills;
    let assigned = assign(&skills, &fixture.known());
    let count = |file: &Path| {
        let index = skills.iter().position(|skill| skill.file == file).unwrap();
        assigned[index].len()
    };
    assert_eq!(count(&fixture.path("claude").join("skills").join("comun").join("SKILL.md")), 1);
    assert_eq!(count(&project.join(".claude").join("skills").join("comun").join("SKILL.md")), 0);
    assert_eq!(count(&project.join(".claude").join("skills").join("propia").join("SKILL.md")), 1);
    assert_eq!(count(&fixture.path("claude").join("commands").join("sub").join("otro.md")), 1);
}
