//! Lo que Claude ve de cada skill antes de usarla: su nombre y su descripción.

use std::path::Path;

use super::settings::OverrideSet;
use crate::core::skill::frontmatter::{self, FieldValue};
use crate::core::skill::review::{MAX_LISTING_CHARS, isTrue};
use crate::core::skill::{Origin, Skill};

pub struct Listed<'a> {
    pub skill: &'a Skill,
    /// Como la llama Claude, sin la barra.
    pub name: &'a str,
    /// Vacía si los ajustes solo dejan ver el nombre.
    pub description: String,
}

/// Skills que Claude puede elegir en `project` o, sin él, fuera de los proyectos
/// añadidos. Las integradas no constan en el disco y no salen.
pub fn listed<'a>(skills: &'a [Skill], claudeDir: &Path, project: Option<&Path>) -> Vec<Listed<'a>> {
    let overrides = OverrideSet::load(claudeDir, project, &mut Vec::new());
    let mut found: Vec<Listed<'a>> = Vec::new();
    for skill in skills {
        let state = match &skill.origin {
            Origin::Builtin => continue,
            Origin::Project(root) if Some(root.as_path()) != project => continue,
            Origin::Personal | Origin::Project(_) => overrides.valueOf(&skill.key),
            Origin::Synced | Origin::Plugin(_) if !skill.enabled => continue,
            Origin::Synced | Origin::Plugin(_) => None,
        };
        if state.is_some_and(|state| ["off", "user-invocable-only"].contains(&state)) {
            continue;
        }
        let fields = frontmatter::readFields(&skill.lines.join("\n")).unwrap_or_default();
        let text = |key: &str| {
            fields.iter().find(|(name, _)| name == key).and_then(|(_, value)| match value {
                FieldValue::Text(text) => Some(text.as_str()),
                _ => None,
            })
        };
        if text("disable-model-invocation").is_some_and(isTrue) {
            continue;
        }
        let name = skill.command.trim_start_matches('/');
        // Van por preferencia: de dos con el mismo nombre, Claude usa la primera.
        if found.iter().any(|other| other.name == name) {
            continue;
        }
        let description = if state == Some("name-only") {
            String::new()
        } else {
            let whole = format!("{} {}", skill.description, text("when_to_use").unwrap_or_default());
            whole.trim().chars().take(MAX_LISTING_CHARS).collect()
        };
        found.push(Listed { skill, name, description });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::claude::discovery::{Locations, scan};

    #[test]
    fn listsOnlyWhatClaudeCanChoose() {
        let temporary = tempfile::tempdir().unwrap();
        let (claude, web) = (temporary.path().join("claude"), temporary.path().join("web"));
        let write = |base: &Path, name: &str, text: &str| {
            let folder = base.join("skills").join(name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("SKILL.md"), text).unwrap();
        };
        write(&claude, "a", "---\ndescription: uno\nwhen_to_use: dos\n---\nx");
        write(&claude, "manual", "---\ndescription: x\ndisable-model-invocation: yes\n---\nx");
        write(&claude, "oculta", "---\ndescription: x\n---\nx");
        write(&web.join(".claude"), "a", "---\ndescription: del proyecto\n---\nx");
        write(&web.join(".claude"), "b", "---\ndescription: x\n---\nx");
        let settings = r#"{"skillOverrides": {"oculta": "off", "b": "name-only"}}"#;
        std::fs::write(claude.join("settings.json"), settings).unwrap();
        let skills = scan(&Locations { claudeDir: claude.clone(), projects: vec![web.clone()] }).skills;
        let names = |project: Option<&Path>| -> Vec<(String, String)> {
            let found = listed(&skills, &claude, project);
            found.into_iter().map(|found| (found.name.to_owned(), found.description)).collect()
        };
        let a = ("a".to_owned(), "uno dos".to_owned());
        assert_eq!(names(None), std::slice::from_ref(&a));
        assert_eq!(names(Some(&web)), [a, ("b".to_owned(), String::new())]);
    }
}
