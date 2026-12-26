//! Textos fijos en español e inglés. Si falta uno, no compila.

macro_rules! texts {
    ($($key:ident: $spanish:literal, $english:literal;)*) => {
        pub struct Texts { $(pub $key: &'static str,)* }
        pub(super) static SPANISH: Texts = Texts { $($key: $spanish,)* };
        pub(super) static ENGLISH: Texts = Texts { $($key: $english,)* };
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
    template: "Plantilla", "Template";
    templateBlank: "En blanco", "Blank";
    templateTask: "Tarea que lanzo yo", "Task I launch myself";
    templateReference: "Normas o consulta", "Rules or reference";
    templateResearch: "Investigación aparte", "Separate research";
    tabText: "Texto", "Text";
    tabFields: "Campos", "Fields";
    tabPreview: "Vista previa", "Preview";
    tabReview: "Revisión", "Review";
    tabHistory: "Historial", "History";
    byDefault: "Por defecto", "Default";
    yes: "Sí", "Yes";
    no: "No", "No";
    formUnavailable:
        "El frontmatter no es válido, así que hay que corregirlo en la pestaña Texto:",
        "The frontmatter is not valid, so it has to be fixed in the Text tab:";
    complexField: "Tiene varios niveles: edítalo en la pestaña Texto.", "It has several levels: edit it in the Text tab.";
    fieldRejected:
        "No se puede cambiar aquí sin tocar otras líneas. Hazlo en la pestaña Texto.",
        "It cannot be changed here without touching other lines. Do it in the Text tab.";
    otherFields: "Otros campos, que se conservan tal cual:", "Other fields, kept as they are:";
    noIssues: "Sin avisos. Todo parece correcto.", "No warnings. Everything looks fine.";
    severityError: "Error", "Error";
    severityWarning: "Aviso", "Warning";
    severityTip: "Consejo", "Tip";
    line: "Línea", "Line";
    noHistory:
        "Aún no hay versiones. Se guarda una antes de cada cambio que hagas aquí.",
        "There are no versions yet. One is saved before every change you make here.";
    historyHelp: "Así estaba la skill justo antes de cada cambio.", "This is how the skill was just before each change.";
    compare: "Comparar", "Compare";
    sameLines: "líneas iguales", "equal lines";
    acceptChange: "Aceptar este cambio", "Accept this change";
    improve: "Mejorar con IA", "Improve with AI";
    assistantCost:
        "Usa tu Claude Code instalado y gasta cuota de tu cuenta.",
        "It uses your installed Claude Code and spends your account quota.";
    assistantPrivacy:
        "Envía a Claude el texto de esta skill, sin sus otros archivos. No cambia nada hasta que lo aceptes.",
        "It sends Claude the text of this skill, without its other files. Nothing changes until you accept it.";
    assistantWishes: "Qué quieres mejorar (opcional)", "What you want to improve (optional)";
    assistantStart: "Pedir mejora", "Ask for changes";
    assistantWorking: "Claude está preparando la propuesta...", "Claude is preparing the proposal...";
    proposalTitle: "Propuesta de Claude", "Claude's proposal";
    proposalHelp:
        "Marca los cambios que quieras. Pasarán al editor sin guardarse.",
        "Tick the changes you want. They will go to the editor without being saved.";
    applySelected: "Aplicar los marcados", "Apply ticked";
    selectAll: "Marcar todos", "Tick all";
    selectNone: "Desmarcar todos", "Untick all";
    proposalApplied: "Cambios aplicados. Falta guardar.", "Changes applied. Not saved yet.";
    noProposal: "Claude no propone ningún cambio.", "Claude does not suggest any changes.";
    versionTitle: "Comparación con una versión anterior", "Comparison with a previous version";
    versionHelp: "Con -, lo que hay ahora. Con +, lo que había en esa versión.", "With -, what is there now. With +, what that version had.";
    sameVersion: "Es igual que la actual.", "It is the same as the current one.";
    otherFilesChange: "También cambiarían:", "These would change too:";
    restore: "Restaurar", "Restore";
    restoreNeedsSave: "Para restaurarla, guarda o descarta antes tus cambios.", "To restore it, save or discard your changes first.";
    restoreQuestion: "¿Restaurar esta versión?", "Restore this version?";
    restoreDetail:
        "Antes se guarda una copia de lo que hay ahora. Los archivos añadidos después se quedan como están.",
        "What is there now is backed up first. Files added later stay as they are.";
    restored: "Versión restaurada", "Version restored";
}
