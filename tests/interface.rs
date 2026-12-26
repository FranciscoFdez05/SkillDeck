// La interfaz real, sin ventana, sobre carpetas temporales.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use eframe::egui::{
    DroppedFile, Key, MissingGlyphPolicy, Modifiers, RawInput, ViewportCommand, ViewportEvent, ViewportId,
    accesskit::Role, vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use skilldeck::core::storage::config::{Config, Language, ThemeChoice};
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
    static CHOSEN_FOLDER: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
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
    findClaude: fakeClaude,
};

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
                    SkillDeckApp::new(ui.ctx(), paths, FAKE_SYSTEM)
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
        harness.run_steps(2);
        std::thread::sleep(Duration::from_millis(100));
        harness.run_steps(2);
        assert!(harness.query_by_label_contains(expected).is_some(), "falta «{expected}»");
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
