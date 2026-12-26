//! Mensajes con datos: errores y nombres repetidos.

use crate::core::claude::assistant::AssistantError;
use crate::core::error::CoreError;
use crate::core::skill::precedence::Rule;
use crate::core::skill::review::{IssueKind, MAX_LINES, MAX_LISTING_CHARS};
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

pub fn issueText(language: Language, issue: &IssueKind) -> String {
    let choose = |spanish: String, english: String| match language {
        Language::Spanish => spanish,
        Language::English => english,
    };
    match issue {
        IssueKind::InvalidFrontmatter(detail) => choose(
            format!("El frontmatter no es YAML válido y Claude Code ignora todos sus campos. {detail}"),
            format!("The frontmatter is not valid YAML and Claude Code ignores all its fields. {detail}"),
        ),
        IssueKind::MissingDescription => choose(
            "Falta la descripción. Claude usará la primera línea del texto para decidir cuándo usar la skill.".into(),
            "The description is missing. Claude will use the first line of the text to decide when to use the skill.".into(),
        ),
        IssueKind::VagueDescription => choose(
            "La descripción es muy corta. Di qué hace y cuándo usarla.".into(),
            "The description is very short. Say what it does and when to use it.".into(),
        ),
        IssueKind::NoTiming => choose(
            "La descripción no dice cuándo usar la skill.".into(),
            "The description does not say when to use the skill.".into(),
        ),
        IssueKind::LongDescription(count) => choose(
            format!("La descripción tiene {count} caracteres y Claude Code la corta en {MAX_LISTING_CHARS}. Pon lo importante al principio."),
            format!("The description has {count} characters and Claude Code cuts it at {MAX_LISTING_CHARS}. Put the key points first."),
        ),
        IssueKind::LongFile(count) => choose(
            format!("El archivo tiene {count} líneas y se recomiendan menos de {MAX_LINES}. Lleva los detalles a otros archivos."),
            format!("The file has {count} lines and fewer than {MAX_LINES} are recommended. Move the details to other files."),
        ),
        IssueKind::MissingFile(path) => choose(
            format!("Menciona un archivo que no existe: {path}"),
            format!("It mentions a file that does not exist: {path}"),
        ),
        IssueKind::UnknownField(field) => choose(
            format!("Claude Code no usa aquí el campo {field}. Comprueba si está bien escrito."),
            format!("Claude Code does not use the {field} field here. Check the spelling."),
        ),
        IssueKind::InvalidValue { field, value } => choose(
            format!("El campo {field} no admite el valor {value}."),
            format!("The {field} field does not accept the value {value}."),
        ),
        IssueKind::RiskyAutomatic(found) => choose(
            format!("Claude puede lanzar esta skill por su cuenta y parece publicar o borrar algo ({found}). Si solo quieres lanzarla tú, activa disable-model-invocation."),
            format!("Claude can launch this skill on its own and it seems to publish or delete something ({found}). If only you should launch it, turn on disable-model-invocation."),
        ),
        IssueKind::BroadTools(tool) => choose(
            format!("allowed-tools permite {tool} sin preguntar, es decir, cualquier orden. Limítalo a las que necesita."),
            format!("allowed-tools allows {tool} without asking, which means any command. Limit it to the ones it needs."),
        ),
    }
}

pub fn assistantErrorText(language: Language, error: &AssistantError) -> String {
    let (spanish, english) = match error {
        AssistantError::NotInstalled => (
            "No se encuentra Claude Code. Instálalo y vuelve a intentarlo.",
            "Claude Code was not found. Install it and try again.",
        ),
        AssistantError::NotLoggedIn => (
            "Claude Code no tiene la sesión iniciada. Ábrelo y usa /login.",
            "Claude Code is not logged in. Open it and use /login.",
        ),
        AssistantError::Cancelled => ("Petición cancelada.", "Request cancelled."),
        AssistantError::TimedOut => ("Claude ha tardado demasiado.", "Claude took too long."),
        AssistantError::Unreadable => (
            "Claude no ha devuelto la skill en el formato esperado. No se ha cambiado nada.",
            "Claude did not return the skill in the expected format. Nothing was changed.",
        ),
        AssistantError::Failed(detail) => {
            return match language {
                Language::Spanish => format!("Claude Code ha fallado: {detail}"),
                Language::English => format!("Claude Code failed: {detail}"),
            };
        }
    };
    if language == Language::Spanish { spanish.to_owned() } else { english.to_owned() }
}

/// Motivo por el que se guardó una versión.
pub fn reasonText(language: Language, reason: &str) -> &'static str {
    let (spanish, english) = match reason {
        "edit" => ("Antes de editar", "Before an edit"),
        "rename" => ("Antes de cambiar el nombre", "Before a rename"),
        "move" => ("Antes de mover", "Before a move"),
        "delete" => ("Antes de borrar", "Before a deletion"),
        "restore" => ("Antes de restaurar otra versión", "Before restoring another version"),
        _ => ("Copia de seguridad", "Backup"),
    };
    if language == Language::Spanish { spanish } else { english }
}

/// Explicación de cada campo del formulario.
pub fn fieldHelp(language: Language, key: &str) -> &'static str {
    let (spanish, english) = match key {
        "name" => (
            "Nombre del comando. Si falta, se usa el de la carpeta.",
            "Command name. If missing, the folder name is used.",
        ),
        "description" => ("Qué hace y cuándo usarla.", "What it does and when to use it."),
        "when_to_use" => {
            ("Más pistas o frases que deben activarla.", "More hints or phrases that should trigger it.")
        }
        "argument-hint" => {
            ("Pista que aparece al escribir el comando.", "Hint shown while typing the command.")
        }
        "arguments" => {
            ("Nombres de los argumentos, separados por espacios.", "Argument names, separated by spaces.")
        }
        "disable-model-invocation" => (
            "Sí: solo la lanzas tú, nunca Claude por su cuenta.",
            "Yes: only you launch it, never Claude on its own.",
        ),
        "user-invocable" => (
            "No: se oculta del menú / y solo la usa Claude.",
            "No: hidden from the / menu and only Claude uses it.",
        ),
        "allowed-tools" => {
            ("Herramientas que usa sin pedir permiso.", "Tools it uses without asking for permission.")
        }
        "disallowed-tools" => ("Herramientas que no puede usar.", "Tools it cannot use."),
        "model" => ("Modelo para esta skill, o inherit.", "Model for this skill, or inherit."),
        "effort" => ("Nivel de esfuerzo.", "Effort level."),
        "context" => (
            "fork: se ejecuta en un subagente, sin ver la conversación.",
            "fork: runs in a subagent, without seeing the conversation.",
        ),
        "agent" => ("Tipo de subagente cuando context es fork.", "Subagent type when context is fork."),
        "background" => ("No: con fork, espera al resultado.", "No: with fork, waits for the result."),
        "paths" => {
            ("Archivos que la activan, como src/**/*.ts.", "Files that activate it, such as src/**/*.ts.")
        }
        "shell" => (
            "Consola para las órdenes incluidas en el texto.",
            "Shell for the commands embedded in the text.",
        ),
        _ => ("", ""),
    };
    if language == Language::Spanish { spanish } else { english }
}
