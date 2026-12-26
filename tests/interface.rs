// La interfaz real, sin ventana, sobre carpetas temporales.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use eframe::egui::{DroppedFile, Key, Modifiers, accesskit::Role, vec2};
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
}

fn chosenZip() -> Option<PathBuf> {
    CHOSEN_ZIP.with_borrow(Clone::clone)
}

const FAKE_SYSTEM: System = System {
    trash: fakeTrash,
    openFolder: |_| Ok(()),
    pickFolder: || None,
    pickSkill: chosenZip,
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
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(3);
}

fn openMenu(harness: &mut Harness<'static, App>, command: &str) {
    click(harness, &format!("Más acciones: {command}"));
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
    // La tarjeta aparece sin reiniciar, aunque el filtro anterior la ocultara.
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

fn cardNames(harness: &Harness<'static, App>) -> Vec<String> {
    harness.get_all_by_role(Role::ListItem).filter_map(|card| card.accesskit_node().label()).collect()
}

#[test]
fn tagsAndFavoritesStayOutOfTheSkills() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    assert_ne!(cardNames(&harness)[0], "/revisar-textos");
    harness.get_by_role_and_label(Role::CheckBox, "Favorita: /revisar-textos").click();
    harness.run_steps(3);
    assert_eq!(cardNames(&harness)[0], "/revisar-textos");

    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Etiquetas...");
    writeInField(&mut harness, Role::TextInput, "Etiqueta nueva", "textos, casa");
    click(&mut harness, "Guardar");
    harness.get_by_role_and_label(Role::RadioButton, "casa").click();
    harness.run_steps(3);
    assert_eq!(cardNames(&harness), ["/revisar-textos"]);

    // Siguen ahí al volver a abrir el programa y tras cambiar el nombre.
    drop(harness);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    openMenu(&mut harness, "/revisar-textos");
    click(&mut harness, "Cambiar nombre");
    harness.get_all_by_role(Role::TextInput).last().unwrap().type_text("-ya");
    harness.run_steps(3);
    click(&mut harness, "Cambiar nombre");
    assert_eq!(cardNames(&harness)[0], "/revisar-textos-ya");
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
fn searchIgnoresAccentsAndFilters() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let mut harness = fixture.open(1240.0, 2000.0, false);
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 5);
    typeInto(&mut harness, Role::TextInput, "ortografia");
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 1);
    harness.get_by_role_and_label(Role::ListItem, "/revisar-textos");
    typeInto(&mut harness, Role::TextInput, "nada parecido");
    click(&mut harness, "Quitar filtros");
    harness.get_by_role_and_label(Role::RadioButton, "Comandos").click();
    harness.run_steps(3);
    harness.get_by_role_and_label(Role::ListItem, "/git:ramas");
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 1);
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
fn historyComparesAndRestores() {
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    let original = fixture.read(REVIEW_SKILL);
    let mut harness = fixture.open(1240.0, 1400.0, false);
    openEditor(&mut harness, "ortografia");
    openTab(&mut harness, "Historial");
    assert!(harness.query_by_label_contains("Aún no hay versiones").is_some());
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

/// Usos de ejemplo de dos skills de la galería.
fn writeUsage(fixture: &Fixture, names: [&str; 2]) {
    let time = |day: u8| format!("2026-12-{day}T10:30:00.000Z");
    let mut entries = vec![logs::message("hola", &time(10))];
    entries.extend((11..19).map(|day| logs::typed(names[0], &time(day), "C:/x")));
    entries.extend((20..23).map(|day| logs::called(&day.to_string(), names[1], &time(day), "C:/x")));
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
    let fixture = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    fixture.write("home/.claude/settings.json", "{\"skillOverrides\": {\"pruebas-e2e\": \"off\"}}");
    writeUsage(&fixture, ["changelog", "git:ramas"]);
    markSamples(&fixture, ["changelog", "pruebas-e2e"]);
    let mut harness = fixture.open(1240.0, 1146.0, true);
    harness.set_render_cursor(false);
    harness.get_by_role_and_label(Role::ListItem, "/git:ramas").hover();
    save(&mut harness, "gallery-es.png");
    openMenu(&mut harness, "/git:ramas");
    harness.get_by_role_and_label(Role::Button, "Mover a...");
    save(&mut harness, "menu.png");
    harness.key_press(Key::Escape);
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

    let small = Fixture::new(Language::Spanish, ThemeChoice::Dark);
    writeRiskyZip(&small);
    let mut harness = small.open(620.0, 480.0, true);
    click(&mut harness, "Importar");
    save(&mut harness, "import-narrow.png");
    click(&mut harness, "Cancelar");
    click(&mut harness, "Añadir skill");
    save(&mut harness, "add-narrow.png");

    let light = Fixture::new(Language::English, ThemeChoice::Light);
    save(&mut light.open(1240.0, 1146.0, true), "gallery-light.png");
    save(&mut light.open(620.0, 900.0, true), "narrow.png");
    let english = Fixture::with(Language::English, ThemeChoice::Dark, demo::ENGLISH);
    writeUsage(&english, ["changelog", "git:branches"]);
    markSamples(&english, ["changelog", "e2e-tests"]);
    let mut harness = english.open(1240.0, 1146.0, true);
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
