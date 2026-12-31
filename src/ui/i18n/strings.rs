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
    menuNotes: "Memoria de Claude...", "Claude memory...";
    menuEdit: "Editar...", "Edit...";
    menuVersions: "Versiones...", "Versions...";
    menuUpdate: "Sustituir contenido...", "Replace contents...";
    replaceContents: "Sustituir contenido", "Replace contents";
    paste: "Pegar el texto", "Paste the text";
    pasteHint: "Pega aquí el texto nuevo.", "Paste the new text here.";
    pasteHelp:
        "Sustituye el texto actual. Se conservan el nombre, los demás archivos y, si el texto nuevo no trae otra, la descripción.",
        "Replaces the current text. The name, the other files and, unless the new text brings its own, the description are kept.";
    wholeFolderHelp:
        "Un .zip sustituye la carpeta entera de la skill. Se conserva su nombre.",
        "A .zip replaces the whole skill folder. Its name is kept.";
    removedFiles: "No están en el .zip y se quitarán:", "Not in the .zip, will be removed:";
    updateBackup:
        "Antes se guarda una copia, que puedes recuperar en Historial.",
        "A backup is saved first. You can restore it from History.";
    commandOneFile:
        "Un comando es un solo archivo: sube un .md o un .txt, o un .zip que solo contenga su SKILL.md.",
        "A command is a single file: upload a .md or a .txt, or a .zip that contains only its SKILL.md.";
    contentsReplaced: "Contenido sustituido", "Contents replaced";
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
    builtin: "Integrada", "Built-in";
    builtinPlural: "Integradas", "Built-in";
    aliases: "También", "Also";
    arguments: "Argumentos", "Arguments";
    builtinContent:
        "Viene dentro de Claude Code, sin un archivo que se pueda abrir. Escribe el comando en Claude Code para usarla.",
        "It comes inside Claude Code, with no file to open. Type the command in Claude Code to use it.";
    builtinsFailed:
        "No se pudo leer la lista de skills integradas de Claude Code. Pulsa F5 para reintentarlo.",
        "The list of skills built into Claude Code could not be read. Press F5 to try again.";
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
    unsavedDetail: "Perderás los cambios que no has guardado.", "You will lose the changes you have not saved.";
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
    nothingToBackUp: "No tienes skills ni bloques propios que guardar.", "You have no skills or blocks of your own to back up.";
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
    restoreBlocks: "Añadir también mis bloques", "Also add my blocks";
    restoreBlocksHelp:
        "No quita ninguno de los que ya tienes. Si hay otro distinto con el mismo título, se conservan los dos.",
        "It does not remove any you already have. If there is a different one with the same title, both are kept.";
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
    notes: "Memoria de Claude", "Claude memory";
    notesHelp:
        "Las instrucciones y notas que Claude usa en cada proyecto. Pulsa «Editar» para cambiarlas.",
        "The instructions and notes Claude uses in each project. Click \"Edit\" to change them.";
    noInstructions:
        "Ningún proyecto tiene un CLAUDE.md. Para crearlo, escribe /init en Claude Code dentro del proyecto.",
        "No project has a CLAUDE.md. To create one, type /init in Claude Code inside the project.";
    noMemory:
        "Claude aún no ha guardado notas de ningún proyecto. Se activan y se cambian con /memory en Claude Code.",
        "Claude has not saved notes about any project yet. Turn them on and change them with /memory in Claude Code.";
    claudeCode: "Configurar Claude Code", "Set up Claude Code";
    configureClaude: "Configurar Claude", "Set up Claude";
    menuClaude: "Configurar Claude Code...", "Set up Claude Code...";
    claudeInstructions: "Instrucciones", "Instructions";
    claudeMemory: "Memoria", "Memory";
    instructionsHelp:
        "Claude Code lee CLAUDE.md al empezar cada sesión. Escribe cómo quieres que actúe y cómo debe escribir el código: clases, comentarios, nombres, pruebas...",
        "Claude Code reads CLAUDE.md at the start of every session. Write how you want it to work and how it should write code: classes, comments, names, tests...";
    memoryHelp:
        "Notas que Claude guarda por su cuenta en cada proyecto. Corrige o borra las que ya no valgan.",
        "Notes Claude saves on its own in each project. Fix or delete the ones that no longer apply.";
    instructionsHint:
        "Escribe aquí tus normas o pulsa «Añadir bloque» para partir de un ejemplo.",
        "Write your rules here or click \"Add block\" to start from an example.";
    chooseDocument: "Elige un archivo de la lista.", "Choose a file from the list.";
    personalAll: "Todos los proyectos", "All projects";
    notCreated: "sin crear", "not created";
    addBlock: "Añadir bloque", "Add block";
    addBlockHelp:
        "Añade al final unas normas de ejemplo para que las adaptes.",
        "Adds some example rules at the end for you to adapt.";
    blockFromSelection: "Crear bloque con la selección...", "Create block from selection...";
    menuBlocks: "Mis bloques...", "My blocks...";
    ownBlocks: "Mis bloques", "My blocks";
    ownBlocksHelp:
        "Normas tuyas para añadirlas a cualquier CLAUDE.md o regla. Cambiar un bloque no cambia los archivos donde ya lo pusiste.",
        "Your own rules, ready to add to any CLAUDE.md or rule. Changing a block does not change the files where you already added it.";
    newBlock: "Bloque nuevo", "New block";
    blockTitle: "Título", "Title";
    untitled: "Sin título", "Untitled";
    blocksIncomplete:
        "Cada bloque necesita un título distinto y un contenido.",
        "Every block needs its own title and some content.";
    blocksSaved: "Bloques guardados", "Blocks saved";
    newRule: "+ Nueva regla...", "+ New rule...";
    newRuleHelp:
        "Un archivo de normas aparte, que puede valer solo para algunos archivos.",
        "A separate file of rules, which can apply only to some files.";
    ruleTitle: "Nueva regla", "New rule";
    ruleFiles: "Archivos...", "Files...";
    ruleFilesTitle: "Archivos de la regla", "Files for this rule";
    rulePatterns: "Se usa con estos archivos (uno por línea)", "Used with these files (one per line)";
    rulePatternsHelp:
        "*.rs son todos los .rs; src/**/*.{ts,tsx}, los .ts y .tsx de src. Si lo dejas vacío, Claude lee la regla en todas las sesiones.",
        "*.rs means every .rs file; src/**/*.{ts,tsx}, the .ts and .tsx files in src. If you leave it empty, Claude reads the rule in every session.";
    ruleApply: "Aplicar", "Apply";
    ruleCreated: "Regla creada", "Rule created";
    ruleAlways: "Claude la lee en todas las sesiones.", "Claude reads it in every session.";
    ruleOnlyWith: "Claude solo la lee al trabajar con", "Claude only reads it when working with";
    ruleInvalid:
        "La cabecera no es válida: Claude la ignora y lee la regla siempre. Los patrones van entre comillas.",
        "The header is not valid: Claude ignores it and always reads the rule. Patterns go in quotes.";
    documentHistoryHelp:
        "Copias anteriores a cada cambio. Al elegir una, se carga en el editor sin guardarla.",
        "Backups from before each change. Choosing one loads it into the editor without saving it.";
    versionLoaded: "Copia cargada. Falta guardar.", "Backup loaded. Not saved yet.";
    documentSaved: "Guardado. Claude lo leerá en la próxima sesión.", "Saved. Claude will read it in the next session.";
    instructionsTooLong:
        "Es muy largo: gasta más contexto en cada sesión y Claude puede seguirlo peor. Deja solo lo que haga falta siempre.",
        "It is very long: it uses more context in every session and Claude may follow it less well. Keep only what is always needed.";
    indexTooLong:
        "Es muy largo: Claude solo lee el principio de este archivo al empezar.",
        "It is very long: Claude only reads the beginning of this file when it starts.";
    localHelp:
        "Son tus normas para este proyecto. Si usas Git, añade el archivo a .gitignore para no compartirlo.",
        "These are your own rules for this project. If you use Git, add the file to .gitignore so it is not shared.";
    deleteFileQuestion: "¿Borrar este archivo?", "Delete this file?";
    installedPlugins: "Instalados", "Installed";
    availablePlugins: "Disponibles", "Available";
    noPlugins: "No tienes plugins instalados.", "You have no plugins installed.";
    pluginsNote:
        "Los plugins añaden a Claude Code skills, agentes, hooks o servidores MCP. Los cambios valen desde la próxima sesión.",
        "Plugins add skills, agents, hooks or MCP servers to Claude Code. Changes apply from the next session.";
    noCatalog:
        "No hay ningún catálogo descargado. Escribe /plugin en Claude Code para añadir uno.",
        "No catalog has been downloaded. Type /plugin in Claude Code to add one.";
    noPluginResults: "Ningún plugin coincide con la búsqueda.", "No plugins match your search.";
    install: "Instalar", "Install";
    installing: "Instalando", "Installing";
    installQuestion: "¿Instalar este plugin?", "Install this plugin?";
    installWarning:
        "Un plugin puede ejecutar programas en tu equipo con tus permisos. Instálalo solo si confías en su autor. Lo descarga tu Claude Code y necesita conexión.",
        "A plugin can run programs on your computer with your permissions. Install it only if you trust its author. Your Claude Code downloads it and needs a connection.";
    pluginInstalled: "Plugin instalado", "Plugin installed";
    claudeSettingsHelp:
        "Se guardan en tu settings.json personal y valen desde la próxima sesión. Los ajustes propios de un proyecto tienen preferencia.",
        "Saved in your personal settings.json, applied from the next session. A project's own settings take precedence.";
    claudeSettingSaved: "Ajuste de Claude Code guardado", "Claude Code setting saved";
    settingsBroken:
        "El settings.json de Claude Code no es válido. Corrígelo para poder cambiar aquí los ajustes.",
        "The Claude Code settings.json is not valid. Fix it to change the settings here.";
    autoMemory: "Dejar que Claude guarde notas por su cuenta", "Let Claude save notes on its own";
    autoMemoryHelp:
        "Apunta lo que aprende de cada proyecto para la próxima vez. Desactivarlo no borra las notas.",
        "It writes down what it learns about each project for next time. Turning it off does not delete the notes.";
    claudeAnswers: "Respuestas", "Answers";
    answerLanguage: "Idioma de las respuestas", "Answer language";
    answerLanguageHelp: "Por defecto, Claude usa el idioma en el que le escribes.", "By default, Claude uses the language you write in.";
    outputStyle: "Estilo", "Style";
    outputStyleHelp: "Cuánto explica y cuánta iniciativa toma.", "How much it explains and how much initiative it takes.";
    styleConcise: "Conciso", "Concise";
    styleProactive: "Con iniciativa", "Proactive";
    styleExplanatory: "Explicativo", "Explanatory";
    styleLearning: "Para aprender", "Learning";
    effort: "Esfuerzo", "Effort";
    effortHelp:
        "Cuánto razona antes de responder. Más esfuerzo gasta más cuota; no todos los modelos lo admiten.",
        "How much it reasons before answering. More effort uses more quota; not every model supports it.";
    effortLow: "Bajo", "Low";
    effortMedium: "Medio", "Medium";
    effortHigh: "Alto", "High";
    effortVeryHigh: "Muy alto", "Very high";
    otherValue: "Otro", "Other";
    attribution: "Firmar los commits y las pull requests como Claude", "Sign commits and pull requests as Claude";
    attributionHelp:
        "Si lo desactivas, Claude Code no añade «Co-Authored-By» ni su mención en las pull requests.",
        "If you turn it off, Claude Code adds neither \"Co-Authored-By\" nor its mention in pull requests.";
    initWithoutFile:
        "Se usó /init, pero el proyecto no tiene ningún CLAUDE.md.",
        "/init was used, but the project has no CLAUDE.md.";
    lastInit: "Último /init", "Last /init";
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
    agent: "Subagente", "Subagent";
    agents: "Subagentes", "Subagents";
    agentsHelp:
        "Ayudantes a los que Claude encarga una tarea y que trabajan aparte, sin llenar tu conversación. Claude decide cuándo usarlos por su descripción.",
        "Helpers Claude hands a task to. They work separately, without filling up your conversation. Claude decides when to use them from their description.";
    noAgents:
        "No tienes ningún subagente. Pulsa «+ Nuevo subagente» para crear el primero.",
        "You have no subagents. Click \"+ New subagent\" to create the first one.";
    newAgent: "+ Nuevo subagente...", "+ New subagent...";
    newAgentHelp:
        "Crea un ayudante con sus propias instrucciones y herramientas.",
        "Creates a helper with its own instructions and tools.";
    agentTitle: "Nuevo subagente", "New subagent";
    agentDescriptionHelp:
        "Di qué hace y cuándo debe usarlo Claude.",
        "Say what it does and when Claude should use it.";
    agentReadOnly:
        "Solo puede leer y buscar, no cambiar archivos ni ejecutar órdenes",
        "It can only read and search, not change files or run commands";
    agentBody:
        "Escribe aquí qué debe hacer, paso a paso, y qué tiene que devolver al terminar.",
        "Write here what it should do, step by step, and what it must return when it finishes.";
    agentCreated: "Subagente creado. Falta escribir sus instrucciones.", "Subagent created. Now write its instructions.";
    agentSaved: "Subagente guardado", "Subagent saved";
    permissions: "Permisos", "Permissions";
    permissionsHelp:
        "Qué puede hacer Claude sin preguntar. Se juntan las reglas de todos los archivos: primero mandan las que bloquean, después las que preguntan y al final las que permiten.",
        "What Claude can do without asking. The rules in every file are combined: the ones that block come first, then the ones that ask and finally the ones that allow.";
    onlyWarnings: "Ver solo las que tienen avisos", "Show only the ones with warnings";
    decisionDeny: "Bloquear", "Block";
    decisionAsk: "Preguntar", "Ask";
    decisionAllow: "Permitir", "Allow";
    reachPersonal: "para ti, en todos los proyectos", "for you, in every project";
    reachShared: "para todos los que usen el proyecto", "for everyone who uses the project";
    reachLocal: "solo para ti, en este proyecto", "only for you, in this project";
    addRule: "Añadir regla...", "Add rule...";
    noPermissionRules: "Sin reglas.", "No rules.";
    noRuleWarnings: "Ninguna regla con avisos.", "No rules with warnings.";
    permissionsBroken:
        "Este archivo no es válido. Corrígelo para poder cambiar aquí sus reglas.",
        "This file is not valid. Fix it to change its rules here.";
    skipsAllPermissions:
        "Peligroso: defaultMode es bypassPermissions y Claude no pide permiso para casi nada.",
        "Dangerous: defaultMode is bypassPermissions and Claude asks for permission for almost nothing.";
    permissionTitle: "Nueva regla de permisos", "New permission rule";
    permissionRule: "Regla", "Rule";
    permissionRuleHelp:
        "Bash(npm test *) son las órdenes que empiezan así; Edit(/src/**), los archivos de src; WebFetch(domain:docs.rs), esa web; Agent(Explore), ese subagente.",
        "Bash(npm test *) means commands that start like that; Edit(/src/**), the files in src; WebFetch(domain:docs.rs), that website; Agent(Explore), that subagent.";
    cost: "Contexto", "Context";
    costHelp:
        "Lo que Claude lee al empezar, antes de que escribas nada. Es una estimación y no cuenta lo propio de Claude Code ni los servidores MCP. Para la cifra exacta, escribe /context en Claude Code.",
        "What Claude reads at the start, before you type anything. It is an estimate and leaves out Claude Code's own text and MCP servers. For the exact figure, type /context in Claude Code.";
    outsideProjects: "Fuera de tus proyectos", "Outside your projects";
    costInstructions: "Los CLAUDE.md, con los archivos que importan.", "The CLAUDE.md files, with the files they import.";
    costRules: "Reglas", "Rules";
    costRulesHelp:
        "Solo las que se leen siempre. Para ahorrar, indica con qué archivos se usa cada una.",
        "Only the ones that are always read. To save tokens, say which files each one is for.";
    costMemory: "El principio del índice de notas.", "The beginning of the notes index.";
    costSkills: "Lista de skills", "Skill list";
    costSkillsHelp:
        "El nombre y la descripción de cada skill activa. El resto se lee solo al usarla.",
        "The name and description of each enabled skill. The rest is only read when it is used.";
    costListing:
        "Claude Code reserva para esta lista el 1 % del contexto. Si no cabe, quita las descripciones de las que menos usas y puede dejar de activarlas. Desactiva las que sobren.",
        "Claude Code sets aside 1% of the context for this list. If it does not fit, it drops the descriptions of the ones you use least and may stop triggering them. Disable the ones you do not need.";
    costAgents: "El nombre y la descripción de cada subagente.", "The name and description of each subagent.";
    menuTrial: "Probar qué skill se activa...", "Test which skill is triggered...";
    trialTitle: "Probar qué skill se activa", "Test which skill is triggered";
    trialHelp:
        "Escribe una petición y Claude dirá qué skill usaría, sin ejecutar nada. Es una predicción: en una sesión real puede elegir otra. No cuenta las integradas en Claude Code.",
        "Write a request and Claude will say which skill it would use, without running anything. It is a prediction: in a real session it may choose another. The ones built into Claude Code are left out.";
    trialRequest: "Petición", "Request";
    trialHint: "Prepara las notas de la próxima versión", "Prepare the notes for the next version";
    trialPrivacy:
        "Envía a Claude la petición y el nombre y la descripción de tus skills activas.",
        "It sends Claude the request and the name and description of your enabled skills.";
    trialStart: "Probar", "Test";
    trialWorking: "Claude está eligiendo...", "Claude is choosing...";
    trialChosen: "Usaría", "It would use";
    trialNone: "No usaría ninguna skill", "It would not use any skill";
    trialOthers: "También encajan:", "These also match:";
    trialNoSkills: "Aquí no hay ninguna skill que Claude pueda elegir.", "There are no skills Claude can choose here.";
    trialUnreadable: "No se entiende la respuesta de Claude. Vuelve a intentarlo.", "Claude's answer could not be understood. Try again.";
    menuUpdates: "Buscar actualizaciones...", "Check for updates...";
    updates: "Actualizaciones", "Updates";
    updateChecking: "Consultando GitHub...", "Asking GitHub...";
    updateOpen: "Ir a la descarga", "Go to the download";
    updateInstall: "Actualizar ahora", "Update now";
    updateNews: "Ver novedades en GitHub", "See what's new on GitHub";
    updateHelp:
        "SkillDeck la descargará de GitHub, se cerrará y se volverá a abrir ya actualizado. Se conservan tus ajustes y tu historial.",
        "SkillDeck will download it from GitHub, close and open again already updated. Your settings and history are kept.";
    updateDownloading: "Descargando la versión", "Downloading version";
    updateOnStart: "Buscar al abrir SkillDeck", "Check when SkillDeck opens";
    updateOnStartHelp: "Solo avisa. No descarga nada sin preguntar.", "It only tells you. Nothing is downloaded without asking.";
    updateCheckNow: "Buscar ahora", "Check now";
}
