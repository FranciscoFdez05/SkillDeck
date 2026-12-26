// Recuento de usos sobre registros de ejemplo en carpetas temporales.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::logs::{called, failed, lines, message, reply, typed};
use serde_json::{Value, json};
use skilldeck::core::claude::discovery::{Locations, scan};
use skilldeck::core::claude::usage::{Cost, Tokens, Usage, UsageData, assign, load};
use skilldeck::core::cleanup::{self, Data, History, Reason};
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

#[test]
fn measuresTheTokensOfEachUse() {
    let fixture = Fixture::new();
    let mut plugin = reply("m5", "revisar", &at(6), [10, 0, 5]);
    plugin["attributionPlugin"] = json!("extra");
    let first = [
        typed("resumen", &at(2), "C:/x"),
        reply("m1", "resumen", &at(2), [100, 1000, 10]),
        // Cada parte de una respuesta repite la misma cifra.
        reply("m1", "resumen", &at(2), [100, 1000, 10]),
        reply("m2", "resumen", &at(2), [50, 2000, 40]),
        reply("m9", "otra", &at(2), [999, 999, 999]),
        message("sigue", &at(3)),
        called("t1", "resumen", &at(4), "C:/x"),
        reply("m3", "resumen", &at(4), [200, 0, 100]),
        typed("resumen", &at(5), "C:/x"),
        called("t2", "extra:revisar", &at(6), "C:/x"),
        plugin,
    ];
    fixture.log("a", &first);
    // La sesión se copió a medias y siguió por otro lado.
    let mut copy = first[..3].to_vec();
    copy.push(reply("m4", "resumen", &at(2), [2, 0, 1]));
    fixture.log("b", &copy);
    let usage = fixture.known();
    let totals: Vec<Option<u64>> = usage.uses.iter().map(|used| Some(used.tokens()?.total())).collect();
    assert_eq!(totals, [Some(15), None, Some(300), Some(1110 + 2090 + 3)]);
    let cost = Cost::of(usage.uses.iter().filter(|used| used.name == "resumen")).unwrap();
    assert_eq!(cost.tokens, Tokens { input: 352, cached: 3000, output: 151 });
    assert_eq!((cost.measured, cost.average()), (2, 1752), "sin contar el uso que no se midió");
    assert_eq!(Cost::of(&[]), None);

    // Si una respuesta deja de entenderse, no se da una cifra a medias.
    let mut odd = reply("m2", "resumen", &at(2), [50, 0, 1]);
    odd["message"]["usage"] = json!({"tokens": 5});
    let fixture = Fixture::new();
    fixture.log("a", &[first[0].clone(), first[1].clone(), odd]);
    assert_eq!(fixture.known().uses[0].tokens(), None);
}

#[test]
fn updatingKeepsTheOldHistory() {
    let fixture = Fixture::new();
    fixture.log("a", &[typed("borrada", &at(2), "C:/x")]);
    fixture.log("b", &[typed("viva", &at(3), "C:/x"), reply("m1", "viva", &at(3), [10, 0, 5])]);
    fixture.known();
    // Como lo guardaba la versión anterior, que no leía los tokens.
    let path = fixture.path("data/usage.json");
    let mut store: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    store["version"] = json!(1);
    for record in store["logs"].as_object_mut().unwrap().values_mut() {
        record["uses"][0].as_object_mut().unwrap().remove("replies");
    }
    fs::write(&path, store.to_string()).unwrap();
    fs::remove_file(fixture.path("claude/projects/p/a.jsonl")).unwrap();
    let usage = fixture.known();
    assert_eq!(fixture.names(), ["viva", "borrada"]);
    assert_eq!(usage.uses[0].tokens().unwrap().total(), 15);
    assert_eq!(usage.uses[1].tokens(), None);
    // Queda una copia idéntica, que se puede poner de nuevo en su sitio.
    let copy = fixture.path("data/usage.v1.json");
    assert_eq!(fs::read_to_string(&copy).unwrap(), store.to_string());
    fs::copy(&copy, &path).unwrap();
    assert_eq!(fixture.known(), usage);
}

#[test]
fn keepsADamagedCountAside() {
    let fixture = Fixture::new();
    fixture.log("a", &[typed("viva", &at(3), "C:/x")]);
    fixture.write("data/usage.json", "{roto");
    assert_eq!(fixture.names(), ["viva"]);
    assert_eq!(fs::read_to_string(fixture.path("data/usage.json.bad")).unwrap(), "{roto");
}

#[test]
fn proposesOnlyWhatMayBeLeftOver() {
    use std::time::{Duration, SystemTime};

    let fixture = Fixture::new();
    let good = "---\ndescription: Resume textos largos cuando se pide.\n---\nHola\n";
    let broken = "---\ndescription: Resume textos largos cuando se pide.\ncontext: raro\n---\nHola\n";
    let project = fixture.path("web");
    let now: SystemTime = chrono::DateTime::parse_from_rfc3339("2026-12-26T10:00:00Z").unwrap().into();
    let day = Duration::from_secs(24 * 60 * 60);
    for (path, text, age) in [
        ("claude/skills/olvidada", good, 90),
        ("claude/skills/nueva", good, 1),
        ("claude/skills/usada", good, 90),
        ("claude/skills/cara", good, 90),
        ("claude/skills/rota", broken, 1),
        ("claude/skills/apagada", good, 90),
        ("claude/skills/doble", good, 1),
        ("web/.claude/skills/doble", good, 1),
        ("claude/skills/synced/x/lectura", good, 90),
    ] {
        fixture.write(&format!("{path}/SKILL.md"), text);
        let file = fs::File::options().write(true).open(fixture.path(&format!("{path}/SKILL.md"))).unwrap();
        file.set_modified(now - day * age).unwrap();
    }
    fixture.write("claude/settings.json", r#"{"skillOverrides": {"apagada": "off"}}"#);
    let start = "2026-12-10T10:00:00.000Z";
    let log = [
        message("hola", start),
        typed("olvidada", "2026-12-10T09:00:00.000Z", "C:/x"),
        typed("usada", &at(2), "C:/x"),
        reply("m1", "usada", &at(2), [10, 0, 5]),
        typed("cara", &at(3), "C:/x"),
        reply("m2", "cara", &at(3), [10, 1_500_000, 5]),
    ];
    fixture.log("a", &log);
    let skills = scan(&Locations { claudeDir: fixture.path("claude"), projects: vec![project] }).skills;
    let conflicts = skilldeck::core::skill::precedence::findConflicts(&skills);
    let look = |usage: Option<&UsageData>, now| {
        let (uses, costs) = match usage {
            Some(UsageData::Known(usage)) => {
                let uses = assign(&skills, usage);
                let costs = uses.iter().map(|own| Cost::of(own.iter().map(|&at| &usage.uses[at]))).collect();
                (uses, costs)
            }
            _ => (vec![Vec::new(); skills.len()], vec![None; skills.len()]),
        };
        let data = Data { skills: &skills, conflicts: &conflicts, usage, uses: &uses, costs: &costs };
        cleanup::find(&data, now)
    };
    let usage = fixture.load();
    let (found, history) = look(Some(&usage), now);
    // Los registros cubren menos de 60 días: se mira desde que empiezan.
    let since: SystemTime = chrono::DateTime::parse_from_rfc3339(start).unwrap().into();
    assert_eq!(history, History::Since(since));
    let summary: Vec<(&str, bool)> =
        found.iter().map(|found| (found.skill.key.as_str(), found.sharesKey)).collect();
    assert_eq!(summary, [("olvidada", false), ("rota", false), ("doble", true), ("cara", false)]);
    assert_eq!(found[0].reasons, [Reason::Unused(since)]);
    assert!(matches!(&found[1].reasons[..], [Reason::Problems(problems)] if problems.len() == 1));
    assert!(matches!(found[2].reasons[..], [Reason::Repeated { .. }]));
    assert_eq!(found[3].reasons, [Reason::Costly(1_500_015)]);

    // Con el tiempo, el plazo pasa a ser de 60 días.
    let later = now + day * 90;
    assert_eq!(look(Some(&usage), later).1, History::Since(later - day * 60));
    // Sin datos suficientes no se acusa a ninguna de no usarse.
    for (usage, now, expected) in [
        (Some(&usage), since + day * 6, History::TooShort),
        (Some(&UsageData::Unknown), now, History::Unknown),
        (None, now, History::Loading),
    ] {
        let (found, history) = look(usage, now);
        assert_eq!(history, expected);
        assert!(!found.iter().any(cleanup::Candidate::isUnused));
    }
}
