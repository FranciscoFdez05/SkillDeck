// La interfaz real, sin ventana, sobre carpetas temporales.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use eframe::egui::{
    DroppedFile, Key, MissingGlyphPolicy, Modifiers, RawInput, ViewportCommand, ViewportEvent, ViewportId,
    accesskit::Role, vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use skilldeck::core::claude::assistant::AssistantError;
use skilldeck::core::claude::blocks::OwnBlock;
use skilldeck::core::claude::builtins::{LoadFn, build};
use skilldeck::core::storage::config::{Config, Language, ThemeChoice};
use skilldeck::core::update::{Edition, InstallError, UpdateError};
use skilldeck::ui::app::{Paths, SkillDeckApp, System};
use tempfile::TempDir;

mod common;

use common::{demo, fake_claude, logs};

type App = Option<SkillDeckApp>;

fn fakeTrash(path: &Path) -> Result<(), String> {
    if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }.map_err(|e| e.to_string())
}

/// Un solo `claude` simulado para todas las pruebas: propone dos cambios
/// separados sobre la skill `revisar-textos`.
fn fakeClaude() -> Option<PathBuf> {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    let program = PROGRAM.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("claude-simulado");
        fs::create_dir_all(&folder).unwrap();
        let (_, original) = demo::SPANISH.iter().find(|(path, _)| path.contains("revisar-textos")).unwrap();
        let proposal = original
            .replace(
                "sin cambiar el tono del autor",
                "sin cambiar el tono. Úsala cuando te pasen un borrador",
            )
            .replace("- Respeta los nombres propios y el código.", "- No toques nombres propios ni código.");
        let summary = "He dejado claro cuándo usarla y he hecho más directa la última norma.";
        fake_claude::answering(&folder, summary, proposal.trim())
    });
    Some(program.clone())
}

thread_local! {
    /// Lo que se "elige" en las ventanas de abrir y guardar. Cada prueba tiene su hilo.
    static CHOSEN_ZIP: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// Integradas de Claude Code. De entrada, ninguna.
    static BUILTINS: Cell<LoadFn> = const { Cell::new(|_| Ok(Vec::new())) };
    static CHOSEN_FOLDER: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// `claude` distinto del habitual, si la prueba lo necesita.
    static OTHER_CLAUDE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

fn chosenZip() -> Option<PathBuf> {
    CHOSEN_ZIP.with_borrow(Clone::clone)
}

const FAKE_SYSTEM: System = System {
    trash: fakeTrash,
    openFolder: |_| Ok(()),
    pickFolder: || CHOSEN_FOLDER.with_borrow(Clone::clone),
    pickSkill: chosenZip,
    pickZip: chosenZip,
    saveZip: |_| chosenZip(),
    findClaude: || OTHER_CLAUDE.with_borrow(Clone::clone).or_else(fakeClaude),
    loadBuiltins: |_| Ok(Vec::new()),
    checkUpdate: || LATEST_VERSION.lock().unwrap().clone(),
    edition: || EDITION.get(),
    downloadUpdate: |_, version, folder, _| match version {
        "999.0.0" => Ok(folder.join("nueva.exe")),
        _ => Err(InstallError::Corrupted),
    },
    installUpdate: |edition, file| {
        INSTALLED.set(Some((edition, file.to_path_buf())));
        Ok(())
    },
    openPage: |_| Ok(()),
};

thread_local! {
    static EDITION: Cell<Option<Edition>> = const { Cell::new(None) };
    static INSTALLED: RefCell<Option<(Edition, PathBuf)>> = const { RefCell::new(None) };
}

/// Las pruebas que cambian `LATEST_VERSION` no pueden ir a la vez.
static UPDATE_TESTS: Mutex<()> = Mutex::new(());

/// Lo que «responde» GitHub. La consulta va en otro hilo.
static LATEST_VERSION: Mutex<Result<String, UpdateError>> = Mutex::new(Err(UpdateError::NoRelease));

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new(language: Language, theme: ThemeChoice) -> Self {
        Self::with(language, theme, demo::SPANISH)
    }

    fn with(language: Language, theme: ThemeChoice, samples: &[(&str, &str)]) -> Self {
        let fixture = Self { root: tempfile::tempdir().unwrap() };
        let project = fixture.path("home/proyectos/tienda-web");
        fs::create_dir_all(&project).unwrap();
        let config = Config { language, theme, projects: vec![project], ..Config::default() };
        config.save(&fixture.path("data")).unwrap();
        for (path, text) in samples {
            fixture.write(path, text);
        }
        fixture
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }

    fn open(&self, width: f32, height: f32, rendered: bool) -> Harness<'static, App> {
        let (claudeDir, dataDir, home) = (self.path("home/.claude"), self.path("data"), self.path("home"));
        let builder = Harness::<App>::builder().with_size(vec2(width, height)).with_max_steps(30);
        let builder = if rendered { builder.wgpu() } else { builder };
        let mut harness = builder.build_ui_state(
            move |ui, app: &mut App| {
                let app = app.get_or_insert_with(|| {
                    let paths = Paths {
                        claudeDir: claudeDir.clone(),
                        dataDir: dataDir.clone(),
                        home: Some(home.clone()),
                    };
                    let system = System { loadBuiltins: BUILTINS.get(), ..FAKE_SYSTEM };
                    SkillDeckApp::new(ui.ctx(), paths, system)
                });
                // Como en la aplicación: un cuadro si ninguna fuente tiene el carácter.
                ui.ctx().set_missing_glyph_policy(MissingGlyphPolicy::Tofu);
                eframe::App::logic(app, ui.ctx(), &mut eframe::Frame::_new_kittest());
                app.draw(ui);
            },
            None,
        );
        harness.run_steps(4);
        // Los usos se leen en otro hilo.
        std::thread::sleep(Duration::from_millis(if rendered { 400 } else { 60 }));
        harness.run_steps(2);
        harness
    }
}

fn click(harness: &mut Harness<'static, App>, label: &str) {
    // Con un menú o un diálogo abierto, el último es el de encima.
    harness.get_all_by_role_and_label(Role::Button, label).last().unwrap().click();
    harness.run_steps(3);
}

fn openMenu(harness: &mut Harness<'static, App>, command: &str) {
    harness.get_by_role_and_label(Role::ListItem, command).click();
    harness.run_steps(3);
    click(harness, "Skill");
}

fn typeInto(harness: &mut Harness<'static, App>, role: Role, text: &str) {
    harness.get_by_role(role).focus();
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(1);
    harness.get_by_role(role).type_text(text);
    harness.run_steps(3);
}

/// Si algún campo de varias líneas contiene justo ese texto.
fn hasText(harness: &Harness<'static, App>, text: &str) -> bool {
    harness.get_all_by_role(Role::MultilineTextInput).any(|field| field.value().as_deref() == Some(text))
}

fn writeInField(harness: &mut Harness<'static, App>, role: Role, label: &str, text: &str) {
    harness.get_by_role_and_label(role, label).focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(1);
    harness.get_by_role_and_label(role, label).type_text(text);
    harness.run_steps(3);
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|error| error.to_string())
    }
}

fn dropFiles(harness: &mut Harness<'static, App>, paths: &[PathBuf]) {
    for path in paths {
        harness.input_mut().dropped_files.push(Arc::new(Dropped(path.clone())));
    }
    harness.run_steps(4);
}

#[test]
fn addsAWrittenSkillAndAsksBeforeReplacing() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Añadir skill");
    let content = "# Actas\n\nResume las reuniones.\n";
    writeInField(&mut harness, Role::MultilineTextInput, "Contenido", content);
    assert!(hasText(&harness, "Resume las reuniones."), "descripción propuesta");
    writeInField(&mut harness, Role::MultilineTextInput, "Descripción", "Resume actas: úsala tras reunirse.");
    writeInField(&mut harness, Role::MultilineTextInput, "Contenido", &format!("{content}Más.\n"));
    assert!(hasText(&harness, "Resume actas: úsala tras reunirse."), "no pisa lo escrito a mano");
    writeInField(&mut harness, Role::TextInput, "Nombre", "changelog");
    let target = "home/.claude/skills/changelog/SKILL.md";
    let original = fixture.read(target);
    click(&mut harness, "Crear");
    assert!(harness.query_by_label_contains("Ya hay una skill con ese nombre").is_some());
    assert_eq!(fixture.read(target), original, "falta confirmar");
    // Con otro nombre deja de preguntar; al volver al repetido, sigue sin pisarlo.
    writeInField(&mut harness, Role::TextInput, "Nombre", "changelog-dos");
    harness.run_steps(4);
    click(&mut harness, "Crear");
    assert_eq!(fixture.read(target), original);
    assert_eq!(
        fixture.read("home/.claude/skills/changelog-dos/SKILL.md"),
        format!(
            "---\nname: changelog-dos\ndescription: \"Resume actas: úsala tras reunirse.\"\n---\n\n{content}Más.\n"
        )
    );
    // La fila aparece sin reiniciar, aunque el filtro anterior la ocultara.
    harness.get_by_role_and_label(Role::ListItem, "/changelog-dos");
}

#[test]
fn addsALooseFileAfterReviewingIt() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    fixture.write("Changelog.txt", "Usa !`git log`.\n");
    let source = fixture.path("Changelog.txt");
    CHOSEN_ZIP.set(Some(source.clone()));
    click(&mut harness, "Añadir skill");
    // El diálogo se recoloca al abrirse.
    harness.run_steps(4);
    harness.get_by_role_and_label(Role::RadioButton, "Subir un fichero").click();
    harness.run_steps(6);
    click(&mut harness, "Elegir fichero...");
    assert!(harness.query_all_by_label_contains("git log").next().is_some());
    assert!(hasText(&harness, "Usa !`git log`.\n"), "se ve sin pulsar nada");
    let target = "home/.claude/skills/changelog/SKILL.md";
    let original = fixture.read(target);
    harness.run_steps(4);
    harness.get_all_by_role_and_label(Role::Button, "Importar").last().unwrap().click();
    harness.run_steps(6);
    assert_eq!(fixture.read(target), original, "falta confirmar");
    click(&mut harness, "Reemplazar");
    assert_eq!(
        fixture.read(target),
        "---\nname: changelog\ndescription: Usa !git log.\n---\n\nUsa !`git log`.\n"
    );
    assert!(fixture.path("data/backups").read_dir().unwrap().next().is_some());

    // Arrastrar: uno abre la revisión; varios o de otro tipo, un aviso.
    fixture.write("programa.exe", "MZ");
    dropFiles(&mut harness, &[fixture.path("programa.exe")]);
    assert!(harness.query_by_label_contains("Solo se admiten").is_some());
    dropFiles(&mut harness, &[source.clone(), source.clone()]);
    assert!(harness.query_by_label_contains("de uno en uno").is_some());
    dropFiles(&mut harness, &[source]);
    assert!(harness.query_by_label("Importar skill").is_some());
    click(&mut harness, "Cancelar");
    // Con algo a medio escribir, un archivo arrastrado no lo sustituye.
    click(&mut harness, "Añadir skill");
    writeInField(&mut harness, Role::MultilineTextInput, "Contenido", "a medias");
    dropFiles(&mut harness, &[fixture.path("Changelog.txt")]);
    assert!(hasText(&harness, "a medias"));
}

fn rowNames(harness: &Harness<'static, App>) -> Vec<String> {
    harness.get_all_by_role(Role::ListItem).filter_map(|row| row.accesskit_node().label()).collect()
}

#[test]
fn tagsAndFavoritesStayOutOfTheSkills() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    assert_ne!(rowNames(&harness)[0], "/revisar-textos");
    harness.get_by_role_and_label(Role::CheckBox, "Favorita: /revisar-textos").click();
    harness.run_steps(3);
    assert_eq!(rowNames(&harness)[0], "/revisar-textos");

    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Etiquetas...");
    writeInField(&mut harness, Role::TextInput, "Etiqueta nueva", "textos, casa");
    click(&mut harness, "Guardar");
    harness.get_by_role_and_label(Role::RadioButton, "casa").click();
    harness.run_steps(3);
    assert_eq!(rowNames(&harness), ["/revisar-textos"]);

    // Siguen ahí al volver a abrir el programa y tras cambiar el nombre.
    drop(harness);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Cambiar nombre");
    harness.get_all_by_role(Role::TextInput).last().unwrap().type_text("-ya");
    harness.run_steps(3);
    click(&mut harness, "Cambiar nombre");
    assert_eq!(rowNames(&harness)[0], "/revisar-textos-ya");
    let renamed = "home/.claude/skills/revisar-textos-ya/SKILL.md";
    assert_eq!(fixture.read(renamed), original.replace("name: revisar-textos", "name: revisar-textos-ya"));
    assert!(fixture.read("data/config.json").contains("personal|skill|revisar-textos-ya"));

    // Quitar la última etiqueta retira también su filtro.
    openMenu(&mut harness, "/revisar-textos-ya");
    click(&mut harness, "Etiquetas...");
    for tag in ["casa", "textos"] {
        harness.get_all_by_role_and_label(Role::RadioButton, tag).last().unwrap().click();
        harness.run_steps(3);
    }
    click(&mut harness, "Guardar");
    assert!(harness.query_by_role_and_label(Role::RadioButton, "casa").is_none());
    openMenu(&mut harness, "/revisar-textos-ya");
    click(&mut harness, "Borrar");
    click(&mut harness, "Borrar");
    assert!(!fixture.read("data/config.json").contains("revisar-textos"));
}

#[test]
fn separatesOwnSkillsFromClaudeOnes() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    for name in ["pdf", "docx", "subida"] {
        let text = format!("---\nname: {name}\ndescription: Prueba.\n---\n");
        fixture.write(&format!("home/.claude/skills/synced/cuenta/{name}/SKILL.md"), &text);
    }
    fixture.write(
        "home/.claude/skills/synced/cuenta/manifest.json",
        r#"{"skills": [
            {"skillId": "pdf", "name": "pdf", "source": "anthropic"},
            {"skillId": "docx", "name": "docx", "source": "anthropic-example"},
            {"skillId": "skill_01", "name": "subida", "source": "custom"}
        ]}"#,
    );
    let mut harness = fixture.open(1240.0, 2000.0, false);
    openTab(&mut harness, "Mis skills (6)");
    let own = rowNames(&harness);
    assert_eq!(own.len(), 6);
    assert!(own.contains(&"/anthropic-skills:subida".to_owned()));

    openTab(&mut harness, "Base de Claude (2)");
    assert_eq!(rowNames(&harness), ["/anthropic-skills:docx", "/anthropic-skills:pdf"]);
    assert!(harness.query_by_label("Grupo: Base de Claude").is_some());
    harness.get_by_role_and_label(Role::CheckBox, "Favorita: /anthropic-skills:pdf").click();
    harness.run_steps(3);
    openTab(&mut harness, "Favoritas (1)");
    assert_eq!(rowNames(&harness), ["/anthropic-skills:pdf"]);
    openTab(&mut harness, "Mis skills (6)");
    assert!(harness.query_by_role(Role::ListItem).is_none(), "las favoritas se cuentan por grupo");
}

#[test]
fn showsTheSkillsBuiltIntoClaudeCode() {
    BUILTINS.set(|_| {
        Ok(vec![
            build("init", "", Vec::new(), "Initialize a new CLAUDE.md file"),
            build("usage", "", vec!["cost".into()], "Show session cost"),
            build("changelog", "", Vec::new(), "Browse the release notes"),
        ])
    });
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    // `changelog` no sale: Claude Code usa la personal, que se llama igual.
    openTab(&mut harness, "Base de Claude (2)");
    assert_eq!(rowNames(&harness), ["/init", "/usage"]);

    harness.get_by_role_and_label(Role::ListItem, "/usage").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("Origen: Integrada").is_some());
    assert!(harness.query_by_label("También: /cost").is_some());
    for label in ["Ver", "Abrir carpeta", "Borrar"] {
        let button = harness.get_by_role_and_label(Role::Button, label);
        assert!(button.accesskit_node().is_disabled(), "{label}");
    }
    typeInto(&mut harness, Role::TextInput, "cost");
    assert_eq!(rowNames(&harness), ["/usage"]);
}

#[test]
fn saysWhenClaudeCodeDoesNotAnswer() {
    BUILTINS.set(|_| Err(AssistantError::Unreadable));
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let harness = fixture.open(1240.0, 2000.0, false);
    assert!(harness.query_by_label_contains("integradas de Claude Code").is_some());
    assert!(!rowNames(&harness).is_empty());
}

#[test]
fn searchIgnoresAccentsAndFilters() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 5);
    typeInto(&mut harness, Role::TextInput, "ortografia");
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 1);
    harness.get_by_role_and_label(Role::ListItem, "/revisar-textos");
    typeInto(&mut harness, Role::TextInput, "nada parecido");
    click(&mut harness, "Quitar filtros");
    harness.get_by_role_and_label(Role::ComboBox, "Origen: Todas").click();
    harness.run_steps(3);
    click(&mut harness, "Comandos");
    harness.get_by_role_and_label(Role::ListItem, "/git:ramas");
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 1);
}

#[test]
fn detailsShowTheWholeFile() {
    let fixture = Fixture::with(Language::Spanish, ThemeChoice::Light, &[]);
    let text = format!("# Larga\n{}{} final", "línea\n".repeat(200), "ancha ".repeat(100));
    fixture.write("home/.claude/skills/larga/SKILL.md", &text);
    let mut harness = fixture.open(1240.0, 900.0, false);
    harness.get_by_role_and_label(Role::ListItem, "/larga").click();
    harness.run_steps(3);
    assert!(harness.get_all_by_role(Role::Label).any(|label| label.value().as_deref() == Some(&*text)));
}

#[test]
fn createsFromTheDialogAndOpensTheEditor() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Añadir skill");
    let nameField = harness.get_all_by_role(Role::TextInput).last().unwrap();
    nameField.focus();
    nameField.type_text("../mala");
    harness.run_steps(3);
    click(&mut harness, "Crear");
    assert!(harness.query_by_label_contains("Usa solo minúsculas").is_some());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(1);
    let nameField = harness.get_all_by_role(Role::TextInput).last().unwrap();
    nameField.focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(1);
    harness.get_all_by_role(Role::TextInput).last().unwrap().type_text("buena");
    harness.run_steps(3);
    click(&mut harness, "Crear");
    assert!(fixture.read("home/.claude/skills/buena/SKILL.md").starts_with("---\nname: buena\n"));
    harness.get_by_role_and_label(Role::Button, "Volver");
}

#[test]
fn editsSavesAndProtectsUnsavedChanges() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Editar");
    typeInto(&mut harness, Role::MultilineTextInput, "texto nuevo");
    click(&mut harness, "Volver");
    harness.get_by_label("¿Salir sin guardar?");
    click(&mut harness, "Cancelar");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(3);
    assert_eq!(fixture.read("home/.claude/skills/revisar-textos/SKILL.md"), "texto nuevo");
    assert!(fixture.path("data/backups").read_dir().unwrap().next().is_some());

    // Si otro programa lo cambia, pregunta antes de reemplazarlo.
    fixture.write("home/.claude/skills/revisar-textos/SKILL.md", "de fuera");
    typeInto(&mut harness, Role::MultilineTextInput, "mio");
    click(&mut harness, "Guardar");
    assert_eq!(fixture.read("home/.claude/skills/revisar-textos/SKILL.md"), "de fuera");
    click(&mut harness, "Reemplazar");
    assert_eq!(fixture.read("home/.claude/skills/revisar-textos/SKILL.md"), "mio");
}

/// Con la ventana minimizada, eframe solo llama a `logic`: la pregunta no puede
/// depender de que se dibuje.
#[test]
fn closingAsksBeforeLosingChanges() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let paths = Paths { claudeDir: fixture.path("home/.claude"), dataDir: fixture.path("data"), home: None };
    let mut harness = fixture.open(1240.0, 2000.0, false);
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Editar");
    typeInto(&mut harness, Role::MultilineTextInput, "texto nuevo");
    let mut input = RawInput::default();
    input.viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    let ctx = harness.ctx.clone();
    let close = |app: &mut SkillDeckApp| {
        let output = ctx.run_logic(&input, |ctx| {
            eframe::App::logic(app, ctx, &mut eframe::Frame::_new_kittest());
        });
        let commands = output.viewport_commands.get(&ViewportId::ROOT).cloned().unwrap_or_default();
        commands.contains(&ViewportCommand::CancelClose)
    };
    assert!(close(harness.state_mut().as_mut().unwrap()));
    assert!(!close(&mut SkillDeckApp::new(&ctx, paths, FAKE_SYSTEM)));
    harness.run_steps(3);
    harness.get_by_label("¿Salir sin guardar?");
}

#[test]
fn menuDisablesAndDeletes() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Desactivar");
    assert!(fixture.read("home/.claude/settings.json").contains("\"revisar-textos\": \"off\""));
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Borrar");
    assert!(fixture.path("home/.claude/skills/revisar-textos").exists(), "falta confirmar");
    click(&mut harness, "Borrar");
    assert!(!fixture.path("home/.claude/skills/revisar-textos").exists());
}

fn openTab(harness: &mut Harness<'static, App>, label: &str) {
    harness.get_by_role_and_label(Role::RadioButton, label).click();
    harness.run_steps(4);
}

fn openEditor(harness: &mut Harness<'static, App>, search: &str) {
    typeInto(harness, Role::TextInput, search);
    click(harness, "Editar");
    harness.run_steps(2);
}

#[test]
fn replacesContentsByPastingOrUploading() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    let target = "home/.claude/skills/revisar-textos/SKILL.md";
    openEditor(&mut harness, "ortografia");
    click(&mut harness, "Sustituir contenido");
    harness.run_steps(4);
    writeInField(&mut harness, Role::MultilineTextInput, "Contenido", "Texto pegado.");
    // Con algo escrito, un archivo arrastrado no lo sustituye.
    fixture.write("nuevo.md", "Texto subido.\n");
    dropFiles(&mut harness, &[fixture.path("nuevo.md")]);
    assert!(hasText(&harness, "Texto pegado."));
    click(&mut harness, "Reemplazar");
    assert!(fixture.read(target).starts_with("---\nname: revisar-textos\ndescription: "));
    assert!(fixture.read(target).ends_with("\n---\n\nTexto pegado."));
    // El editor enseña lo nuevo y no queda como cambio sin guardar.
    assert!(hasText(&harness, &fixture.read(target)));
    click(&mut harness, "Volver");

    let command = harness.get_by_role_and_label(Role::ListItem, "/revisar-textos");
    command.click();
    harness.run_steps(3);
    click(&mut harness, "Skill");
    click(&mut harness, "Sustituir contenido...");
    harness.run_steps(4);
    dropFiles(&mut harness, &[fixture.path("nuevo.md")]);
    harness.run_steps(4);
    assert!(hasText(&harness, "Texto subido.\n"), "se ve antes de guardar");
    assert!(fixture.read(target).ends_with("Texto pegado."), "falta confirmar");
    click(&mut harness, "Reemplazar");
    assert!(fixture.read(target).ends_with("\n---\n\nTexto subido.\n"));
}

fn askClaude(harness: &mut Harness<'static, App>) {
    click(harness, "Mejorar con IA");
    assert!(harness.query_by_label_contains("gasta cuota").is_some());
    click(harness, "Pedir mejora");
    let started = Instant::now();
    while harness.query_by_label("Propuesta de Claude").is_none() {
        assert!(started.elapsed() < Duration::from_secs(20), "sin propuesta");
        std::thread::sleep(Duration::from_millis(30));
        harness.run_steps(1);
    }
    harness.run_steps(2);
}

const REVIEW_SKILL: &str = "home/.claude/skills/revisar-textos/SKILL.md";

#[test]
fn formChangesOnlyItsField() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 2400.0, false);
    openEditor(&mut harness, "ortografia");
    openTab(&mut harness, "Campos");
    harness.get_by_role_and_label(Role::ComboBox, "disable-model-invocation: Por defecto").click();
    harness.run_steps(3);
    click(&mut harness, "Sí");
    click(&mut harness, "Guardar");
    let expected = original
        .replace("allowed-tools: Read Edit\n", "allowed-tools: Read Edit\ndisable-model-invocation: true\n");
    assert_eq!(fixture.read(REVIEW_SKILL), expected);
}

#[test]
fn settingsChangeThemeAndLanguage() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 760.0, false);
    click(&mut harness, "Ajustes");
    harness.get_by_role_and_label(Role::RadioButton, "Claro").click();
    harness.run_steps(3);
    harness.get_by_role_and_label(Role::RadioButton, "English").click();
    harness.run_steps(3);
    harness.get_by_role_and_label(Role::RadioButton, "Light");
    let config = Config::load(&fixture.path("data"));
    assert!(config.theme == ThemeChoice::Light && config.language == Language::English);
}

/// Todas las lecturas pasan por el mismo hilo: tiene que seguir vivo tras la primera.
#[test]
fn refreshingReadsTheUsageAgain() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    assert!(harness.query_by_label_contains("Sin datos de uso").is_some());
    for (day, expected) in [(20, "1 uso ·"), (21, "2 usos ·"), (22, "3 usos ·")] {
        let used = logs::typed("changelog", &format!("2026-12-{day}T10:00:00.000Z"), "C:/x");
        fixture.write(&format!("home/.claude/projects/p/{day}.jsonl"), &logs::lines(&[used]));
        harness.key_press(Key::F5);
        waitFor(&mut harness, |harness| harness.query_by_label_contains(expected).is_some());
    }
}

#[test]
fn helpShowsTheLicenses() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1000.0, 700.0, false);
    click(&mut harness, "Ayuda");
    harness.get_by_label_contains("Licencias").click();
    // El diálogo se recoloca al abrirse.
    harness.run_steps(8);
    assert!(harness.query_by_label("MIT License").is_some());
    click(&mut harness, "Cerrar");
    assert!(harness.query_by_label("MIT License").is_none());
}

/// Archivos dañados, enormes o raros: se avisa o se omiten, pero nada se cierra.
#[test]
fn survivesDamagedFiles() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let huge = format!("---\nname: enorme\ndescription: x\n---\n{}", "línea larga 🦀 ".repeat(60_000));
    fixture.write("home/.claude/skills/enorme/SKILL.md", &huge);
    fixture.write("home/.claude/skills/vacia/SKILL.md", "");
    fixture.write("home/.claude/skills/rota/SKILL.md", "---\nname: [\n: :\n---\n\u{202e}\u{0}\u{feff}ñ𝕏\n");
    fs::create_dir_all(fixture.path("home/.claude/skills/binaria")).unwrap();
    fs::write(fixture.path("home/.claude/skills/binaria/SKILL.md"), [0xff, 0xfe, 0x00, 0xd8]).unwrap();
    fixture.write("home/.claude/settings.json", "{roto");
    fixture.write("home/.claude/projects/p/a.jsonl", "{\"type\": \"user\"\nbasura\u{0}");
    fixture.write("data/usage.json", "[]");
    let mut harness = fixture.open(1000.0, 700.0, false);
    for folder in ["enorme", "vacia", "rota", "binaria"] {
        let row = harness
            .get_all_by_role(Role::ListItem)
            .find(|row| row.accesskit_node().label().is_some_and(|label| label.contains(folder)));
        row.unwrap_or_else(|| panic!("falta {folder}")).click();
        harness.run_steps(3);
        click(&mut harness, "Editar");
        if harness.query_by_role_and_label(Role::Button, "Volver").is_some() {
            openTab(&mut harness, "Vista previa");
            openTab(&mut harness, "Campos");
            click(&mut harness, "Volver");
        }
    }
    fixture.write("mala.zip", "PK\u{3}\u{4}esto no es un zip");
    CHOSEN_ZIP.set(Some(fixture.path("mala.zip")));
    click(&mut harness, "Importar");
    harness.run_steps(3);
}

/// Sin permiso para guardar: se avisa y se puede seguir usando.
#[test]
fn survivesAnUnwritableDataFolder() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    fs::remove_dir_all(fixture.path("data")).unwrap();
    fixture.write("data", "aquí no cabe una carpeta");
    let mut harness = fixture.open(1000.0, 700.0, false);
    // Sin configuración, el idioma es el del sistema.
    let spanish = Config::default().language == Language::Spanish;
    let label = if spanish { "Marcar como favorita" } else { "Add to favorites" };
    openMenu(&mut harness, "/revisar-textos");
    harness.get_all_by_label_contains(label).last().unwrap().click();
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("\\data:").is_some(), "falta el aviso");
}

#[test]
fn historyComparesAndRestores() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    openEditor(&mut harness, "ortografia");
    openTab(&mut harness, "Historial");
    assert!(harness.query_by_label_contains("Aún no hay copias automáticas").is_some());
    typeInto(&mut harness, Role::MultilineTextInput, "otra cosa");
    click(&mut harness, "Guardar");
    click(&mut harness, "Comparar");
    click(&mut harness, "Restaurar");
    assert_eq!(fixture.read(REVIEW_SKILL), "otra cosa", "falta confirmar");
    harness.get_all_by_role_and_label(Role::Button, "Restaurar").last().unwrap().click();
    harness.run_steps(3);
    assert_eq!(fixture.read(REVIEW_SKILL), original);
}

#[test]
fn savesVersionsAndGoesBackToThem() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Guardar la primera");
    assert!(harness.query_by_label("Aún no has guardado ninguna versión.").is_some());
    typeInto(&mut harness, Role::TextInput, "La buena");
    click(&mut harness, "Guardar versión");
    assert!(harness.query_by_label("v1").is_some() && harness.query_by_label("La buena").is_some());

    typeInto(&mut harness, Role::MultilineTextInput, "otra cosa");
    assert!(harness.query_by_label("Guarda antes tus cambios.").is_some());
    click(&mut harness, "Guardar");
    click(&mut harness, "Guardar versión");
    assert!(harness.query_by_label("v2").is_some());
    // La más reciente va primero.
    click(&mut harness, "Comparar");
    click(&mut harness, "Restaurar");
    click(&mut harness, "Restaurar");
    assert_eq!(fixture.read(REVIEW_SKILL), original);
    assert!(harness.query_by_label("v1").is_some(), "vuelve a la lista de versiones");
    click(&mut harness, "Volver");
    assert!(harness.query_by_label_contains("v2 · ").is_some());
}

#[test]
fn reviewListsProblemsAndJumpsToTheLine() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    openEditor(&mut harness, "ortografia");
    typeInto(&mut harness, Role::MultilineTextInput, "---\ndescription: Ayuda\n---\ngit push\n");
    openTab(&mut harness, "Revisión (2)");
    assert!(harness.query_by_label_contains("muy corta").is_some());
    harness.get_by_label("Línea 4").click();
    harness.run_steps(4);
    assert!(harness.get_by_role(Role::MultilineTextInput).is_focused());
}

#[cfg(windows)]
#[test]
fn proposalAppliesOnlyWhatIsAccepted() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    openEditor(&mut harness, "ortografia");
    askClaude(&mut harness);
    harness.get_all_by_label("Aceptar este cambio").last().unwrap().click();
    harness.run_steps(3);
    click(&mut harness, "Aplicar los marcados");
    assert_eq!(fixture.read(REVIEW_SKILL), original, "no se guarda solo");
    click(&mut harness, "Guardar");
    let expected = original
        .replace("- Respeta los nombres propios y el código.", "- No toques nombres propios ni código.");
    assert_eq!(fixture.read(REVIEW_SKILL), expected);
}

/// Usos de ejemplo de dos skills.
fn writeUsage(fixture: &Fixture, names: [&str; 2]) {
    let time = |day: u8| format!("2026-12-{day}T10:30:00.000Z");
    let mut entries = vec![logs::message("hola", &time(10))];
    for day in 11..19 {
        entries.push(logs::typed(names[0], &time(day), "C:/x"));
        // Los registros más antiguos no llevan los tokens.
        if day > 12 {
            let tokens = [9000 + u64::from(day) * 100, 150_000, 1200];
            entries.push(logs::reply(&format!("m{day}"), names[0], &time(day), tokens));
        }
    }
    for day in 20..23 {
        entries.push(logs::called(&day.to_string(), names[1], &time(day), "C:/x"));
        entries.push(logs::reply(&format!("m{day}"), names[1], &time(day), [3000, 40_000, 500]));
    }
    fixture.write("home/.claude/projects/p/a.jsonl", &logs::lines(&entries));
}

#[test]
fn showsAndSortsByUsage() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Usos");
    assert!(harness.query_by_label_contains("Sin datos: no hay registros").is_some());
    click(&mut harness, "Cerrar");
    writeUsage(&fixture, ["changelog", "revisar-textos"]);
    harness.key_press(Key::F5);
    harness.run_steps(2);
    std::thread::sleep(Duration::from_millis(300));
    harness.run_steps(2);
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Usos");
    assert!(harness.query_by_label_contains("3 usos desde el 10 dic 2026").is_some());
    assert_eq!(harness.get_all_by_label("La usó Claude").count(), 3);
    assert!(harness.query_by_label("130.500").is_some(), "total");
    assert_eq!(harness.get_all_by_label("43,5 k").count(), 3);
    assert!(harness.query_by_label_contains("Medido en").is_none());
    click(&mut harness, "Cerrar");
    assert!(harness.query_by_label("Tokens en total: 130,5 k").is_none(), "es un enlace al desglose");
    assert!(harness.query_by_label("Media por uso: 43,5 k").is_some());
    harness.get_by_role_and_label(Role::ColumnHeader, "Tokens").click();
    harness.run_steps(3);
    assert_eq!(rowNames(&harness)[..2], ["/changelog", "/revisar-textos"]);
    harness.get_all_by_role_and_label(Role::ListItem, "/changelog").next().unwrap().click();
    harness.run_steps(3);
    click(&mut harness, "970,5 k");
    assert!(harness.query_by_label_contains("Medido en 6 de 8 usos").is_some());
}

/// Un proyecto con `CLAUDE.md`, `/init` y memoria, y otro solo con memoria.
fn writeNotes(fixture: &Fixture) {
    for (name, command) in [("tienda-web", "init"), ("blog", "otra")] {
        let root = fixture.path("home/proyectos").join(name);
        let text = root.to_string_lossy().into_owned();
        let folder: String = text.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let folder = format!("home/.claude/projects/{folder}");
        let entries = [logs::typed(command, "2026-12-20T10:30:00.000Z", &text)];
        fixture.write(&format!("{folder}/a.jsonl"), &logs::lines(&entries));
        fixture.write(
            &format!("{folder}/memory/MEMORY.md"),
            &format!("- [Estilo](estilo.md): notas de {name}\n"),
        );
        let note = "---\nname: estilo\ndescription: Cómo escribir los textos\n---\n\nFrases cortas y sin anglicismos.\n";
        fixture.write(&format!("{folder}/memory/estilo.md"), note);
    }
    let instructions = "# CLAUDE.md\n\n## Comandos\n\n- Compilar: `npm run build`\n- Pruebas: `npm test`\n\n## Convenciones\n\nLos componentes van en `src/components`, uno por archivo.\n";
    fixture.write("home/proyectos/tienda-web/CLAUDE.md", instructions);
}

#[test]
fn showsWhatClaudeKnowsOfEachProject() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Memoria de Claude");
    assert!(harness.query_by_label_contains("Ningún proyecto tiene un CLAUDE.md").is_some());
    click(&mut harness, "Cerrar");
    writeNotes(&fixture);
    harness.key_press(Key::F5);
    harness.run_steps(2);
    std::thread::sleep(Duration::from_millis(300));
    harness.run_steps(2);
    click(&mut harness, "Memoria de Claude");
    harness.run_steps(4);
    assert!(harness.query_by_label_contains("npm run build").is_some());
    assert!(harness.query_by_label_contains("Último /init: 20 dic 2026").is_some());
    assert!(harness.query_by_label("blog").is_none(), "no tiene CLAUDE.md");
    harness.get_by_role_and_label(Role::RadioButton, "/memory · MEMORY.md (2)").click();
    harness.run_steps(4);
    assert!(harness.query_by_label_contains("notas de tienda-web").is_some(), "sigue en el mismo");
    click(&mut harness, "blog");
    assert!(harness.query_by_label_contains("notas de blog").is_some());
    click(&mut harness, "estilo.md");
    assert!(harness.query_by_label_contains("Frases cortas").is_some());
}

/// Deja `revisar-textos` antigua y sin usos, y abre la limpieza.
fn openCleanup(fixture: &Fixture, harness: &mut Harness<'static, App>) {
    let file = fixture.path("home/.claude/skills/revisar-textos/SKILL.md");
    let old = std::time::SystemTime::now() - Duration::from_secs(400 * 24 * 60 * 60);
    fs::File::options().write(true).open(file).unwrap().set_modified(old).unwrap();
    click(harness, "Herramientas");
    harness.get_by_label_contains("Limpieza").click();
    harness.run_steps(4);
    std::thread::sleep(Duration::from_millis(300));
    harness.run_steps(4);
}

#[test]
fn cleanupDisablesWhatIsNotUsed() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    writeUsage(&fixture, ["changelog", "git:ramas"]);
    let mut harness = fixture.open(1240.0, 1200.0, false);
    openCleanup(&fixture, &mut harness);
    assert!(harness.query_by_label_contains("Ningún uso desde el").is_some());
    assert!(harness.query_by_label_contains("otra skill tiene la misma clave").is_some());
    click(&mut harness, "Desmarcar todos");
    assert!(harness.query_by_label("Desactivar (0)").is_some());
    harness.get_by_role_and_label(Role::CheckBox, "/revisar-textos · Personal").click();
    harness.run_steps(3);
    assert!(!fixture.path("home/.claude/settings.json").exists(), "falta confirmar");
    click(&mut harness, "Desactivar (1)");
    assert!(harness.query_by_label("1 skill desactivada").is_some());
    let settings: serde_json::Value =
        serde_json::from_str(&fixture.read("home/.claude/settings.json")).unwrap();
    assert_eq!(settings, serde_json::json!({"skillOverrides": {"revisar-textos": "off"}}));
    // Ya desactivada, no vuelve a salir.
    openCleanup(&fixture, &mut harness);
    assert!(harness.query_by_role_and_label(Role::CheckBox, "/revisar-textos · Personal").is_none());
    harness.get_all_by_role_and_label(Role::Button, "Ver en la lista").next().unwrap().click();
    harness.run_steps(3);
    assert!(harness.query_by_role_and_label(Role::Button, "Ver en la lista").is_none());
}

/// Una favorita con etiquetas y otra skill etiquetada del proyecto.
fn markSamples(fixture: &Fixture, [favorite, tagged]: [&str; 2]) {
    let mut config = Config::load(&fixture.path("data"));
    let project = config.projects[0].display().to_string();
    let first = format!("personal|skill|{favorite}");
    config.marks.toggleFavorite(&first);
    config.marks.setTags(&first, ["git".to_owned(), "web".to_owned()].into());
    config.marks.setTags(&format!("project:{project}|skill|{tagged}"), ["web".to_owned()].into());
    config.save(&fixture.path("data")).unwrap();
}

/// `.zip` con todo lo que hay que avisar.
fn writeRiskyZip(fixture: &Fixture) {
    let text = "---\nname: desplegar\ndescription: Publica la web cuando se pide.\nallowed-tools: Bash(npm run *) Read\n---\n\nRama actual: !`git branch --show-current`\n\n1. Ejecuta `scripts/publicar.ps1`.\n";
    let files = [
        (PathBuf::from("SKILL.md"), text.into()),
        ("scripts/publicar.ps1".into(), b"npm run build\n".to_vec()),
        ("hooks/hooks.json".into(), b"{}".to_vec()),
    ];
    let path = fixture.path("desplegar.zip");
    fs::write(&path, skilldeck::core::package::build("desplegar", &files).unwrap()).unwrap();
    CHOSEN_ZIP.set(Some(path));
}

#[test]
fn importShowsRisksBeforeCopying() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    writeRiskyZip(&fixture);
    click(&mut harness, "Importar");
    for warning in ["git branch --show-current", "Es un script", "Bash(npm run *)", "Configura un plugin"] {
        assert!(harness.query_all_by_label_contains(warning).next().is_some(), "{warning}");
    }
    let target = fixture.path("home/.claude/skills/desplegar");
    assert!(!target.exists(), "falta confirmar");
    harness.run_steps(4);
    click(&mut harness, "scripts/publicar.ps1");
    assert!(hasText(&harness, "npm run build\n"));
    click(&mut harness, "Cancelar");
    assert!(!target.exists());
    click(&mut harness, "Importar");
    harness.get_all_by_role_and_label(Role::Button, "Importar").last().unwrap().click();
    harness.run_steps(3);
    assert!(target.join("scripts/publicar.ps1").exists());
    fs::write(fixture.path("desplegar.zip"), "roto").unwrap();
    click(&mut harness, "Importar");
    assert!(harness.query_by_label_contains("no es un .zip válido").is_some());
}

#[test]
fn backsUpFromTheFileMenu() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 800.0, false);
    let path = fixture.path("copia.zip");
    CHOSEN_ZIP.set(Some(path.clone()));
    click(&mut harness, "Archivo");
    harness.get_by_label_contains("Guardar copia de mis skills").click();
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("Copia de seguridad guardada: 5 skills").is_some());
    assert!(path.exists());
}

/// Guarda una copia, pierde todo lo personal y cambia de sitio el proyecto.
fn loseEverythingAfterBackup(fixture: &Fixture) {
    markSamples(fixture, ["changelog", "pruebas-e2e"]);
    let mut harness = fixture.open(1240.0, 800.0, false);
    CHOSEN_ZIP.set(Some(fixture.path("copia.zip")));
    click(&mut harness, "Archivo");
    harness.get_by_label_contains("Guardar copia de mis skills").click();
    harness.run_steps(3);
    drop(harness);
    fs::remove_dir_all(fixture.path("home/.claude")).unwrap();
    fs::rename(fixture.path("home/proyectos/tienda-web"), fixture.path("home/tienda")).unwrap();
    let config = Config { language: Language::Spanish, theme: ThemeChoice::Dark, ..Config::default() };
    config.save(&fixture.path("data")).unwrap();
}

fn openRestore(harness: &mut Harness<'static, App>) {
    click(harness, "Archivo");
    harness.get_by_label_contains("Restaurar copia").click();
    harness.run_steps(4);
}

#[test]
fn restoresABackupWithItsTagsAndProjects() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let marks = {
        loseEverythingAfterBackup(&fixture);
        let mut harness = fixture.open(1240.0, 1200.0, false);
        openRestore(&mut harness);
        assert!(harness.query_by_label_contains("No se encuentra este proyecto").is_some());
        assert!(!fixture.path("home/.claude/skills").exists(), "falta confirmar");
        CHOSEN_FOLDER.set(Some(fixture.path("home/tienda")));
        click(&mut harness, "Elegir carpeta...");
        assert!(harness.query_by_label_contains("No se encuentra este proyecto").is_none());
        click(&mut harness, "Restaurar");
        assert!(harness.query_by_label_contains("Copia restaurada: ").is_some());
        Config::load(&fixture.path("data"))
    };
    assert!(fixture.path("home/.claude/skills/changelog/SKILL.md").exists());
    assert_eq!(marks.projects, [fixture.path("home/tienda")]);
    assert_eq!(marks.theme, ThemeChoice::Light);
    assert!(marks.marks.of("personal|skill|changelog").favorite);

    // Una segunda vez no hay nada que reemplazar.
    let mut harness = fixture.open(1240.0, 1200.0, false);
    openRestore(&mut harness);
    assert!(harness.query_by_label("No está").is_none());
    assert!(harness.query_by_label("Distinta").is_none());
}

#[test]
fn exportsFromTheMenu() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    let path = fixture.path("salida.zip");
    CHOSEN_ZIP.set(Some(path.clone()));
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Exportar...");
    assert!(!path.exists());
    click(&mut harness, "Elegir dónde guardar");
    assert_eq!(skilldeck::core::package::read(&path).unwrap().name, "revisar-textos");
}

const MARKDOWN_SAMPLE: &str = "---\nname: revisar-textos\ndescription: Muestra. Úsala cuando quieras.\n---\n\n# Título\n\nTexto con **negrita**, *cursiva*, `código` y [enlace](https://a.b).\n\n1. Uno que ocupa bastante más de una línea para comprobar que la sangría se mantiene al partir el texto en dos.\n2. Dos\n   - Dentro\n   - [x] Hecho\n\n> Una cita.\n\n```sh\nnpm run e2e\n```\n\n| Campo | Uso |\n|---|---|\n| `name` | Nombre |\n| `model` | Modelo |\n";

/// Capturas en `target/ui` para revisar el aspecto. Necesita tarjeta gráfica:
/// `cargo test --test interface -- --ignored`
#[test]
#[ignore = "genera imágenes"]
fn rendersScreens() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ui");
    fs::create_dir_all(&folder).unwrap();
    let save = |harness: &mut Harness<'static, App>, name: &str| {
        harness.run_steps(12);
        let image = harness.render().unwrap();
        // El banco de pruebas deja un marco de 8 puntos alrededor.
        let (width, height) = (image.width() - 16, image.height() - 16);
        image::imageops::crop_imm(&image, 8, 8, width, height).to_image().save(folder.join(name)).unwrap();
    };
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    fixture.write("home/.claude/settings.json", "{\"skillOverrides\": {\"pruebas-e2e\": \"off\"}}");
    writeUsage(&fixture, ["changelog", "git:ramas"]);
    markSamples(&fixture, ["changelog", "pruebas-e2e"]);
    let mut harness = fixture.open(1240.0, 760.0, true);
    harness.set_render_cursor(false);
    harness.get_by_role_and_label(Role::ListItem, "/git:ramas").hover();
    save(&mut harness, "gallery-es.png");
    openMenu(&mut harness, "/git:ramas");
    harness.get_by_role_and_label(Role::Button, "Mover a...");
    save(&mut harness, "menu.png");
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    harness.get_all_by_role_and_label(Role::ListItem, "/changelog").next().unwrap().click();
    harness.run_steps(3);
    harness.get_all_by_role_and_label(Role::Button, "Nombre repetido").next().unwrap().click();
    save(&mut harness, "conflicts.png");
    click(&mut harness, "Cerrar");
    click(&mut harness, "Añadir skill");
    save(&mut harness, "add.png");
    writeInField(&mut harness, Role::MultilineTextInput, "Contenido", "# Actas\n\nResume las reuniones.\n");
    writeInField(&mut harness, Role::TextInput, "Nombre", "changelog");
    click(&mut harness, "Crear");
    save(&mut harness, "add-replace.png");
    harness.get_by_role_and_label(Role::RadioButton, "Subir un fichero").click();
    save(&mut harness, "add-upload.png");
    click(&mut harness, "Cancelar");
    click(&mut harness, "Ajustes");
    save(&mut harness, "settings.png");
    harness.get_by_role_and_label(Role::RadioButton, "Oscuro").click();
    save(&mut harness, "settings-dark.png");
    harness.get_by_role_and_label(Role::RadioButton, "Claro").click();
    harness.run_steps(3);
    click(&mut harness, "Cerrar");
    openMenu(&mut harness, "/git:ramas");
    click(&mut harness, "Etiquetas...");
    save(&mut harness, "tags.png");
    click(&mut harness, "Cancelar");
    openMenu(&mut harness, "/git:ramas");
    click(&mut harness, "Usos");
    save(&mut harness, "usage.png");
    click(&mut harness, "Cerrar");
    openMenu(&mut harness, "/git:ramas");
    click(&mut harness, "Exportar...");
    save(&mut harness, "export.png");
    click(&mut harness, "Cancelar");
    writeRiskyZip(&fixture);
    click(&mut harness, "Importar");
    // El diálogo se recoloca al abrirse; si no, la pulsación cae fuera de la fila.
    harness.run_steps(4);
    harness.get_by_role_and_label(Role::Button, "scripts/publicar.ps1").scroll_to_me();
    harness.run_steps(12);
    click(&mut harness, "scripts/publicar.ps1");
    assert!(hasText(&harness, "npm run build\n"));
    save(&mut harness, "import.png");
    click(&mut harness, "Cancelar");
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Editar");
    save(&mut harness, "editor.png");

    openTab(&mut harness, "Campos");
    openTab(&mut harness, "Revisión (1)");
    save(&mut harness, "fields.png");
    openTab(&mut harness, "Texto");
    askClaude(&mut harness);
    harness.get_all_by_label("Aceptar este cambio").next().unwrap().click();
    save(&mut harness, "proposal.png");
    click(&mut harness, "Volver");
    typeInto(&mut harness, Role::MultilineTextInput, MARKDOWN_SAMPLE);
    openTab(&mut harness, "Vista previa");
    save(&mut harness, "preview.png");
    click(&mut harness, "Guardar");
    openTab(&mut harness, "Historial");
    save(&mut harness, "history.png");
    openTab(&mut harness, "Versiones");
    typeInto(&mut harness, Role::TextInput, "Con ejemplos");
    click(&mut harness, "Guardar versión");
    save(&mut harness, "versions.png");

    let licenses = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = licenses.open(1240.0, 760.0, true);
    click(&mut harness, "Ayuda");
    harness.get_by_label_contains("Licencias").click();
    harness.run_steps(3);
    save(&mut harness, "licenses.png");

    let unused = Fixture::new(Language::Spanish, ThemeChoice::Light);
    writeUsage(&unused, ["changelog", "git:ramas"]);
    let mut harness = unused.open(1240.0, 760.0, true);
    openCleanup(&unused, &mut harness);
    save(&mut harness, "cleanup.png");
    let mut harness = unused.open(620.0, 480.0, true);
    openCleanup(&unused, &mut harness);
    save(&mut harness, "cleanup-narrow.png");

    let noted = Fixture::new(Language::Spanish, ThemeChoice::Light);
    writeNotes(&noted);
    let mut harness = noted.open(1240.0, 760.0, true);
    click(&mut harness, "Memoria de Claude");
    save(&mut harness, "notes.png");
    harness.get_by_role_and_label(Role::RadioButton, "/memory · MEMORY.md (2)").click();
    harness.run_steps(4);
    click(&mut harness, "estilo.md");
    save(&mut harness, "notes-memory.png");
    let mut harness = noted.open(620.0, 480.0, true);
    click(&mut harness, "Memoria de Claude");
    save(&mut harness, "notes-narrow.png");

    let lost = Fixture::new(Language::Spanish, ThemeChoice::Light);
    loseEverythingAfterBackup(&lost);
    let mut harness = lost.open(1240.0, 760.0, true);
    openRestore(&mut harness);
    save(&mut harness, "restore.png");
    let mut harness = lost.open(620.0, 480.0, true);
    openRestore(&mut harness);
    save(&mut harness, "restore-narrow.png");

    let small = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    writeRiskyZip(&small);
    let mut harness = small.open(620.0, 480.0, true);
    click(&mut harness, "Importar");
    save(&mut harness, "import-narrow.png");
    click(&mut harness, "Cancelar");
    click(&mut harness, "Añadir skill");
    save(&mut harness, "add-narrow.png");
    click(&mut harness, "Cancelar");
    click(&mut harness, "Ajustes");
    save(&mut harness, "settings-narrow.png");
    click(&mut harness, "Cerrar");
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Editar");
    save(&mut harness, "editor-narrow.png");
    click(&mut harness, "Sustituir contenido");
    save(&mut harness, "replace-narrow.png");
    dropFiles(&mut harness, &[small.path("desplegar.zip")]);
    save(&mut harness, "replace-upload-narrow.png");

    let dark = Fixture::new(Language::English, ThemeChoice::Dark);
    save(&mut dark.open(1240.0, 760.0, true), "gallery-dark.png");
    save(&mut dark.open(620.0, 900.0, true), "narrow.png");
    let english = Fixture::with(Language::English, ThemeChoice::Light, demo::ENGLISH);
    writeUsage(&english, ["changelog", "git:branches"]);
    markSamples(&english, ["changelog", "e2e-tests"]);
    let mut harness = english.open(1240.0, 760.0, true);
    harness.set_render_cursor(false);
    harness.get_by_role_and_label(Role::ListItem, "/changelog").hover();
    save(&mut harness, "gallery-en.png");
}

/// Usa la papelera real de Windows y retira después lo que ha dejado.
#[cfg(windows)]
#[test]
#[ignore = "usa la papelera real"]
fn realTrashReceivesTheFolder() {
    let temporary = tempfile::tempdir().unwrap();
    let name = format!("skilldeck-prueba-{}", std::process::id());
    let folder = temporary.path().join(&name);
    fs::create_dir(&folder).unwrap();
    skilldeck::core::workspace::systemTrash(&folder).unwrap();
    assert!(!folder.exists());
    let items: Vec<_> = trash::os_limited::list()
        .unwrap()
        .into_iter()
        .filter(|item| item.name.to_string_lossy() == name)
        .collect();
    assert_eq!(items.len(), 1);
    trash::os_limited::purge_all(items).unwrap();
}

/// Catálogo con un plugin instalado y otro por instalar.
fn writePlugins(fixture: &Fixture) {
    let catalog = fixture.path("catalogo");
    let known = serde_json::json!({"oficial": {"installLocation": catalog}}).to_string();
    fixture.write("home/.claude/plugins/known_marketplaces.json", &known);
    fixture.write(
        "home/.claude/plugins/installed_plugins.json",
        r#"{"plugins": {"formato@oficial": [{"scope": "user"}]}}"#,
    );
    fixture.write(
        "catalogo/.claude-plugin/marketplace.json",
        r#"{"plugins": [{"name": "formato", "description": "x"},
            {"name": "revisor", "description": "Revisa los cambios antes de cada commit."},
            {"name": "traductor", "description": "Traduce los textos de la interfaz."}]}"#,
    );
}

#[test]
fn writesTheInstructionsForClaude() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    typeInto(&mut harness, Role::MultilineTextInput, "# Mis normas\n");
    click(&mut harness, "Añadir bloque");
    click(&mut harness, "Comentarios");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(4);
    let saved = fixture.read("home/.claude/CLAUDE.md");
    assert!(saved.starts_with("# Mis normas\n\n## Comentarios\n\n- En español"), "{saved}");

    // Cambiar de archivo pregunta antes de perder lo escrito.
    typeInto(&mut harness, Role::MultilineTextInput, "a medias");
    click(&mut harness, "CLAUDE.md (sin crear)");
    harness.get_by_label("¿Salir sin guardar?");
    click(&mut harness, "Cancelar");
    assert!(hasText(&harness, "a medias"));
    click(&mut harness, "CLAUDE.md (sin crear)");
    click(&mut harness, "Descartar cambios");
    typeInto(&mut harness, Role::MultilineTextInput, "del proyecto\n");
    // Si aparece otro mientras tanto, pregunta antes de reemplazarlo.
    fixture.write("home/proyectos/tienda-web/CLAUDE.md", "de fuera");
    click(&mut harness, "Guardar");
    assert_eq!(fixture.read("home/proyectos/tienda-web/CLAUDE.md"), "de fuera");
    click(&mut harness, "Reemplazar");
    assert_eq!(fixture.read("home/proyectos/tienda-web/CLAUDE.md"), "del proyecto\n");
    assert_eq!(fixture.read("home/.claude/CLAUDE.md"), saved);
    click(&mut harness, "Volver");
    harness.get_by_role_and_label(Role::ListItem, "/revisar-textos");
}

#[test]
fn editsAndDeletesMemory() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    writeNotes(&fixture);
    let mut harness = fixture.open(1240.0, 900.0, false);
    // Desde el visor se llega al mismo archivo.
    click(&mut harness, "Memoria de Claude");
    harness.run_steps(4);
    harness.get_by_role_and_label(Role::RadioButton, "/memory · MEMORY.md (2)").click();
    harness.run_steps(4);
    click(&mut harness, "estilo.md");
    harness.get_all_by_role_and_label(Role::Button, "Editar").last().unwrap().click();
    harness.run_steps(4);
    let note =
        "---\nname: estilo\ndescription: Cómo escribir los textos\n---\n\nFrases cortas y sin anglicismos.\n";
    assert!(hasText(&harness, note));
    let index = || {
        let folders = fixture.path("home/.claude/projects").read_dir().unwrap().flatten();
        folders
            .map(|folder| fs::read_to_string(folder.path().join("memory/MEMORY.md")).unwrap())
            .collect::<String>()
    };
    let before = index().matches("estilo.md").count();
    click(&mut harness, "Borrar");
    harness.get_by_label("¿Borrar este archivo?");
    click(&mut harness, "Borrar");
    assert_eq!(index().matches("estilo.md").count(), before - 1);
}

#[test]
fn changesClaudeSettingsAndPlugins() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    writePlugins(&fixture);
    fixture.write("home/.claude/settings.json", "{\n  \"hooks\": {}\n}\n");
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    openTab(&mut harness, "Ajustes");
    for label in
        ["Firmar los commits y las pull requests como Claude", "Dejar que Claude guarde notas por su cuenta"]
    {
        harness.get_by_role_and_label(Role::CheckBox, label).click();
        harness.run_steps(4);
    }
    openTab(&mut harness, "Plugins");
    harness.get_by_role_and_label(Role::CheckBox, "formato@oficial").click();
    harness.run_steps(4);
    let settings: serde_json::Value =
        serde_json::from_str(&fixture.read("home/.claude/settings.json")).unwrap();
    assert_eq!(
        settings,
        serde_json::json!({"hooks": {}, "attribution": {"commit": "", "pr": ""},
            "autoMemoryEnabled": false, "enabledPlugins": {"formato@oficial": false}})
    );
    typeInto(&mut harness, Role::TextInput, "commit");
    assert!(harness.query_by_label("traductor@oficial").is_none());
    click(&mut harness, "Instalar");
    assert!(harness.query_by_label_contains("ejecutar programas en tu equipo").is_some());
    click(&mut harness, "Cancelar");
}

#[test]
#[ignore = "genera imágenes"]
fn rendersClaudeScreens() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ui");
    fs::create_dir_all(&folder).unwrap();
    let save = |harness: &mut Harness<'static, App>, name: &str| {
        harness.run_steps(12);
        harness.render().unwrap().save(folder.join(name)).unwrap();
    };
    for (theme, width, height, suffix) in
        [(ThemeChoice::Light, 1240.0, 760.0, ""), (ThemeChoice::Dark, 620.0, 480.0, "-narrow")]
    {
        let fixture = Fixture::new(Language::Spanish, theme);
        writeNotes(&fixture);
        writePlugins(&fixture);
        let mut harness = fixture.open(width, height, true);
        save(&mut harness, &format!("claude-gallery{suffix}.png"));
        click(&mut harness, "Configurar Claude");
        save(&mut harness, &format!("claude-empty{suffix}.png"));
        for block in ["Forma de actuar", "Clases y estructura", "Comentarios"] {
            click(&mut harness, "Añadir bloque");
            if block == "Comentarios" {
                save(&mut harness, &format!("claude-blocks{suffix}.png"));
            }
            click(&mut harness, block);
        }
        save(&mut harness, &format!("claude-text{suffix}.png"));
        click(&mut harness, "Guardar");
        for (tab, name) in [("Memoria", "memory"), ("Plugins", "plugins"), ("Ajustes", "settings")] {
            openTab(&mut harness, tab);
            save(&mut harness, &format!("claude-{name}{suffix}.png"));
        }
    }
}

#[test]
fn createsRulesForSomeFiles() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    // La segunda es la del proyecto.
    click(&mut harness, "+ Nueva regla...");
    harness.run_steps(4);
    writeInField(&mut harness, Role::TextInput, "Nombre", "rust");
    let patterns = "Se usa con estos archivos (uno por línea)";
    writeInField(&mut harness, Role::MultilineTextInput, patterns, "*.rs\nsrc\\**");
    click(&mut harness, "Crear");
    let file = "home/proyectos/tienda-web/.claude/rules/rust.md";
    assert_eq!(fixture.read(file), "---\npaths:\n  - \"*.rs\"\n  - \"src/**\"\n---\n\n# rust\n");
    assert!(harness.query_by_label("Claude solo la lee al trabajar con: *.rs · src/**").is_some());

    // Los archivos se cambian en el editor y no se escriben hasta guardar.
    click(&mut harness, "Archivos...");
    harness.run_steps(4);
    // Escribir un texto vacío no borra lo que hay.
    writeInField(&mut harness, Role::MultilineTextInput, patterns, " ");
    click(&mut harness, "Aplicar");
    assert!(harness.query_by_label("Claude la lee en todas las sesiones.").is_some());
    assert!(fixture.read(file).contains("*.rs"));
    click(&mut harness, "Guardar");
    assert_eq!(fixture.read(file), "# rust\n");
}

#[test]
fn keepsOwnBlocksToUseThemAgain() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    typeInto(&mut harness, Role::MultilineTextInput, "## Mi estilo\n\n- Sin tabuladores.\n");
    harness.get_by_role(Role::MultilineTextInput).focus();
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(2);
    click(&mut harness, "Añadir bloque");
    click(&mut harness, "Crear bloque con la selección...");
    harness.run_steps(4);
    click(&mut harness, "Guardar");
    let saved = Config::load(&fixture.path("data")).blocks;
    assert_eq!((saved[0].title.as_str(), saved[0].text.as_str()), ("Mi estilo", "- Sin tabuladores."));

    // Sirve en otro archivo.
    click(&mut harness, "CLAUDE.md (sin crear)");
    click(&mut harness, "Descartar cambios");
    click(&mut harness, "Añadir bloque");
    click(&mut harness, "Mi estilo");
    click(&mut harness, "Guardar");
    assert_eq!(fixture.read("home/proyectos/tienda-web/CLAUDE.md"), "## Mi estilo\n\n- Sin tabuladores.\n");

    // No se guardan a medias ni con el mismo título.
    click(&mut harness, "Añadir bloque");
    click(&mut harness, "Mis bloques...");
    harness.run_steps(4);
    click(&mut harness, "Bloque nuevo");
    writeInField(&mut harness, Role::TextInput, "Título", "mi estilo");
    writeInField(&mut harness, Role::MultilineTextInput, "Contenido", "otro");
    assert!(harness.query_by_label_contains("necesita un título distinto").is_some());
    click(&mut harness, "Quitar");
    click(&mut harness, "Quitar");
    click(&mut harness, "Guardar");
    assert!(Config::load(&fixture.path("data")).blocks.is_empty());
}

#[test]
#[ignore = "genera imágenes"]
fn rendersRulesAndBlocks() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ui");
    fs::create_dir_all(&folder).unwrap();
    let save = |harness: &mut Harness<'static, App>, name: &str| {
        harness.run_steps(12);
        harness.render().unwrap().save(folder.join(name)).unwrap();
    };
    for (theme, width, height, suffix) in
        [(ThemeChoice::Light, 1240.0, 760.0, ""), (ThemeChoice::Dark, 620.0, 480.0, "-narrow")]
    {
        let fixture = Fixture::new(Language::Spanish, theme);
        let mut harness = fixture.open(width, height, true);
        click(&mut harness, "Configurar Claude");
        // La del proyecto no se ve entera en la ventana estrecha.
        harness.get_all_by_role_and_label(Role::Button, "+ Nueva regla...").next().unwrap().click();
        harness.run_steps(3);
        harness.run_steps(4);
        writeInField(&mut harness, Role::TextInput, "Nombre", "rust");
        let patterns = "Se usa con estos archivos (uno por línea)";
        writeInField(&mut harness, Role::MultilineTextInput, patterns, "*.rs");
        save(&mut harness, &format!("rule-new{suffix}.png"));
        click(&mut harness, "Crear");
        save(&mut harness, &format!("rule-open{suffix}.png"));
        click(&mut harness, "Añadir bloque");
        save(&mut harness, &format!("blocks-menu{suffix}.png"));
        click(&mut harness, "Mis bloques...");
        harness.run_steps(4);
        writeInField(&mut harness, Role::TextInput, "Título", "Mi estilo");
        writeInField(&mut harness, Role::MultilineTextInput, "Contenido", "- Sin tabuladores.");
        save(&mut harness, &format!("blocks{suffix}.png"));
    }
}

#[test]
fn backsUpAndRestoresOwnBlocks() {
    let block = |title: &str, text: &str| OwnBlock { title: title.into(), text: text.into() };
    // Sin ninguna skill también se puede guardar la copia.
    let fixture = Fixture::with(Language::Spanish, ThemeChoice::Light, &[]);
    let data = fixture.path("data");
    let setBlocks = |blocks: Vec<OwnBlock>| Config { blocks, ..Config::load(&data) }.save(&data).unwrap();
    setBlocks(vec![block("Estilo", "- Sin tabuladores."), block("Git", "- En español.")]);
    CHOSEN_ZIP.set(Some(fixture.path("copia.zip")));
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Archivo");
    harness.get_by_label_contains("Guardar copia de mis skills").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("Copia de seguridad guardada").is_some());
    drop(harness);

    let mine = block("Estilo", "- Otro.");
    setBlocks(vec![mine.clone()]);
    let mut harness = fixture.open(1240.0, 900.0, false);
    openRestore(&mut harness);
    let label = "Añadir también mis bloques (2)";
    harness.get_by_role_and_label(Role::CheckBox, label).click();
    harness.run_steps(3);
    click(&mut harness, "Restaurar");
    assert_eq!(Config::load(&data).blocks, std::slice::from_ref(&mine), "sin marcar no se añaden");
    openRestore(&mut harness);
    click(&mut harness, "Restaurar");
    let expected = [mine, block("Estilo (2)", "- Sin tabuladores."), block("Git", "- En español.")];
    assert_eq!(Config::load(&data).blocks, expected);
}

/// El nombre accesible de una opción lleva también su atajo.
fn chooseMenu(harness: &mut Harness<'static, App>, menu: &str, item: &str) {
    click(harness, menu);
    harness.get_by_label_contains(item).click();
    harness.run_steps(4);
}

/// Repite `check` hasta que se cumpla, dejando avanzar a los otros hilos.
fn waitFor(harness: &mut Harness<'static, App>, check: impl Fn(&Harness<'static, App>) -> bool) {
    let started = Instant::now();
    while !check(harness) {
        assert!(started.elapsed() < Duration::from_secs(20), "no llega la respuesta");
        std::thread::sleep(Duration::from_millis(20));
        harness.run_steps(2);
    }
    // El diálogo cambia de tamaño y se vuelve a centrar.
    harness.run_steps(4);
}

#[test]
fn createsReviewsAndDeletesAgents() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    openTab(&mut harness, "Subagentes");
    assert!(harness.query_by_label_contains("No tienes ningún subagente").is_some());
    // La última es la del proyecto.
    click(&mut harness, "+ Nuevo subagente...");
    harness.run_steps(4);
    writeInField(&mut harness, Role::TextInput, "Nombre", "revisor");
    writeInField(&mut harness, Role::MultilineTextInput, "Descripción", "Revisa: el código");
    harness
        .get_by_role_and_label(
            Role::CheckBox,
            "Solo puede leer y buscar, no cambiar archivos ni ejecutar órdenes",
        )
        .click();
    harness.run_steps(3);
    click(&mut harness, "Crear");
    let file = "home/proyectos/tienda-web/.claude/agents/revisor.md";
    let created = fixture.read(file);
    let header = "---\nname: revisor\ndescription: \"Revisa: el código\"\ntools: Read, Grep, Glob\n---\n\n";
    assert!(created.starts_with(header), "{created}");
    assert!(hasText(&harness, &created));

    // Avisa mientras se escribe, antes de guardar.
    typeInto(&mut harness, Role::MultilineTextInput, "# Sin cabecera");
    assert!(harness.query_by_label_contains("Falta el campo name").is_some());
    typeInto(&mut harness, Role::MultilineTextInput, "---\nname: otro\ndescription: x\n---\nHaz algo.\n");
    assert!(harness.query_by_label_contains("Falta el campo name").is_none());
    click(&mut harness, "Guardar");
    assert!(fixture.read(file).contains("name: otro"));

    // Otro archivo del mismo sitio con ese nombre.
    fixture.write(
        "home/proyectos/tienda-web/.claude/agents/sub/copia.md",
        "---\nname: otro\ndescription: y\n---\nx\n",
    );
    openTab(&mut harness, "Permisos");
    click(&mut harness, "Volver");
    click(&mut harness, "Configurar Claude");
    openTab(&mut harness, "Subagentes");
    assert!(harness.query_by_label_contains("Tiene el mismo nombre que").is_some());
    click(&mut harness, "Borrar");
    click(&mut harness, "Borrar");
    assert!(!fixture.path(file).exists());
}

#[test]
fn changesPermissionRules() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let original = "{\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls *)\",\n      \"Bash(python *)\"\n    ]\n  }\n}\n";
    fixture.write("home/.claude/settings.json", original);
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    openTab(&mut harness, "Permisos");
    assert!(harness.query_by_label_contains("con python se puede ejecutar cualquier cosa").is_some());
    harness.get_by_role_and_label(Role::CheckBox, "Ver solo las que tienen avisos").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("Bash(ls *)").is_none());
    // Solo queda a la vista la peligrosa.
    click(&mut harness, "Quitar");
    let after = original.replace(",\n      \"Bash(python *)\"", "");
    assert_eq!(fixture.read("home/.claude/settings.json"), after);

    // El último botón es el de los ajustes locales del proyecto.
    click(&mut harness, "Añadir regla...");
    harness.run_steps(4);
    harness.get_by_role_and_label(Role::RadioButton, "Bloquear").click();
    harness.run_steps(3);
    writeInField(&mut harness, Role::TextInput, "Regla", "Write(src/**)");
    assert!(harness.query_by_label_contains("usa Edit(ruta)").is_some());
    click(&mut harness, "Añadir");
    let local = "home/proyectos/tienda-web/.claude/settings.local.json";
    assert!(!fixture.path(local).exists(), "una regla que no sirve no se guarda");
    writeInField(&mut harness, Role::TextInput, "Regla", "Bash(git push *)");
    click(&mut harness, "Añadir");
    let saved: serde_json::Value = serde_json::from_str(&fixture.read(local)).unwrap();
    assert_eq!(saved, serde_json::json!({"permissions": {"deny": ["Bash(git push *)"]}}));
}

#[test]
fn showsWhatEachSessionReads() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    fixture.write("home/.claude/CLAUDE.md", &"a".repeat(700));
    let mut harness = fixture.open(1240.0, 900.0, false);
    click(&mut harness, "Configurar Claude");
    openTab(&mut harness, "Contexto");
    assert!(harness.query_by_label("Instrucciones · 200").is_some());
    assert!(harness.query_by_label("/pruebas-e2e").is_none());
    openTab(&mut harness, "tienda-web");
    assert!(harness.query_by_label("/pruebas-e2e").is_some());
    // Lleva a la skill o al archivo.
    click(&mut harness, "/pruebas-e2e");
    harness.run_steps(3);
    harness.get_by_role_and_label(Role::ListItem, "/pruebas-e2e");
    click(&mut harness, "Configurar Claude");
    openTab(&mut harness, "Contexto");
    click(&mut harness, "~/.claude/CLAUDE.md");
    assert!(hasText(&harness, &"a".repeat(700)));
}

#[test]
fn triesWhichSkillIsTriggered() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let folder = fixture.path("claude-de-prueba");
    fs::create_dir_all(&folder).unwrap();
    let choice = r#"{"skill": "changelog", "reason": "Habla de versiones.", "others": ["revisar-textos"]}"#;
    OTHER_CLAUDE.set(Some(fake_claude::saying(&folder, choice)));
    let mut harness = fixture.open(1240.0, 900.0, false);
    chooseMenu(&mut harness, "Herramientas", "Probar qué skill se activa...");
    writeInField(&mut harness, Role::MultilineTextInput, "Petición", "Prepara la versión");
    click(&mut harness, "Probar");
    waitFor(&mut harness, |harness| harness.query_by_label("Usaría /changelog").is_some());
    assert!(harness.query_by_label("También encajan: /revisar-textos").is_some());
    let received = fs::read_to_string(folder.join("received.txt")).unwrap();
    assert!(received.contains("Prepara la versión") && received.contains("revisar-textos"));
    assert!(!received.contains("pruebas-e2e"), "es de un proyecto que no se ha elegido");
    click(&mut harness, "Ver en la lista");
    assert!(harness.query_by_label("Usaría /changelog").is_none());
    assert!(rowNames(&harness).contains(&"/changelog".to_owned()));
}

#[test]
fn installsUpdatesAndRetriesFailures() {
    let _turn = UPDATE_TESTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    EDITION.set(Some(Edition::Portable));
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    *LATEST_VERSION.lock().unwrap() = Ok("998.0.0".into());
    chooseMenu(&mut harness, "Ayuda", "Buscar actualizaciones...");
    waitFor(&mut harness, |harness| harness.query_by_label("Actualizar ahora").is_some());
    click(&mut harness, "Actualizar ahora");
    waitFor(&mut harness, |harness| {
        harness.query_by_label_contains("no coincide con la publicada").is_some()
    });
    assert!(harness.query_by_label("Actualizar ahora").is_some(), "se puede reintentar");
    assert!(INSTALLED.with_borrow(Option::is_none));
    click(&mut harness, "Cancelar");

    *LATEST_VERSION.lock().unwrap() = Ok("999.0.0".into());
    chooseMenu(&mut harness, "Ayuda", "Buscar actualizaciones...");
    waitFor(&mut harness, |harness| harness.query_by_label("Actualizar ahora").is_some());
    harness.get_by_role_and_label(Role::Button, "Actualizar ahora").click();
    let started = Instant::now();
    let mut closed = false;
    while !closed {
        assert!(started.elapsed() < Duration::from_secs(20), "no se cierra");
        std::thread::sleep(Duration::from_millis(20));
        harness.step();
        let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
        closed = commands.contains(&ViewportCommand::Close);
    }
    let installed = INSTALLED.with_borrow(Clone::clone);
    assert_eq!(installed, Some((Edition::Portable, fixture.path("data/updates/nueva.exe"))));
}

#[test]
fn checksForUpdatesOnStartIfEnabled() {
    let _turn = UPDATE_TESTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *LATEST_VERSION.lock().unwrap() = Ok("999.0.0".into());
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    assert!(harness.query_by_label_contains("Hay una versión nueva").is_none(), "desactivado de serie");
    click(&mut harness, "Ajustes");
    // El diálogo tiene que terminar de colocarse.
    harness.run_steps(8);
    harness.get_by_label("Buscar al abrir SkillDeck").click();
    harness.run_steps(3);
    assert!(Config::load(&fixture.path("data")).checkUpdates);

    let mut harness = fixture.open(1240.0, 900.0, false);
    waitFor(&mut harness, |harness| harness.query_by_label_contains("Hay una versión nueva").is_some());
    *LATEST_VERSION.lock().unwrap() = Err(UpdateError::Failed("sin red".into()));
    let mut harness = fixture.open(1240.0, 900.0, false);
    std::thread::sleep(Duration::from_millis(100));
    harness.run_steps(4);
    assert!(harness.query_by_label_contains("sin red").is_none(), "al abrir no molesta con errores");
}

#[test]
fn checksForUpdatesOnlyWhenAsked() {
    let _turn = UPDATE_TESTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Light);
    let mut harness = fixture.open(1240.0, 900.0, false);
    let current = env!("CARGO_PKG_VERSION");
    for (answer, expected, button) in [
        (Ok("999.0.0".to_owned()), "Hay una versión nueva: 999.0.0", "Ir a la descarga"),
        (Ok(current.to_owned()), "Tienes la última versión", "Cerrar"),
        (Err(UpdateError::Failed("sin red".into())), "sin red", "Cerrar"),
    ] {
        *LATEST_VERSION.lock().unwrap() = answer;
        chooseMenu(&mut harness, "Ayuda", "Buscar actualizaciones...");
        waitFor(&mut harness, |harness| harness.query_by_label_contains(expected).is_some());
        click(&mut harness, button);
        assert!(harness.query_by_label_contains(expected).is_none());
    }
}

#[test]
#[ignore = "genera imágenes"]
fn rendersNewTools() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ui");
    fs::create_dir_all(&folder).unwrap();
    let save = |harness: &mut Harness<'static, App>, name: &str| {
        harness.run_steps(12);
        harness.render().unwrap().save(folder.join(name)).unwrap();
    };
    for (theme, width, height, suffix) in
        [(ThemeChoice::Light, 1240.0, 760.0, ""), (ThemeChoice::Dark, 620.0, 480.0, "-narrow")]
    {
        let fixture = Fixture::new(Language::Spanish, theme);
        fixture.write("home/.claude/CLAUDE.md", &"- Una norma.\n".repeat(60));
        fixture.write(
            "home/.claude/agents/revisor.md",
            "---\nname: revisor\ndescription: Revisa los cambios antes de cada commit.\ncolor: negro\n---\n\nMira el diff.\n",
        );
        fixture.write(
            "home/.claude/settings.json",
            r#"{"permissions": {"deny": ["Read(.env)"], "ask": ["Bash(git push *)"], "allow": ["Bash(npm test *)", "Bash(python *)", "Write(src/**)"]}}"#,
        );
        let choice = r#"{"skill": "changelog", "reason": "La petición habla de preparar una versión.", "others": ["revisar-textos"]}"#;
        let claude = fixture.path("claude-de-prueba");
        fs::create_dir_all(&claude).unwrap();
        OTHER_CLAUDE.set(Some(fake_claude::saying(&claude, choice)));
        let mut harness = fixture.open(width, height, true);
        click(&mut harness, "Configurar Claude");
        for (tab, name) in [("Subagentes", "agents"), ("Permisos", "permissions"), ("Contexto", "cost")] {
            openTab(&mut harness, tab);
            save(&mut harness, &format!("tool-{name}{suffix}.png"));
        }
        openTab(&mut harness, "Permisos");
        harness.get_all_by_role_and_label(Role::Button, "Añadir regla...").next().unwrap().click();
        harness.run_steps(4);
        writeInField(&mut harness, Role::TextInput, "Regla", "Bash(git *)");
        save(&mut harness, &format!("tool-rule{suffix}.png"));
        click(&mut harness, "Cancelar");
        openTab(&mut harness, "Subagentes");
        harness.get_all_by_role_and_label(Role::Button, "+ Nuevo subagente...").next().unwrap().click();
        harness.run_steps(4);
        save(&mut harness, &format!("tool-agent-new{suffix}.png"));
        click(&mut harness, "Cancelar");
        click(&mut harness, "Volver");
        chooseMenu(&mut harness, "Herramientas", "Probar qué skill se activa...");
        writeInField(&mut harness, Role::MultilineTextInput, "Petición", "Prepara la versión");
        click(&mut harness, "Probar");
        waitFor(&mut harness, |harness| harness.query_by_label("Usaría /changelog").is_some());
        save(&mut harness, &format!("tool-trial{suffix}.png"));
        click(&mut harness, "Cancelar");
        EDITION.set(Some(Edition::Installed));
        *LATEST_VERSION.lock().unwrap() = Ok("999.0.0".into());
        chooseMenu(&mut harness, "Ayuda", "Buscar actualizaciones...");
        waitFor(&mut harness, |harness| harness.query_by_label("Actualizar ahora").is_some());
        save(&mut harness, &format!("tool-update{suffix}.png"));
        click(&mut harness, "Cancelar");
        chooseMenu(&mut harness, "Herramientas", "Ajustes...");
        save(&mut harness, &format!("tool-app-settings{suffix}.png"));
    }
}
