//! Mensajes con datos: errores, avisos y usos.

use std::path::PathBuf;
use std::time::SystemTime;

use super::{Texts, countText, formatDate, originLabel};
use crate::core::claude::agents::AgentIssue;
use crate::core::claude::assistant::AssistantError;
use crate::core::claude::permissions::{RuleProblem, RuleRisk};
use crate::core::cleanup::Reason;
use crate::core::error::CoreError;
use crate::core::package::{PackageProblem, RiskKind};
use crate::core::skill::precedence::Rule;
use crate::core::skill::review::{IssueKind, MAX_LINES, MAX_LISTING_CHARS};
use crate::core::storage::config::Language;
use crate::core::storage::files::displayPath;
use crate::core::update::{InstallError, UpdateError, isNewer};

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
        CoreError::HeaderNotEditable => choose(
            "No se puede completar la cabecera sin tocar otras líneas. Corrígela en el texto.".into(),
            "The header cannot be completed without touching other lines. Fix it in the text.".into(),
        ),
        CoreError::Trash(detail) => choose(
            format!("No se pudo enviar a la papelera: {detail}"),
            format!("Could not send to the Recycle Bin: {detail}"),
        ),
        CoreError::Package(problem) => packageText(language, problem),
        CoreError::Partial(inner) => choose(
            format!("El cambio se hizo, pero quedó un paso pendiente. {}", errorText(language, inner)),
            format!("The change was made, but one step is pending. {}", errorText(language, inner)),
        ),
    }
}

fn packageText(language: Language, problem: &PackageProblem) -> String {
    const MEGABYTE: u64 = 1024 * 1024;
    let (spanish, english) = match problem {
        PackageProblem::Unsupported => (
            "Solo se admiten archivos .md, .txt y .zip.".into(),
            "Only .md, .txt and .zip files are supported.".into(),
        ),
        PackageProblem::NotText => (
            "No es un archivo de texto UTF-8. Guárdalo en ese formato y vuelve a intentarlo.".into(),
            "It is not a UTF-8 text file. Save it in that format and try again.".into(),
        ),
        PackageProblem::NotZip => {
            ("El archivo no es un .zip válido.".into(), "The file is not a valid .zip.".into())
        }
        PackageProblem::TooBig(limit) => (
            format!("Ocupa más de {} MB, el máximo que se admite.", limit / MEGABYTE),
            format!("It takes up more than {} MB, the maximum allowed.", limit / MEGABYTE),
        ),
        PackageProblem::TooManyFiles(limit) => (
            format!("Tiene más de {limit} archivos, el máximo que se admite."),
            format!("It has more than {limit} files, the maximum allowed."),
        ),
        PackageProblem::Encrypted => {
            ("El .zip tiene contraseña.".into(), "The .zip is password-protected.".into())
        }
        PackageProblem::UnsafePath(path) => (
            format!("No se importa: contiene una ruta no permitida ({path})."),
            format!("Not imported: it contains a path that is not allowed ({path})."),
        ),
        PackageProblem::Repeated(path) => (
            format!("No se importa: en Windows, {path} chocaría con otro archivo del .zip."),
            format!("Not imported: on Windows, {path} would clash with another file in the .zip."),
        ),
        PackageProblem::LinkInside(path) => (
            format!("No se importa: contiene un enlace a otro sitio ({path})."),
            format!("Not imported: it contains a link to somewhere else ({path})."),
        ),
        PackageProblem::NoSkill => (
            "No contiene ninguna skill: falta un archivo SKILL.md de texto.".into(),
            "It does not contain a skill: a SKILL.md text file is missing.".into(),
        ),
        PackageProblem::SeveralSkills => (
            "Contiene varias skills. Importa un .zip por cada una o, si es una copia de SkillDeck, usa Archivo > Restaurar copia.".into(),
            "It contains several skills. Import one .zip for each or, if it is a SkillDeck backup, use File > Restore a backup.".into(),
        ),
        PackageProblem::NotBackup => (
            "No es una copia de SkillDeck. Para añadir una sola skill, usa Importar.".into(),
            "It is not a SkillDeck backup. To add a single skill, use Import.".into(),
        ),
    };
    if language == Language::Spanish { spanish } else { english }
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

pub fn agentIssueText(language: Language, issue: &AgentIssue, home: Option<&PathBuf>) -> String {
    let (spanish, english) = match issue {
        AgentIssue::NoName => (
            "Falta el campo name: Claude Code lo trata como documentación y no lo carga.".into(),
            "The name field is missing: Claude Code treats it as documentation and does not load it.".into(),
        ),
        AgentIssue::InvalidHeader(detail) => (
            format!("La cabecera no es YAML válido y Claude Code no lo carga. {detail}"),
            format!("The header is not valid YAML and Claude Code does not load it. {detail}"),
        ),
        AgentIssue::InvalidName => (
            "El nombre no puede llevar dos puntos ni empezar por un guion: Claude Code no lo carga.".into(),
            "The name cannot contain a colon or start with a hyphen: Claude Code does not load it.".into(),
        ),
        AgentIssue::NoDescription => (
            "Falta la descripción y Claude Code no lo carga. Di cuándo hay que usarlo.".into(),
            "The description is missing and Claude Code does not load it. Say when to use it.".into(),
        ),
        AgentIssue::Repeated(other) => (
            format!("Tiene el mismo nombre que {}: Claude Code solo carga uno.", displayPath(other, home)),
            format!("It has the same name as {}: Claude Code only loads one.", displayPath(other, home)),
        ),
        AgentIssue::NoInstructions => (
            "No tiene instrucciones. Escribe debajo de la cabecera qué debe hacer.".into(),
            "It has no instructions. Write what it should do below the header.".into(),
        ),
        AgentIssue::SkipsPermissions => (
            "Con bypassPermissions trabaja sin pedir permiso para nada.".into(),
            "With bypassPermissions it works without asking for any permission.".into(),
        ),
        AgentIssue::UnknownField(field) => {
            return issueText(language, &IssueKind::UnknownField(field.clone()));
        }
        AgentIssue::InvalidValue { field, value } => {
            let kind = IssueKind::InvalidValue { field: field.clone(), value: value.clone() };
            return issueText(language, &kind);
        }
    };
    if language == Language::Spanish { spanish } else { english }
}

pub fn ruleProblemText(language: Language, problem: RuleProblem) -> String {
    let (spanish, english) = match problem {
        RuleProblem::Malformed => (
            "No vale: escribe Herramienta o Herramienta(detalle), como Bash(npm test *).".into(),
            "Not valid: write Tool or Tool(detail), such as Bash(npm test *).".into(),
        ),
        RuleProblem::UseInstead(tool) => (
            format!("No hace nada: para archivos, usa {tool}(ruta)."),
            format!("It does nothing: for files, use {tool}(path)."),
        ),
        RuleProblem::OpenTool => (
            "No permite nada: aquí el * solo vale detrás de mcp__servidor__.".into(),
            "It allows nothing: here * only works after mcp__server__.".into(),
        ),
    };
    if language == Language::Spanish { spanish } else { english }
}

pub fn ruleRiskText(language: Language, risk: &RuleRisk) -> String {
    let (spanish, english) = match risk {
        RuleRisk::AnyCommand => (
            "Peligrosa: permite cualquier orden sin preguntar.".into(),
            "Dangerous: it allows any command without asking.".into(),
        ),
        RuleRisk::Runner(program) => (
            format!("Peligrosa: con {program} se puede ejecutar cualquier cosa sin preguntar."),
            format!("Dangerous: {program} can run anything without asking."),
        ),
        RuleRisk::Destructive(command) => (
            format!("Cuidado: permite sin preguntar órdenes que publican o borran, como {command}."),
            format!("Careful: it allows commands that publish or delete without asking, such as {command}."),
        ),
        RuleRisk::AnyFile => (
            "Cuidado: vale para archivos de fuera del proyecto.".into(),
            "Careful: it covers files outside the project.".into(),
        ),
    };
    if language == Language::Spanish { spanish } else { english }
}

/// Lo que ocupa una sesión recién abierta.
pub fn sessionText(language: Language, tokens: usize) -> String {
    let tokens = tokensText(language, tokens as u64);
    match language {
        Language::Spanish => format!("Unos {tokens} tokens en cada sesión"),
        Language::English => format!("About {tokens} tokens in every session"),
    }
}

/// Resultado de buscar una versión nueva y si la hay.
pub fn updateText(language: Language, result: &Result<String, UpdateError>) -> (String, bool) {
    const CURRENT: &str = env!("CARGO_PKG_VERSION");
    let (spanish, english) = match result {
        Ok(version) if isNewer(version, CURRENT) => {
            let spanish = format!("Hay una versión nueva: {version}. Tienes la {CURRENT}.");
            let english = format!("There is a new version: {version}. You have {CURRENT}.");
            return (if language == Language::Spanish { spanish } else { english }, true);
        }
        Ok(_) => (
            format!("Tienes la última versión: {CURRENT}."),
            format!("You have the latest version: {CURRENT}."),
        ),
        Err(UpdateError::NoRelease) => {
            ("Todavía no hay ninguna versión publicada.".into(), "No version has been published yet.".into())
        }
        Err(UpdateError::Unreadable) => (
            "No se entiende la respuesta de GitHub.".into(),
            "GitHub's answer could not be understood.".into(),
        ),
        Err(UpdateError::Failed(detail)) => (
            format!("No se ha podido consultar GitHub. Comprueba la conexión. {detail}"),
            format!("GitHub could not be reached. Check your connection. {detail}"),
        ),
    };
    (if language == Language::Spanish { spanish } else { english }, false)
}

/// Por qué no se ha podido actualizar.
pub fn installErrorText(language: Language, error: &InstallError) -> String {
    let (spanish, english) = match error {
        InstallError::Download(detail) => (
            format!("No se ha podido descargar. Comprueba la conexión. {detail}"),
            format!("It could not be downloaded. Check your connection. {detail}"),
        ),
        InstallError::Corrupted => (
            "La descarga no coincide con la publicada y no se ha instalado. Vuelve a intentarlo.".into(),
            "The download does not match the published one and was not installed. Try again.".into(),
        ),
        InstallError::Install(detail) => {
            (format!("No se ha podido instalar. {detail}"), format!("It could not be installed. {detail}"))
        }
    };
    if language == Language::Spanish { spanish } else { english }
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

/// Sin skills, la copia puede llevar solo los bloques propios.
pub fn backupText(language: Language, count: usize) -> String {
    let text = if language == Language::Spanish { "Copia de seguridad guardada" } else { "Backup saved" };
    if count == 0 { text.to_owned() } else { format!("{text}: {}", countText(language, count)) }
}

/// Sin skills nuevas, la copia aún puede haber recuperado etiquetas y ajustes.
pub fn restoredText(language: Language, count: usize) -> String {
    let text = if language == Language::Spanish { "Copia restaurada" } else { "Backup restored" };
    if count == 0 { text.to_owned() } else { format!("{text}: {}", countText(language, count)) }
}

/// Por qué aparece una skill en la limpieza.
pub fn cleanupText(language: Language, texts: &Texts, reason: &Reason) -> String {
    let spanish = language == Language::Spanish;
    match reason {
        Reason::Unused(since) if spanish => format!("Ningún uso desde el {}.", formatDate(language, *since)),
        Reason::Unused(since) => format!("No uses since {}.", formatDate(language, *since)),
        Reason::Problems(problems) => {
            let first = issueText(language, &problems[0]);
            match problems.len() - 1 {
                0 => first,
                more if spanish => format!("{first} (y {more} más en Revisión)"),
                more => format!("{first} (and {more} more in Review)"),
            }
        }
        Reason::Repeated { rule, winner } => conflictText(language, *rule, &originLabel(texts, winner)),
        Reason::Costly(average) => {
            let average = tokensText(language, *average);
            if spanish {
                format!("Gasta mucho: {average} de tokens de media por uso.")
            } else {
                format!("Expensive: {average} tokens per use on average.")
            }
        }
    }
}

pub fn disabledText(language: Language, count: usize) -> String {
    match (language, count) {
        (Language::Spanish, 1) => "1 skill desactivada".to_owned(),
        (Language::Spanish, _) => format!("{count} skills desactivadas"),
        (Language::English, _) => format!("Disabled: {}", countText(language, count)),
    }
}

/// Motivo por el que se guardó una versión.
pub fn reasonText(language: Language, reason: &str) -> &'static str {
    let (spanish, english) = match reason {
        "edit" => ("Antes de editar", "Before an edit"),
        "rename" => ("Antes de cambiar el nombre", "Before a rename"),
        "move" => ("Antes de mover", "Before a move"),
        "delete" => ("Antes de borrar", "Before a deletion"),
        "replace" => ("Antes de reemplazarla por otra", "Before replacing it with another one"),
        "restore" => ("Antes de restaurar otra versión", "Before restoring another version"),
        _ => ("Copia de seguridad", "Backup"),
    };
    if language == Language::Spanish { spanish } else { english }
}

/// Líneas de un archivo y, si lo tiene, el máximo recomendado.
pub fn linesText(language: Language, lines: usize, limit: Option<usize>) -> String {
    let word = match (language, lines) {
        (Language::Spanish, 1) => "línea",
        (Language::Spanish, _) => "líneas",
        (Language::English, 1) => "line",
        (Language::English, _) => "lines",
    };
    match (language, limit) {
        (_, None) => format!("{lines} {word}"),
        (Language::Spanish, Some(limit)) => format!("{lines} de {limit} líneas"),
        (Language::English, Some(limit)) => format!("{lines} of {limit} lines"),
    }
}

/// Resultados que no se enseñan.
pub fn moreText(language: Language, count: usize) -> String {
    match language {
        Language::Spanish => format!("Hay {count} más. Escribe algo arriba para encontrarlos."),
        Language::English => format!("There are {count} more. Type above to find them."),
    }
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

/// Aviso de la importación.
pub fn riskText(language: Language, risk: &RiskKind) -> String {
    let short = |command: &str| {
        let cut: String = command.chars().take(300).collect();
        if cut.len() < command.len() { format!("{cut}...") } else { cut }
    };
    let (spanish, english) = match risk {
        RiskKind::AutoCommand(command) => (
            format!("Ejecuta una orden sola al usar la skill: {}", short(command)),
            format!("Runs a command on its own when the skill is used: {}", short(command)),
        ),
        RiskKind::Hooks => (
            "Define hooks: órdenes que Claude Code lanza solas.".into(),
            "Defines hooks: commands that Claude Code launches on its own.".into(),
        ),
        RiskKind::PluginFile => (
            "Configura un plugin: puede lanzar órdenes o servidores al abrir Claude Code.".into(),
            "Configures a plugin: it can launch commands or servers when Claude Code opens.".into(),
        ),
        RiskKind::BroadPermission(tool) => (
            format!("Permite cualquier orden sin preguntar: {tool}"),
            format!("Allows any command without asking: {tool}"),
        ),
        RiskKind::Permission(tool) => {
            (format!("Usa sin preguntar: {tool}"), format!("Uses without asking: {tool}"))
        }
        RiskKind::UnreadableHeader => (
            "No se entiende su frontmatter, así que puede pedir permisos que aquí no aparecen.".into(),
            "Its frontmatter cannot be understood, so it may ask for permissions not listed here.".into(),
        ),
        RiskKind::Script => ("Es un script.".into(), "It is a script.".into()),
        RiskKind::Program => {
            ("Es un programa o un acceso directo.".into(), "It is a program or a shortcut.".into())
        }
    };
    if language == Language::Spanish { spanish } else { english }
}

pub fn sizeText(language: Language, bytes: u64) -> String {
    let text = match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => format!("{:.1} KB", bytes as f64 / 1024.0),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    };
    if language == Language::Spanish { text.replace('.', ",") } else { text }
}

/// Cifra corta: `950`, `12,3 k` o `4,5 M`.
pub fn tokensText(language: Language, count: u64) -> String {
    let text = match count {
        0..1000 => return count.to_string(),
        // A partir de aquí, el redondeo daría `1000,0 k`.
        1000..999_950 => format!("{:.1} k", count as f64 / 1000.0),
        _ => format!("{:.1} M", count as f64 / 1_000_000.0),
    };
    if language == Language::Spanish { text.replace('.', ",") } else { text }
}

/// Cifra completa, con los millares separados.
pub fn wholeNumber(language: Language, count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            text.push(if language == Language::Spanish { '.' } else { ',' });
        }
        text.push(digit);
    }
    text
}

/// Aviso cuando la media no cubre todos los usos.
pub fn measuredText(language: Language, measured: usize, uses: usize) -> String {
    match language {
        Language::Spanish => {
            format!("Medido en {measured} de {uses} usos. Los registros de los demás no dicen los tokens.")
        }
        Language::English => {
            format!("Measured in {measured} of {uses} uses. The logs of the others do not say the tokens.")
        }
    }
}

fn usesCount(language: Language, count: usize) -> String {
    match (language, count) {
        (Language::Spanish, 0) => "Sin usos".to_owned(),
        (Language::Spanish, 1) => "1 uso".to_owned(),
        (Language::Spanish, _) => format!("{count} usos"),
        (Language::English, 0) => "No uses".to_owned(),
        (Language::English, 1) => "1 use".to_owned(),
        (Language::English, _) => format!("{count} uses"),
    }
}

/// Resumen para las propiedades, con la fecha del último uso.
pub fn usageLabel(language: Language, count: usize, last: Option<SystemTime>) -> String {
    let count = usesCount(language, count);
    last.map_or(count.clone(), |last| format!("{count} · {}", formatDate(language, last)))
}

/// Total con el periodo que cubren los registros.
pub fn usageText(language: Language, count: usize, since: Option<SystemTime>) -> String {
    let count = usesCount(language, count);
    let Some(since) = since else { return count };
    let date = formatDate(language, since);
    match language {
        Language::Spanish => format!("{count} desde el {date}, cuando empiezan los registros."),
        Language::English => format!("{count} since {date}, when the logs begin."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writesTokens() {
        let short = |count| tokensText(Language::Spanish, count);
        assert_eq!([short(0), short(999), short(1000)], ["0", "999", "1,0 k"]);
        assert_eq!([short(12_345), short(999_949), short(999_950)], ["12,3 k", "999,9 k", "1,0 M"]);
        assert_eq!(tokensText(Language::English, 11_333_007), "11.3 M");
        let whole = |count| wholeNumber(Language::Spanish, count);
        assert_eq!(
            [whole(7), whole(123), whole(1234), whole(11_333_007)],
            ["7", "123", "1.234", "11.333.007"]
        );
    }
}
