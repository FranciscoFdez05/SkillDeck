// Mejora con IA usando un `claude` simulado: no gasta cuota ni usa la red.
#![cfg(windows)]

mod common;

use std::fs;
use std::time::{Duration, Instant};

use common::fake_claude;
use skilldeck::core::claude::assistant::{AssistantError, Job, Proposal, Request, findClaude, start};
use skilldeck::core::storage::config::Language;

fn request(text: &str) -> Request {
    Request { text: text.into(), wishes: "más ñ".into(), findings: Vec::new(), language: Language::Spanish }
}

fn wait(job: &Job) -> Result<Proposal, AssistantError> {
    let started = Instant::now();
    loop {
        if let Some(result) = job.poll() {
            return result;
        }
        assert!(started.elapsed() < Duration::from_secs(290), "sin respuesta");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn sendsTheSkillWithoutToolsAndReadsTheAnswer() {
    let folder = tempfile::tempdir().unwrap();
    let program = fake_claude::answering(folder.path(), "Listo.", "nuevo ñ");
    let job = start(program, folder.path().join("trabajo"), request("viejo ñ\n"), || {});
    assert_eq!(wait(&job).unwrap(), Proposal { text: "nuevo ñ\n".into(), summary: "Listo.".into() });
    let received = fs::read_to_string(folder.path().join("received.txt")).unwrap();
    assert!(received.contains("viejo ñ") && received.contains("más ñ"));
    let arguments = fs::read_to_string(folder.path().join("arguments.txt")).unwrap();
    for expected in ["-p", "--safe-mode", "--tools \"\"", "--no-session-persistence", "--strict-mcp-config"] {
        assert!(arguments.contains(expected), "falta {expected}: {arguments}");
    }
}

#[test]
fn reportsAMissingProgram() {
    let folder = tempfile::tempdir().unwrap();
    let job = start(folder.path().join("no.exe"), folder.path().join("t"), request("x"), || {});
    assert!(matches!(wait(&job), Err(AssistantError::Failed(_))));
}

#[test]
fn cancellingStopsEveryProcess() {
    let folder = tempfile::tempdir().unwrap();
    let program = fake_claude::slow(folder.path());
    let job = start(program, folder.path().join("t"), request("x"), || {});
    let started = Instant::now();
    while !folder.path().join("started.txt").exists() {
        assert!(started.elapsed() < Duration::from_secs(20), "no arranca");
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(job);
    std::thread::sleep(Duration::from_secs(5));
    assert!(!folder.path().join("finished.txt").exists(), "un proceso siguió en marcha");
}

/// Llama al Claude Code instalado con una skill de ejemplo.
/// `cargo test --test assistant -- --ignored --nocapture`
#[test]
#[ignore = "gasta cuota de la cuenta"]
fn realClaudeImprovesASample() {
    let folder = tempfile::tempdir().unwrap();
    let sample = "---\nname: notas\ndescription: Ayuda con notas\nx-propio: 7\n---\n\n# Notas\n\nHaz un resumen de las notas que te pasen y ponlo bonito.\n";
    let request = Request {
        text: sample.into(),
        wishes: String::new(),
        findings: vec!["La descripción es muy corta. Di qué hace y cuándo usarla.".into()],
        language: Language::Spanish,
    };
    let job = start(findClaude().expect("Claude Code instalado"), folder.path().join("t"), request, || {});
    let proposal = wait(&job).unwrap();
    println!("RESUMEN: {}\n{}", proposal.summary, proposal.text);
    assert!(proposal.text.starts_with("---\nname: notas\n") && proposal.text.contains("x-propio: 7"));
    assert_ne!(proposal.text, sample);
}

/// Usa el Claude Code instalado: `cargo test -- --ignored`. No gasta cuota.
#[test]
#[ignore = "necesita Claude Code"]
fn realClaudeListsItsBuiltins() {
    let folder = tempfile::tempdir().unwrap();
    let skills = skilldeck::core::claude::builtins::load(folder.path()).unwrap();
    let mut names: Vec<&str> = skills.iter().map(|skill| skill.command.as_str()).collect();
    names.sort_unstable();
    println!("{}: {}", names.len(), names.join(" "));
    for expected in ["/init", "/code-review", "/status"] {
        assert!(names.contains(&expected), "falta {expected}");
    }
}
