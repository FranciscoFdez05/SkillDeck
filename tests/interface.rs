// La interfaz real, sin ventana, sobre carpetas temporales.
#![allow(non_snake_case)]

use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{Key, Modifiers, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use skilldeck::core::config::{Config, Language, ThemeChoice};
use skilldeck::ui::app::{Paths, SkillDeckApp, System};
use tempfile::TempDir;

type App = Option<SkillDeckApp>;

fn fakeTrash(path: &Path) -> Result<(), String> {
    if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }.map_err(|e| e.to_string())
}

const FAKE_SYSTEM: System = System { trash: fakeTrash, openFolder: |_| Ok(()), pickFolder: || None };

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new(language: Language, theme: ThemeChoice) -> Self {
        Self::with(language, theme, DEMO)
    }

    fn with(language: Language, theme: ThemeChoice, demo: &[(&str, &str)]) -> Self {
        let fixture = Self { root: tempfile::tempdir().unwrap() };
        let project = fixture.path("home/proyectos/tienda-web");
        fs::create_dir_all(&project).unwrap();
        let config = Config { language, theme, projects: vec![project], ..Config::default() };
        config.save(&fixture.path("data")).unwrap();
        for (path, text) in demo {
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
                    let paths =
                        Paths { claudeDir: claudeDir.clone(), dataDir: dataDir.clone(), home: Some(home.clone()) };
                    SkillDeckApp::new(ui.ctx(), paths, FAKE_SYSTEM)
                });
                app.draw(ui);
            },
            None,
        );
        harness.run_steps(4);
        harness
    }
}

const DEMO: &[(&str, &str)] = &[
    (
        "home/.claude/skills/changelog/SKILL.md",
        "---\nname: changelog\ndescription: Redacta el registro de cambios a partir de los commits desde la última etiqueta. Úsala antes de publicar una versión.\nargument-hint: \"[X.Y.Z]\"\n---\n\n# Registro de cambios\n\n1. Busca la última etiqueta con `git describe --tags`.\n2. Agrupa los commits: novedades, mejoras y correcciones.\n3. Escribe en `CHANGELOG.md`, con lo más reciente arriba.\n\nNo inventes cambios que no estén en los commits.\n",
    ),
    (
        "home/.claude/skills/revisar-textos/SKILL.md",
        "---\nname: revisar-textos\ndescription: Corrige ortografía y claridad en documentos en español sin cambiar el tono del autor.\nallowed-tools: Read Edit\n---\n\n# Revisar textos\n\n- Señala las dudas en lugar de adivinar.\n- Respeta los nombres propios y el código.\n",
    ),
    (
        "home/proyectos/tienda-web/.claude/skills/changelog/SKILL.md",
        "---\nname: changelog\ndescription: Registro de cambios propio de la tienda, con enlaces a cada incidencia.\n---\n\n# Cambios de la tienda\n\nUsa el formato de `docs/cambios.md`.\n",
    ),
    (
        "home/proyectos/tienda-web/.claude/skills/pruebas-e2e/SKILL.md",
        "---\nname: pruebas-e2e\ndescription: Ejecuta las pruebas de extremo a extremo y resume los fallos con su captura.\n---\n\n# Pruebas\n\nEjecuta `npm run e2e`.\n",
    ),
    ("home/.claude/commands/git/ramas.md", "Lista las ramas ya fusionadas y propone cuáles borrar.\n"),
];

const DEMO_ENGLISH: &[(&str, &str)] = &[
    (
        "home/.claude/skills/changelog/SKILL.md",
        "---\nname: changelog\ndescription: Writes the changelog from the commits since the last tag. Use it before publishing a version.\nargument-hint: \"[X.Y.Z]\"\n---\n\n# Changelog\n\n1. Find the last tag with `git describe --tags`.\n2. Group the commits: new, improved and fixed.\n3. Write to `CHANGELOG.md`, newest first.\n",
    ),
    (
        "home/.claude/skills/proofread/SKILL.md",
        "---\nname: proofread\ndescription: Fixes spelling and clarity in documents without changing the author's tone.\nallowed-tools: Read Edit\n---\n\n# Proofread\n\n- Point out doubts instead of guessing.\n- Leave names and code untouched.\n",
    ),
    (
        "home/proyectos/tienda-web/.claude/skills/e2e-tests/SKILL.md",
        "---\nname: e2e-tests\ndescription: Runs the end-to-end tests and sums up the failures with their screenshots.\n---\n\n# Tests\n\nRun `npm run e2e`.\n",
    ),
    ("home/.claude/commands/git/branches.md", "List merged branches and suggest which ones to delete.\n"),
];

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
    click(&mut harness, "Nueva skill");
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
    click(&mut harness, "Nueva skill");
    save(&mut harness, "new.png");
    click(&mut harness, "Cancelar");
    click(&mut harness, "Ajustes");
    save(&mut harness, "settings.png");
    click(&mut harness, "Cerrar");
    typeInto(&mut harness, Role::TextInput, "ortografia");
    click(&mut harness, "Editar");
    save(&mut harness, "editor.png");

    let light = Fixture::new(Language::English, ThemeChoice::Light);
    save(&mut light.open(1240.0, 1146.0, true), "gallery-light.png");
    save(&mut light.open(620.0, 900.0, true), "narrow.png");
    let english = Fixture::with(Language::English, ThemeChoice::Dark, DEMO_ENGLISH);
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
    skilldeck::core::ops::systemTrash(&folder).unwrap();
    assert!(!folder.exists());
    let items: Vec<_> =
        trash::os_limited::list().unwrap().into_iter().filter(|item| item.name.to_string_lossy() == name).collect();
    assert_eq!(items.len(), 1);
    trash::os_limited::purge_all(items).unwrap();
}
