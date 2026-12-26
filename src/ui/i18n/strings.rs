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
    addSkill: "Añadir skill", "Add skill";
    settings: "Ajustes", "Settings";
    searchHint: "Nombre o descripción", "Name or description";
    menuFile: "Archivo", "File";
    menuSkill: "Skill", "Skill";
    menuTools: "Herramientas", "Tools";
    menuHelp: "Ayuda", "Help";
    menuAdd: "Añadir skill...", "Add skill...";
    menuImport: "Importar...", "Import...";
    menuBackup: "Guardar copia de mis skills...", "Back up my skills...";
    menuRestore: "Restaurar copia...", "Restore a backup...";
    menuCleanup: "Limpieza...", "Cleanup...";
    menuEdit: "Editar...", "Edit...";
    menuVersions: "Versiones...", "Versions...";
    menuView: "Ver...", "View...";
    menuSettings: "Ajustes...", "Settings...";
    quit: "Salir", "Exit";
    refresh: "Volver a leer las skills", "Read the skills again";
    openBackups: "Abrir copias de seguridad", "Open backups";
    menuLicenses: "Licencias...", "Licenses...";
    licenses: "Licencias", "Licenses";
    about: "Acerca de SkillDeck", "About SkillDeck";
    origin: "Origen", "Origin";
    modified: "Modificada", "Modified";
    command: "Comando", "Command";
    kind: "Tipo", "Type";
    path: "Ruta", "Path";
    enabled: "Activada", "Enabled";
    general: "General", "General";
    all: "Todas", "All";
    group: "Grupo", "Group";
    ownSkills: "Mis skills", "My skills";
    claudeSkills: "Base de Claude", "Built into Claude";
    favorites: "Favoritas", "Favorites";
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
    edit: "Editar", "Edit";
    view: "Ver", "View";
    openFolder: "Abrir carpeta", "Open folder";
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
        "Aún no hay copias automáticas. Se guarda una antes de cada cambio que hagas aquí.",
        "There are no automatic backups yet. One is saved before every change you make here.";
    historyHelp: "Así estaba la skill justo antes de cada cambio.", "This is how the skill was just before each change.";
    versions: "Versiones", "Versions";
    versionsHelp:
        "Guarda la skill completa cuando te guste cómo está, para poder volver a ella.",
        "Save the whole skill when you like how it is, so you can come back to it.";
    versionNote: "Qué cambia (opcional)", "What changes (optional)";
    saveVersion: "Guardar versión", "Save version";
    saveFirstVersion: "Guardar la primera", "Save the first one";
    versionNeedsSave: "Guarda antes tus cambios.", "Save your changes first.";
    noVersions: "Aún no has guardado ninguna versión.", "You have not saved any versions yet.";
    versionSaved: "Versión guardada", "Version saved";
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
    usage: "Usos", "Usage";
    noUsageData: "Sin datos de uso", "No usage data";
    usageLoading: "Leyendo los registros de Claude Code...", "Reading the Claude Code logs...";
    usageUnknown:
        "Sin datos: no hay registros de Claude Code o tienen un formato que SkillDeck no entiende.",
        "No data: there are no Claude Code logs or their format is one SkillDeck does not understand.";
    usageHelp:
        "Sale de los registros de Claude Code en este equipo y cuenta los usos de este nombre.",
        "Taken from the Claude Code logs on this computer. It counts the uses of this name.";
    tokens: "Tokens", "Tokens";
    average: "Media", "Avg";
    totalTokens: "Tokens en total", "Total tokens";
    averageTokens: "Media por uso", "Average per use";
    noTokenData: "Sin datos de tokens", "No token data";
    newInput: "Texto nuevo leído", "New text read";
    cachedInput: "Releído de la caché", "Read again from cache";
    writtenOutput: "Escrito por Claude", "Written by Claude";
    tokensHelp:
        "Todo lo que Claude leyó y escribió con la skill activa, hasta tu siguiente mensaje. En cada paso relee la conversación desde la caché, que gasta mucho menos que el texto nuevo. No incluye los subagentes.",
        "Everything Claude read and wrote while the skill was active, until your next message. At each step it reads the conversation again from the cache, which costs much less than new text. Subagents are not included.";
    usedByClaude: "La usó Claude", "Used by Claude";
    usedByCommand: "Con el comando", "With the command";
    import: "Importar", "Import";
    importTitle: "Importar skill", "Import skill";
    importSafe:
        "Al importar solo se copian los archivos: no se ejecuta nada. Después, Claude Code podrá usar la skill, así que revísala antes.",
        "Importing only copies the files: nothing is run. Afterwards Claude Code will be able to use the skill, so review it first.";
    importWarnings: "Qué revisar", "What to review";
    importNoWarnings:
        "No se han encontrado scripts, órdenes automáticas ni permisos.",
        "No scripts, automatic commands or permissions were found.";
    imported: "Skill importada", "Skill imported";
    files: "Archivos", "Files";
    filesHelp: "Pulsa uno para ver su contenido.", "Click one to see its contents.";
    binaryFile: "No es texto, así que no se puede mostrar.", "It is not text, so it cannot be shown.";
    cutFile: "Es muy largo y solo se muestra el principio.", "It is very long and only the beginning is shown.";
    ignoredFiles: "Están fuera de la skill y no se importan:", "Outside the skill, not imported:";
    exportTo: "Exportar...", "Export...";
    exportTitle: "Exportar skill", "Export skill";
    exportWarning:
        "Antes de compartirla, comprueba que no lleva claves ni datos personales.",
        "Before sharing it, check that it has no keys or personal data.";
    exportStart: "Elegir dónde guardar", "Choose where to save";
    exported: "Skill exportada", "Skill exported";
    nothingToBackUp: "No tienes skills propias que guardar.", "You have no skills of your own to back up.";
    restoreBackup: "Restaurar copia", "Restore a backup";
    restoreBackupHelp:
        "Marca lo que quieras recuperar. Si ya hay otra versión, irá a la papelera y SkillDeck guardará una copia.",
        "Tick what you want to recover. If there is already another version, it goes to the Recycle Bin and SkillDeck keeps a backup.";
    stateMissing: "No está", "Missing";
    stateDifferent: "Distinta", "Different";
    stateSame: "Igual", "Same";
    chooseFolder: "Elegir carpeta...", "Choose folder...";
    projectNotFound:
        "No se encuentra este proyecto. Elige su carpeta para recuperar sus skills.",
        "This project was not found. Choose its folder to recover its skills.";
    restoreSettings:
        "Recuperar también el idioma, el tema y el orden de la lista",
        "Also recover the language, the theme and the list order";
    marksMerged:
        "Las favoritas y etiquetas de la copia se añaden a las que ya tienes.",
        "The favorites and tags in the backup are added to the ones you already have.";
    noBackupDetails:
        "Esta copia no incluye favoritas, etiquetas ni ajustes.",
        "This backup does not include favorites, tags or settings.";
    backupSynced:
        "Las skills de claude.ai no se restauran: Claude Code las descarga de tu cuenta.",
        "Skills from claude.ai are not restored: Claude Code downloads them from your account.";
    backupIgnored: "No se reconoce y no se restaura:", "Not recognized, not restored:";
    cleanup: "Limpieza", "Cleanup";
    cleanupHelp:
        "Skills activas que quizá sobren o necesiten arreglo. Desactivarlas no borra nada: puedes volver a activarlas cuando quieras.",
        "Enabled skills you may not need or that need fixing. Disabling them deletes nothing: you can enable them again at any time.";
    cleanupEmpty: "No hay nada que limpiar.", "There is nothing to clean up.";
    cleanupUnknown:
        "No se puede saber cuáles no usas: faltan los registros de Claude Code o no se entienden.",
        "It is not possible to tell which ones you do not use: the Claude Code logs are missing or cannot be understood.";
    cleanupTooShort:
        "Aún no se puede saber cuáles no usas: hay menos de una semana de registros.",
        "It is too early to tell which ones you do not use: there is less than a week of logs.";
    cleanupShared:
        "No se puede desactivar aquí: otra skill tiene la misma clave y podría desactivarse también. Cambia el nombre de una o borra la que sobre.",
        "It cannot be disabled here: another skill has the same key and could be disabled too. Rename one or delete the one you do not need.";
    showInList: "Ver en la lista", "Show in list";
    write: "Escribirla", "Write it";
    upload: "Subir un fichero", "Upload a file";
    content: "Contenido", "Content";
    contentHint:
        "Escribe o pega aquí las instrucciones. Si lo dejas vacío, se usa la plantilla.",
        "Write or paste the instructions here. If you leave it empty, the template is used.";
    headerAdded:
        "SkillDeck añade el nombre y la descripción a la cabecera si faltan o los cambias.",
        "SkillDeck adds the name and description to the header if they are missing or you change them.";
    headerBroken:
        "La cabecera no es YAML válido: se guardará tal cual y Claude Code ignorará sus campos.",
        "The header is not valid YAML: it will be saved as it is and Claude Code will ignore its fields.";
    dropHere: "Arrastra aquí un .md, .txt o .zip", "Drag a .md, .txt or .zip here";
    dropHelp:
        "Antes de guardar verás su contenido. No se ejecuta nada.",
        "You will see its contents before saving. Nothing is run.";
    chooseFile: "Elegir fichero...", "Choose file...";
    oneFile: "Añade los ficheros de uno en uno.", "Add the files one at a time.";
    replaceQuestion:
        "Ya hay una skill con ese nombre en esa ubicación. Si la reemplazas, la anterior irá a la papelera y SkillDeck guardará una copia.",
        "There is already a skill with that name in that location. If you replace it, the old one goes to the Recycle Bin and SkillDeck keeps a backup.";
    favorite: "Favorita", "Favorite";
    addFavorite: "Marcar como favorita", "Add to favorites";
    removeFavorite: "Quitar de favoritas", "Remove from favorites";
    tags: "Etiquetas", "Tags";
    editTags: "Etiquetas...", "Tags...";
    tagsHelp:
        "Pulsa una para ponerla o quitarla. Se guardan en SkillDeck, no en la skill.",
        "Click one to add or remove it. They are stored in SkillDeck, not in the skill.";
    newTag: "Etiqueta nueva", "New tag";
    add: "Añadir", "Add";
    tagsSaved: "Etiquetas guardadas", "Tags saved";
    restored: "Versión restaurada", "Version restored";
}
