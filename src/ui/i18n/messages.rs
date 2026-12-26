//! Mensajes con datos: errores y nombres repetidos.

use crate::core::error::CoreError;
use crate::core::skill::precedence::Rule;
use crate::core::storage::config::Language;

/// Explica un conflicto nombrando siempre a la que se usa.
pub fn conflictText(language: Language, rule: Rule, winner: &str) -> String {
    let spanish = language == Language::Spanish;
    match rule {
        Rule::SkillOverCommand if spanish => {
            format!("Claude Code usa la skill ({winner}): tiene preferencia sobre el comando.")
        }
        Rule::SkillOverCommand => format!("Claude Code uses the skill ({winner}): it takes precedence over the command."),
        Rule::PersonalOverProject if spanish => {
            format!("Claude Code usa la de {winner}: lo personal tiene preferencia sobre el proyecto.")
        }
        Rule::PersonalOverProject => {
            format!("Claude Code uses the {winner} one: personal takes precedence over project.")
        }
        Rule::SameLevel if spanish => {
            "Están en el mismo nivel y la documentación no aclara cuál se usa. Cambia el nombre de una.".to_owned()
        }
        Rule::SameLevel => {
            "They are at the same level and the documentation does not say which one is used. Rename one of them."
                .to_owned()
        }
    }
}

pub fn errorText(language: Language, error: &CoreError) -> String {
    let choose = |spanish: String, english: String| match language {
        Language::Spanish => spanish,
        Language::English => english,
    };
    match error {
        CoreError::Io { path, detail } => choose(
            format!("No se pudo acceder a {}: {detail}", path.display()),
            format!("Could not access {}: {detail}", path.display()),
        ),
        CoreError::InvalidName => choose(
            "Usa solo minúsculas sin acentos, números y guiones (máximo 64).".into(),
            "Use only unaccented lowercase letters, numbers and hyphens (64 at most).".into(),
        ),
        CoreError::ReservedName => choose(
            "Windows o Claude Code reservan ese nombre.".into(),
            "Windows or Claude Code reserves that name.".into(),
        ),
        CoreError::AlreadyExists(path) => {
            choose(format!("Ya existe {}", path.display()), format!("{} already exists", path.display()))
        }
        CoreError::ReadOnly => {
            choose("Esta skill es de solo lectura.".into(), "This skill is read-only.".into())
        }
        CoreError::Linked(path) => choose(
            format!("{} es un enlace y no se puede copiar, mover ni borrar desde aquí.", path.display()),
            format!("{} is a link and cannot be copied, moved or deleted here.", path.display()),
        ),
        CoreError::ChangedOnDisk => {
            choose("El archivo ha cambiado en el disco.".into(), "The file has changed on disk.".into())
        }
        CoreError::NotUtf8 => choose(
            "El archivo no es texto UTF-8, así que no se puede editar sin dañarlo.".into(),
            "The file is not UTF-8 text, so it cannot be edited without damaging it.".into(),
        ),
        CoreError::InvalidSettings { path, detail } => choose(
            format!("No se entiende {} y no se ha modificado: {detail}", path.display()),
            format!("Could not understand {}, so it was not changed: {detail}", path.display()),
        ),
        CoreError::OutsideRoot(path) => choose(
            format!("Ruta no permitida: {}", path.display()),
            format!("Path not allowed: {}", path.display()),
        ),
        CoreError::Trash(detail) => choose(
            format!("No se pudo enviar a la papelera: {detail}"),
            format!("Could not send to the Recycle Bin: {detail}"),
        ),
        CoreError::Partial(inner) => choose(
            format!("El cambio se hizo, pero quedó un paso pendiente. {}", errorText(language, inner)),
            format!("The change was made, but one step is pending. {}", errorText(language, inner)),
        ),
    }
}
