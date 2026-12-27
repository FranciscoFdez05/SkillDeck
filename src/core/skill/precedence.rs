//! Nombres repetidos y cuál usa Claude Code, según su documentación.

use crate::core::skill::{Kind, Origin, Skill};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Wins,
    Loses,
    /// Mismo nivel y mismo tipo: la documentación no lo define.
    Undefined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    SkillOverCommand,
    PersonalOverProject,
    SameLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conflict {
    pub other: usize,
    pub outcome: Outcome,
    pub rule: Rule,
}

/// Si ambas pueden estar disponibles en la misma sesión con nombre sin prefijo.
fn shareSession(a: &Origin, b: &Origin) -> bool {
    match (a, b) {
        (Origin::Synced | Origin::Plugin(_) | Origin::Builtin, _)
        | (_, Origin::Synced | Origin::Plugin(_) | Origin::Builtin) => false,
        (Origin::Project(first), Origin::Project(second)) => first == second,
        _ => true,
    }
}

fn shareName(a: &Skill, b: &Skill) -> bool {
    a.answersTo(&b.key) || b.answersTo(&a.key) || a.command == b.command
}

fn compare(a: &Skill, b: &Skill) -> (Outcome, Rule) {
    let outcome = |wins| if wins { Outcome::Wins } else { Outcome::Loses };
    if a.kind != b.kind {
        return (outcome(a.kind == Kind::Skill), Rule::SkillOverCommand);
    }
    match (&a.origin, &b.origin) {
        (Origin::Personal, Origin::Project(_)) => (Outcome::Wins, Rule::PersonalOverProject),
        (Origin::Project(_), Origin::Personal) => (Outcome::Loses, Rule::PersonalOverProject),
        _ => (Outcome::Undefined, Rule::SameLevel),
    }
}

/// Conflictos de cada skill, en el mismo orden que la lista.
pub fn findConflicts(skills: &[Skill]) -> Vec<Vec<Conflict>> {
    skills
        .iter()
        .enumerate()
        .map(|(index, skill)| {
            skills
                .iter()
                .enumerate()
                .filter(|(other, candidate)| {
                    *other != index
                        && shareSession(&skill.origin, &candidate.origin)
                        && shareName(skill, candidate)
                })
                .map(|(other, candidate)| {
                    let (outcome, rule) = compare(skill, candidate);
                    Conflict { other, outcome, rule }
                })
                .collect()
        })
        .collect()
}
