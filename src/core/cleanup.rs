//! Skills activas que quizá sobren o necesiten arreglo. Solo propone.

use std::time::{Duration, SystemTime};

use crate::core::claude::usage::{Cost, UsageData};
use crate::core::skill::precedence::{Conflict, Outcome, Rule};
use crate::core::skill::review::{IssueKind, review};
use crate::core::skill::{Origin, Skill};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// Sin usos en este tiempo, se propone desactivarla.
const UNUSED_AFTER: Duration = Duration::from_secs(60 * DAY.as_secs());
/// Con menos registros, no haber usado una skill no dice nada.
const MIN_HISTORY: Duration = Duration::from_secs(7 * DAY.as_secs());
/// Media de tokens por uso desde la que una skill se considera cara.
const COSTLY_FROM: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// Ningún uso desde esa fecha.
    Unused(SystemTime),
    /// Fallos que cambian cómo funciona, no consejos de estilo.
    Problems(Vec<IssueKind>),
    /// Otra con el mismo nombre se usa en su lugar, o no se sabe cuál de las dos.
    Repeated { rule: Rule, winner: Origin },
    /// Media de tokens por uso.
    Costly(u64),
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub skill: Skill,
    /// Al menos uno.
    pub reasons: Vec<Reason>,
    /// Otra skill tiene la misma clave en los ajustes de Claude Code, así que
    /// desactivar una puede desactivar también la otra.
    pub sharesKey: bool,
}

impl Candidate {
    pub fn isUnused(&self) -> bool {
        self.reasons.iter().any(|reason| matches!(reason, Reason::Unused(_)))
    }
}

/// Si se ha podido saber qué skills no se usan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    Since(SystemTime),
    Loading,
    Unknown,
    TooShort,
}

pub struct Data<'a> {
    pub skills: &'a [Skill],
    pub conflicts: &'a [Vec<Conflict>],
    /// `None` mientras se leen los registros.
    pub usage: Option<&'a UsageData>,
    pub uses: &'a [Vec<usize>],
    pub costs: &'a [Option<Cost>],
}

pub fn find(data: &Data<'_>, now: SystemTime) -> (Vec<Candidate>, History) {
    let history = historyOf(data.usage, now);
    let mut candidates: Vec<Candidate> = (0..data.skills.len())
        // Las de solo lectura no se pueden desactivar desde aquí.
        .filter(|&index| data.skills[index].enabled && !data.skills[index].isReadOnly())
        .filter_map(|index| {
            let skill = &data.skills[index];
            let reasons = reasonsFor(data, index, history);
            let active = |conflict: &&Conflict| data.skills[conflict.other].enabled;
            let sharesKey = data.conflicts[index]
                .iter()
                .filter(active)
                .any(|conflict| data.skills[conflict.other].key == skill.key);
            (!reasons.is_empty()).then(|| Candidate { skill: skill.clone(), reasons, sharesKey })
        })
        .collect();
    candidates.sort_by_cached_key(|candidate| {
        let order = match candidate.reasons[0] {
            Reason::Unused(_) => 0,
            Reason::Problems(_) => 1,
            Reason::Repeated { .. } => 2,
            Reason::Costly(_) => 3,
        };
        (order, candidate.skill.name.to_lowercase())
    });
    (candidates, history)
}

fn historyOf(usage: Option<&UsageData>, now: SystemTime) -> History {
    let since = match usage {
        None => return History::Loading,
        Some(UsageData::Unknown) => return History::Unknown,
        Some(UsageData::Known(usage)) => usage.since,
    };
    let Some(since) = since else { return History::Unknown };
    match now.duration_since(since) {
        Ok(covered) if covered >= MIN_HISTORY => History::Since(since.max(now - UNUSED_AFTER)),
        _ => History::TooShort,
    }
}

fn reasonsFor(data: &Data<'_>, index: usize, history: History) -> Vec<Reason> {
    let skill = &data.skills[index];
    let mut reasons = Vec::new();
    if let (History::Since(start), Some(UsageData::Known(usage))) = (history, data.usage) {
        // Una skill recién creada o cambiada aún no ha tenido ocasión de usarse.
        let isOld = skill.modified.is_some_and(|modified| modified < start);
        let isUsed = data.uses[index].iter().any(|&position| usage.uses[position].time() >= start);
        if isOld && !isUsed {
            reasons.push(Reason::Unused(start));
        }
    }
    let exists = |path: &str| skill.folder.join(path).exists();
    let problems: Vec<IssueKind> = review(&skill.lines.join("\n"), skill.kind, &exists)
        .into_iter()
        .map(|issue| issue.kind)
        .filter(|kind| {
            matches!(
                kind,
                IssueKind::InvalidFrontmatter(_)
                    | IssueKind::MissingDescription
                    | IssueKind::MissingFile(_)
                    | IssueKind::InvalidValue { .. }
            )
        })
        .collect();
    if !problems.is_empty() {
        reasons.push(Reason::Problems(problems));
    }
    let beaten = data.conflicts[index]
        .iter()
        .find(|conflict| conflict.outcome != Outcome::Wins && data.skills[conflict.other].enabled);
    if let Some(conflict) = beaten {
        let winner = data.skills[conflict.other].origin.clone();
        reasons.push(Reason::Repeated { rule: conflict.rule, winner });
    }
    if let Some(average) = data.costs[index].map(|cost| cost.average()).filter(|&cost| cost >= COSTLY_FROM) {
        reasons.push(Reason::Costly(average));
    }
    reasons
}
