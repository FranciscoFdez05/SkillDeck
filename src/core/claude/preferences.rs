//! Ajustes de Claude Code que se pueden cambiar desde SkillDeck, en el
//! `settings.json` personal.

use std::path::Path;

use serde_json::Value;

use super::settings::{readSettings, setField, setMember, userFile};
use crate::core::error::CoreResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preferences {
    pub autoMemory: bool,
    /// Claude firma los commits y las pull requests.
    pub attribution: bool,
    pub language: Option<String>,
    pub outputStyle: Option<String>,
    pub effort: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    AutoMemory(bool),
    Attribution(bool),
    /// `None` vuelve al valor por defecto de Claude Code.
    Language(Option<&'static str>),
    OutputStyle(Option<&'static str>),
    Effort(Option<&'static str>),
}

impl Preferences {
    pub fn load(claudeDir: &Path) -> CoreResult<Self> {
        let value = readSettings(&userFile(claudeDir))?.unwrap_or_default();
        let text = |key: &str| value[key].as_str().map(str::to_owned);
        let attribution = &value["attribution"];
        let hidden = attribution["commit"] == "" && attribution["pr"] == "";
        // `attribution` sustituye al ajuste antiguo.
        let hiddenBefore = attribution.is_null() && value["includeCoAuthoredBy"] == Value::Bool(false);
        Ok(Self {
            autoMemory: value["autoMemoryEnabled"] != Value::Bool(false),
            attribution: !hidden && !hiddenBefore,
            language: text("language"),
            outputStyle: text("outputStyle").filter(|style| !style.eq_ignore_ascii_case("default")),
            effort: text("effortLevel"),
        })
    }
}

pub fn apply(claudeDir: &Path, dataDir: &Path, change: Change) -> CoreResult<()> {
    let path = userFile(claudeDir);
    let setText =
        |key: &str, value: Option<&str>| setField(dataDir, &path, key, value.map(Value::from).as_ref());
    match change {
        // Activada es el valor por defecto.
        Change::AutoMemory(on) => {
            setField(dataDir, &path, "autoMemoryEnabled", (!on).then_some(&Value::Bool(false)))
        }
        Change::Attribution(on) => {
            let empty = Value::from("");
            for key in ["commit", "pr"] {
                setMember(dataDir, &path, "attribution", key, (!on).then_some(&empty))?;
            }
            if on { setField(dataDir, &path, "includeCoAuthoredBy", None) } else { Ok(()) }
        }
        Change::Language(value) => setText("language", value),
        Change::OutputStyle(value) => setText("outputStyle", value),
        Change::Effort(value) => setText("effortLevel", value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changesAndGoesBackWithoutTouchingTheRest() {
        let temporary = tempfile::tempdir().unwrap();
        let (claude, data) = (temporary.path().join("claude"), temporary.path().join("data"));
        let path = userFile(&claude);
        let original = "{\n  \"hooks\": {},\n  \"attribution\": {\"sessionUrl\": false}\n}\n";
        std::fs::create_dir_all(&claude).unwrap();
        std::fs::write(&path, original).unwrap();
        let before = Preferences::load(&claude).unwrap();
        assert!(before.autoMemory && before.attribution && before.language.is_none());
        for change in [
            Change::AutoMemory(false),
            Change::Attribution(false),
            Change::Language(Some("spanish")),
            Change::OutputStyle(Some("Concise")),
            Change::Effort(Some("high")),
        ] {
            apply(&claude, &data, change).unwrap();
        }
        let after = Preferences::load(&claude).unwrap();
        assert!(!after.autoMemory && !after.attribution);
        assert_eq!(after.language.as_deref(), Some("spanish"));
        assert_eq!(after.outputStyle.as_deref(), Some("Concise"));
        assert_eq!(after.effort.as_deref(), Some("high"));
        for change in [
            Change::AutoMemory(true),
            Change::Attribution(true),
            Change::Language(None),
            Change::OutputStyle(None),
            Change::Effort(None),
        ] {
            apply(&claude, &data, change).unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn understandsTheOldAttribution() {
        let temporary = tempfile::tempdir().unwrap();
        std::fs::write(userFile(temporary.path()), "{\"includeCoAuthoredBy\": false}").unwrap();
        assert!(!Preferences::load(temporary.path()).unwrap().attribution);
        apply(temporary.path(), &temporary.path().join("data"), Change::Attribution(true)).unwrap();
        assert!(Preferences::load(temporary.path()).unwrap().attribution);
    }
}
