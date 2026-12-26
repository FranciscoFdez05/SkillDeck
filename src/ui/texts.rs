//! Textos en español e inglés. Si falta uno, no compila.

use std::time::SystemTime;

use chrono::{DateTime, Datelike, Local};

use crate::core::config::Language;
use crate::core::error::CoreError;
use crate::core::precedence::Rule;

macro_rules! texts {
    ($($key:ident: $spanish:literal, $english:literal;)*) => {
        pub struct Texts { $(pub $key: &'static str,)* }
        static SPANISH: Texts = Texts { $($key: $spanish,)* };
        static ENGLISH: Texts = Texts { $($key: $english,)* };
    };
}

texts! {
    search: "Buscar por nombre o descripción", "Search by name or description";
    newSkill: "Nueva skill", "New skill";
    settings: "Ajustes", "Settings";
    all: "Todas", "All";
    personal: "Personal", "Personal";
    personalPlural: "Personales", "Personal";
    projects: "Proyectos", "Projects";
    commands: "Comandos", "Commands";
    plugins: "Plugins", "Plugins";
    synced: "claude.ai", "claude.ai";
    anyState: "Cualquier estado", "Any state";
    enabledPlural: "Activadas", "Enabled";
    disabledPlural: "Desactivadas", "Disabled";
    repeatedPlural: "Con nombre repetido", "With repeated name";
    state: "Estado", "State";
    sort: "Orden", "Sort";
    sortName: "Por nombre", "By name";
    sortNewest: "Más recientes", "Most recent";
    edit: "Editar", "Edit";
    view: "Ver", "View";
    openFolder: "Abrir carpeta", "Open folder";
    moreActions: "Más acciones", "More actions";
    duplicate: "Duplicar", "Duplicate";
    rename: "Cambiar nombre", "Rename";
    copyTo: "Copiar a...", "Copy to...";
    moveTo: "Mover a...", "Move to...";
    copyCommand: "Copiar comando", "Copy command";
    enable: "Activar", "Enable";
    disable: "Desactivar", "Disable";
    delete: "Borrar", "Delete";
    disabled: "Desactivada", "Disabled";
    repeatedName: "Nombre repetido", "Repeated name";
    invalidFrontmatter: "Frontmatter no válido", "Invalid frontmatter";
    invalidFrontmatterHelp:
        "Claude Code carga esta skill sin sus metadatos porque el YAML inicial no es válido.",
        "Claude Code loads this skill without its metadata because the YAML header is not valid.";
    linked: "Enlace", "Link";
    linkedHelp:
        "Es un enlace a otra carpeta. Se puede editar, pero no mover, renombrar ni borrar desde aquí.",
        "This is a link to another folder. You can edit it, but not move, rename or delete it here.";
    noDescription: "Sin descripción", "No description";
    noResults: "Ninguna skill coincide con la búsqueda.", "No skills match your search.";
    noSkills: "Todavía no hay skills. Crea la primera.", "There are no skills yet. Create the first one.";
    clearFilters: "Quitar filtros", "Clear filters";
    name: "Nombre", "Name";
    nameHelp: "Minúsculas, números y guiones.", "Lowercase letters, numbers and hyphens.";
    description: "Descripción", "Description";
    descriptionHelp:
        "Qué hace y cuándo usarla. Claude la lee para decidir.",
        "What it does and when to use it. Claude reads this to decide.";
    location: "Ubicación", "Location";
    create: "Crear", "Create";
    cancel: "Cancelar", "Cancel";
    close: "Cerrar", "Close";
    copy: "Copiar", "Copy";
    move_: "Mover", "Move";
    deleteQuestion: "¿Borrar esta skill?", "Delete this skill?";
    deleteDetail:
        "Irá a la papelera de Windows y SkillDeck guardará además una copia.",
        "It will go to the Windows Recycle Bin and SkillDeck will also keep a backup.";
    noDestinations:
        "No hay otra ubicación. Añade un proyecto en Ajustes.",
        "There is no other location. Add a project in Settings.";
    repeatedDetail: "Responden al mismo nombre:", "They answer to the same name:";
    language: "Idioma", "Language";
    theme: "Tema", "Theme";
    dark: "Oscuro", "Dark";
    light: "Claro", "Light";
    addProject: "Añadir proyecto", "Add project";
    remove: "Quitar", "Remove";
    noProjects: "No has añadido ningún proyecto.", "You have not added any projects.";
    projectNote:
        "Quitar un proyecto de la lista no borra nada.",
        "Removing a project from the list does not delete anything.";
    backups: "Copias de seguridad", "Backups";
    notOfficial:
        "SkillDeck no es un producto oficial de Anthropic.",
        "SkillDeck is not an official Anthropic product.";
    back: "Volver", "Back";
    save: "Guardar", "Save";
    readOnly: "Solo lectura", "Read-only";
    unsaved: "Sin guardar", "Unsaved";
    unsavedQuestion: "¿Salir sin guardar?", "Leave without saving?";
    unsavedDetail: "Perderás los cambios de esta skill.", "You will lose the changes to this skill.";
    discard: "Descartar cambios", "Discard changes";
    changedQuestion: "El archivo ha cambiado en el disco", "The file has changed on disk";
    changedDetail:
        "Otro programa lo ha modificado desde que lo abriste. Si lo reemplazas, SkillDeck guardará antes una copia de esa versión.",
        "Another program has changed it since you opened it. If you replace it, SkillDeck will back up that version first.";
    replace: "Reemplazar", "Replace";
    reload: "Cargar la del disco", "Load the one on disk";
    saved: "Guardado", "Saved";
    created: "Skill creada", "Skill created";
    duplicated: "Skill duplicada", "Skill duplicated";
    renamed: "Nombre cambiado", "Renamed";
    copied: "Skill copiada", "Skill copied";
    moved: "Skill movida", "Skill moved";
    deleted: "Enviada a la papelera", "Sent to the Recycle Bin";
    nowEnabled: "Skill activada", "Skill enabled";
    nowDisabled: "Skill desactivada", "Skill disabled";
    commandCopied: "Comando copiado", "Command copied";
    projectRepeated: "Ese proyecto ya está en la lista.", "That project is already on the list.";
    projectIsHome:
        "Esa es tu carpeta personal, que ya se muestra.",
        "That is your personal folder, which is already shown.";
    sharedKey:
        "También afecta a las skills de proyecto con el mismo nombre de carpeta.",
        "It also affects project skills with the same folder name.";
}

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

pub fn countText(language: Language, count: usize) -> String {
    match (language, count) {
        (_, 1) => "1 skill".to_owned(),
        _ => format!("{count} skills"),
    }
}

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
        CoreError::AlreadyExists(path) => choose(
            format!("Ya existe {}", path.display()),
            format!("{} already exists", path.display()),
        ),
        CoreError::ReadOnly => choose("Esta skill es de solo lectura.".into(), "This skill is read-only.".into()),
        CoreError::Linked(path) => choose(
            format!("{} es un enlace y no se puede copiar, mover ni borrar desde aquí.", path.display()),
            format!("{} is a link and cannot be copied, moved or deleted here.", path.display()),
        ),
        CoreError::ChangedOnDisk => choose(
            "El archivo ha cambiado en el disco.".into(),
            "The file has changed on disk.".into(),
        ),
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
