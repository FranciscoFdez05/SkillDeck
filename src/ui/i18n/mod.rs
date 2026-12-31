//! Textos de la interfaz en español e inglés.

mod messages;
mod strings;

use std::time::SystemTime;

use chrono::{DateTime, Datelike, Local};

use crate::core::skill::Origin;
use crate::core::storage::config::Language;
pub use messages::{
    agentIssueText, assistantErrorText, backupText, cleanupText, conflictText, disabledText, errorText,
    fieldHelp, installErrorText, issueText, linesText, measuredText, moreText, reasonText, restoredText,
    riskText, ruleProblemText, ruleRiskText, sessionText, sizeText, tokensText, updateText, usageLabel,
    usageText, wholeNumber,
};
pub use strings::Texts;
use strings::{ENGLISH, SPANISH};

pub fn textsFor(language: Language) -> &'static Texts {
    match language {
        Language::Spanish => &SPANISH,
        Language::English => &ENGLISH,
    }
}

pub fn formatDate(language: Language, time: SystemTime) -> String {
    const SPANISH_MONTHS: [&str; 12] =
        ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];
    const ENGLISH_MONTHS: [&str; 12] =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let date: DateTime<Local> = time.into();
    let months = match language {
        Language::Spanish => SPANISH_MONTHS,
        Language::English => ENGLISH_MONTHS,
    };
    format!("{} {} {}", date.day(), months[date.month0() as usize], date.year())
}

pub fn formatDateTime(language: Language, time: SystemTime) -> String {
    let local: DateTime<Local> = time.into();
    format!("{}, {}", formatDate(language, time), local.format("%H:%M"))
}

pub fn countText(language: Language, count: usize) -> String {
    match (language, count) {
        (_, 1) => "1 skill".to_owned(),
        _ => format!("{count} skills"),
    }
}

pub fn originLabel(texts: &Texts, origin: &Origin) -> String {
    match origin {
        Origin::Personal => texts.personal.to_owned(),
        Origin::Project(root) => root.file_name().unwrap_or(root.as_os_str()).to_string_lossy().into_owned(),
        Origin::Synced => texts.synced.to_owned(),
        Origin::Plugin(name) => name.clone(),
        Origin::Builtin => texts.builtin.to_owned(),
    }
}
