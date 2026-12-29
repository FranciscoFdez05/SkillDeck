// Pruebas de gestión sobre carpetas temporales: nunca tocan `~/.claude`.

use std::fs;
use std::path::{Path, PathBuf};

use skilldeck::core::claude::discovery::{Locations, Scan, scan};
use skilldeck::core::error::CoreError;
use skilldeck::core::package;
use skilldeck::core::skill::precedence::{Outcome, Rule, findConflicts};
use skilldeck::core::skill::templates::Template;
use skilldeck::core::skill::{Kind, Origin, Skill};
use skilldeck::core::storage::backup;
use skilldeck::core::storage::config::{Config, Language, ThemeChoice};
use skilldeck::core::workspace::{ItemState, Level, Workspace, readBackup, versionText};
use tempfile::TempDir;

/// Papelera falsa: aparta el elemento a una carpeta hermana.
fn fakeTrash(path: &Path) -> Result<(), String> {
    let bin = path.parent().unwrap().parent().unwrap().join("papelera");
    fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    fs::rename(path, bin.join(path.file_name().unwrap())).map_err(|e| e.to_string())
}

struct Fixture {
    root: TempDir,
    workspace: Workspace,
    project: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let workspace = Workspace {
            claudeDir: root.path().join("home/.claude"),
            dataDir: root.path().join("data"),
            trash: fakeTrash,
        };
        let project = root.path().join("proyecto");
        fs::create_dir_all(&project).unwrap();
        fs::create_dir_all(&workspace.claudeDir).unwrap();
        Self { root, workspace, project }
    }

    fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.root.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn scan(&self) -> Scan {
        scan(&Locations { claudeDir: self.workspace.claudeDir.clone(), projects: vec![self.project.clone()] })
    }

    fn find(&self, key: &str) -> Skill {
        let found = self.scan().skills.into_iter().find(|skill| skill.key == key);
        found.unwrap_or_else(|| panic!("no aparece {key}"))
    }

    fn backups(&self, source: &Path) -> usize {
        fs::read_dir(backup::folderFor(&self.workspace.dataDir, source)).map_or(0, Iterator::count)
    }

    fn projectLevel(&self) -> Level {
        Level::Project(self.project.clone())
    }
}

#[test]
fn findsEveryOrigin() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/uno/SKILL.md", "---\nname: alias\ndescription: Hola\n---\nCuerpo\n");
    fixture.write("home/.claude/skills/vacia/otro.txt", "sin SKILL.md");
    fixture.write("home/.claude/commands/sub/viejo.md", "Primera linea\nSegunda\n");
    fixture.write("proyecto/.claude/skills/dos/SKILL.md", "---\ndescription: x\n---\n");
    fixture.write("home/.claude/skills/synced/cuenta/pdf/SKILL.md", "---\nname: pdf\n---\nTexto\n");
    let plugin = fixture.root.path().join("home/.claude/plugins/cache/m/plug/1.0");
    fixture.write("home/.claude/plugins/cache/m/plug/1.0/.claude-plugin/plugin.json", "{\"name\":\"plug\"}");
    fixture.write("home/.claude/plugins/cache/m/plug/1.0/skills/rev/SKILL.md", "---\nname: fancy\n---\n");
    fixture.write(
        "home/.claude/plugins/installed_plugins.json",
        &serde_json::json!({"version": 2, "plugins": {"plug@m": [{"installPath": plugin}]}}).to_string(),
    );
    fixture.write("home/.claude/settings.json", "{\"enabledPlugins\":{\"plug@m\":false}}");

    let result = fixture.scan();
    assert!(result.warnings.is_empty());
    let commands: Vec<&str> = result.skills.iter().map(|skill| skill.command.as_str()).collect();
    assert_eq!(commands, ["/alias", "/sub:viejo", "/dos", "/anthropic-skills:pdf", "/plug:fancy"]);
    let old = &result.skills[1];
    assert_eq!((old.kind, old.description.as_str()), (Kind::Command, "Primera linea"));
    assert_eq!(result.skills[4].origin, Origin::Plugin("plug".into()));
    assert!(!result.skills[4].enabled);
    assert!(result.skills[3].isReadOnly() && result.skills[4].isReadOnly());
}

#[test]
fn explainsRepeatedNames() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/a/SKILL.md", "x");
    fixture.write("proyecto/.claude/skills/a/SKILL.md", "x");
    fixture.write("proyecto/.claude/commands/a.md", "x");
    fixture.write("proyecto/.claude/skills/sola/SKILL.md", "x");
    let skills = fixture.scan().skills;
    let conflicts = findConflicts(&skills);
    assert!(conflicts[0].iter().all(|c| c.outcome == Outcome::Wins));
    assert_eq!(conflicts[0].len(), 2);
    let project = skills
        .iter()
        .position(|s| s.origin != Origin::Personal && s.key == "a" && s.kind == Kind::Skill)
        .unwrap();
    let rules: Vec<_> = conflicts[project].iter().map(|c| (c.outcome, c.rule)).collect();
    assert_eq!(rules, [(Outcome::Loses, Rule::PersonalOverProject), (Outcome::Wins, Rule::SkillOverCommand)]);
    let alone = skills.iter().position(|s| s.key == "sola").unwrap();
    assert!(conflicts[alone].is_empty());
}

#[test]
fn createsValidSkillsAndNeverOverwrites() {
    let fixture = Fixture::new();
    let text = Template::Blank.text(Language::Spanish, "nueva", "Resume: esto \"bien\"");
    fixture.workspace.create(&Level::Personal, "nueva", &text, false).unwrap();
    let skill = fixture.find("nueva");
    assert_eq!(skill.description, "Resume: esto \"bien\"");
    assert!(!skill.invalidFrontmatter);
    let again = fixture.workspace.create(&Level::Personal, "nueva", "otra", false);
    assert!(matches!(again, Err(CoreError::AlreadyExists(_))));
    for bad in ["../fuera", "a/b", "C:\\x", "con"] {
        assert!(fixture.workspace.create(&Level::Personal, bad, "x", false).is_err());
    }
    assert_eq!(fs::read_to_string(&skill.file).unwrap(), text);
}

#[test]
fn savesWithBackupAndDetectsOutsideChanges() {
    let fixture = Fixture::new();
    let original = "---\r\nname: a\r\nraro:   [1,2]\r\n---\r\nHola\r\n";
    let path = fixture.write("home/.claude/skills/a/SKILL.md", original);
    let skill = fixture.find("a");
    let edited = original.replace("\r\n", "\n").replace("Hola", "Adios");
    let written = fixture.workspace.saveText(&skill, original, &edited, false).unwrap();
    assert_eq!(written, original.replace("Hola", "Adios"));
    assert_eq!(fs::read_to_string(&path).unwrap(), written);
    assert_eq!(fixture.backups(&skill.folder), 1);
    // Guardar sin cambios no crea copias.
    fixture.workspace.saveText(&skill, &written, &edited, false).unwrap();
    assert_eq!(fixture.backups(&skill.folder), 1);

    fs::write(&path, "cambio externo").unwrap();
    let conflict = fixture.workspace.saveText(&skill, &written, "mio", false);
    assert!(matches!(conflict, Err(CoreError::ChangedOnDisk)));
    assert_eq!(fs::read_to_string(&path).unwrap(), "cambio externo");
    fixture.workspace.saveText(&skill, &written, "mio", true).unwrap();
    assert_eq!(fixture.backups(&skill.folder), 2);
}

#[test]
fn duplicatesAndRenames() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/a/SKILL.md", "---\nname: a\nx: 1\n---\n");
    fixture.write("home/.claude/skills/a/scripts/run.sh", "echo");
    fixture.workspace.duplicate(&fixture.find("a"), "b").unwrap();
    let copy = fixture.find("b");
    assert_eq!(copy.command, "/b");
    assert!(copy.folder.join("scripts/run.sh").exists());

    let taken = fixture.workspace.rename(&fixture.find("a"), "b", &[]);
    assert!(matches!(taken, Err(CoreError::AlreadyExists(_))));

    let skill = fixture.find("a");
    fixture.workspace.setEnabled(&skill, false).unwrap();
    let all = fixture.scan().skills;
    fixture.workspace.rename(&fixture.find("a"), "c", &all).unwrap();
    let renamed = fixture.find("c");
    assert_eq!(fs::read_to_string(&renamed.file).unwrap(), "---\nname: c\nx: 1\n---\n");
    assert!(!renamed.enabled, "sigue desactivada con el nombre nuevo");
    assert!(!skill.folder.exists());
    assert_eq!(fixture.backups(&skill.folder), 1);
    let settings = fs::read_to_string(fixture.workspace.claudeDir.join("settings.json")).unwrap();
    assert!(!settings.contains("\"a\""));
}

#[test]
fn renamesNestedCommands() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/commands/sub/v1.0.md", "x");
    fixture.workspace.rename(&fixture.find("sub:v1.0"), "nuevo", &[]).unwrap();
    assert_eq!(fixture.find("sub:nuevo").command, "/sub:nuevo");
}

#[test]
fn deletesToTrashWithBackup() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/a/SKILL.md", "x");
    let skill = fixture.find("a");
    fixture.workspace.delete(&skill).unwrap();
    assert!(!skill.folder.exists());
    assert!(fixture.workspace.claudeDir.join("papelera/a/SKILL.md").exists());
    assert_eq!(fixture.backups(&skill.folder), 1);
}

#[test]
fn copiesAndMovesBetweenLevels() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/a/SKILL.md", "x");
    let skill = fixture.find("a");
    fixture.workspace.copyTo(&skill, &fixture.projectLevel()).unwrap();
    assert!(fixture.project.join(".claude/skills/a/SKILL.md").exists());
    let all = fixture.scan().skills;
    let occupied = fixture.workspace.moveTo(&skill, &fixture.projectLevel(), &all);
    assert!(matches!(occupied, Err(CoreError::AlreadyExists(_))));
    assert!(skill.file.exists());

    fixture.write("home/.claude/commands/sub/viejo.md", "x");
    let command = fixture.find("sub:viejo");
    fixture.workspace.setEnabled(&command, false).unwrap();
    let all = fixture.scan().skills;
    fixture.workspace.moveTo(&fixture.find("sub:viejo"), &fixture.projectLevel(), &all).unwrap();
    assert!(!command.file.exists());
    let moved = fixture.find("sub:viejo");
    assert!(matches!(moved.origin, Origin::Project(_)) && !moved.enabled);
}

#[test]
fn readOnlySkillsCanOnlyBeCopied() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/synced/cuenta/pdf/SKILL.md", "---\nname: pdf\n---\n");
    let skill = fixture.find("pdf");
    let workspace = &fixture.workspace;
    assert!(matches!(workspace.delete(&skill), Err(CoreError::ReadOnly)));
    assert!(matches!(workspace.rename(&skill, "x", &[]), Err(CoreError::ReadOnly)));
    assert!(matches!(workspace.duplicate(&skill, "x"), Err(CoreError::ReadOnly)));
    assert!(matches!(workspace.setEnabled(&skill, false), Err(CoreError::ReadOnly)));
    assert!(matches!(workspace.saveText(&skill, "", "x", true), Err(CoreError::ReadOnly)));
    workspace.copyTo(&skill, &Level::Personal).unwrap();
    assert!(skill.file.exists());
    assert_eq!(fixture.find("pdf").origin, Origin::Personal);
}

#[test]
fn togglesAcrossSettingsFiles() {
    let fixture = Fixture::new();
    fixture.write("proyecto/.claude/skills/a/SKILL.md", "---\nname: alias\n---\n");
    let settings = "{\n    \"hooks\": {},\n    \"skillOverrides\": {\"a\": \"off\"}\n}";
    let userFile = fixture.write("home/.claude/settings.json", settings);
    assert!(!fixture.find("a").enabled);
    // El proyecto la reactiva sin tocar los ajustes personales.
    fixture.workspace.setEnabled(&fixture.find("a"), true).unwrap();
    assert!(fixture.find("a").enabled);
    assert_eq!(fs::read_to_string(&userFile).unwrap(), settings);
    fixture.workspace.setEnabled(&fixture.find("a"), false).unwrap();
    assert!(!fixture.find("a").enabled);
    let local = fs::read_to_string(fixture.project.join(".claude/settings.local.json")).unwrap();
    assert!(local.contains("\"a\": \"off\""), "la clave es la carpeta, no el campo name");
}

#[cfg(windows)]
#[test]
fn linkedSkillsAreNeverMovedOrDeleted() {
    let fixture = Fixture::new();
    let target = fixture.write("fuera/real/SKILL.md", "x").parent().unwrap().to_path_buf();
    let skillsDir = fixture.workspace.claudeDir.join("skills");
    fs::create_dir_all(&skillsDir).unwrap();
    let link = skillsDir.join("enlace");
    // Las uniones no necesitan permisos especiales.
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([&link, &target].map(|path| path.to_string_lossy().replace('/', "\\")))
        .output()
        .unwrap();
    assert!(status.status.success());
    let skill = fixture.find("enlace");
    assert!(skill.linked);
    assert!(matches!(fixture.workspace.delete(&skill), Err(CoreError::Linked(_))));
    assert!(matches!(
        fixture.workspace.moveTo(&skill, &fixture.projectLevel(), &[]),
        Err(CoreError::Linked(_))
    ));
    fixture.workspace.saveText(&skill, "x", "y", false).unwrap();
    assert_eq!(fs::read_to_string(target.join("SKILL.md")).unwrap(), "y");
}

#[test]
fn historySurvivesRenamesAndRestores() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/a/SKILL.md", "uno");
    fixture.write("home/.claude/skills/a/scripts/x.py", "viejo");
    let skill = fixture.find("a");
    fixture.workspace.saveText(&skill, "uno", "dos", false).unwrap();
    fixture.workspace.rename(&skill, "b", &[]).unwrap();
    // Otra skill ocupa después la ruta antigua: su historial no se mezcla.
    fixture.write("home/.claude/skills/a/SKILL.md", "ajena");
    fixture.workspace.saveText(&fixture.find("a"), "ajena", "ajena 2", false).unwrap();

    let renamed = fixture.find("b");
    let versions = fixture.workspace.history(&renamed);
    let texts: Vec<String> = versions.iter().map(|v| versionText(&renamed, v).unwrap()).collect();
    assert_eq!(texts, ["dos", "uno"]);

    fs::write(renamed.folder.join("scripts/x.py"), "nuevo").unwrap();
    fs::write(renamed.folder.join("extra.md"), "se queda").unwrap();
    let changed = fixture.workspace.changedFiles(&renamed, &versions[1]).unwrap();
    assert_eq!(changed, [PathBuf::from("SKILL.md"), Path::new("scripts").join("x.py")]);
    fixture.workspace.restore(&renamed, &versions[1]).unwrap();
    assert_eq!(fs::read_to_string(&renamed.file).unwrap(), "uno");
    assert_eq!(fs::read_to_string(renamed.folder.join("scripts/x.py")).unwrap(), "viejo");
    assert!(renamed.folder.join("extra.md").exists());
    // Lo que había antes de restaurar también queda guardado.
    let latest = &fixture.workspace.history(&renamed)[0];
    assert_eq!(
        (versionText(&renamed, latest).unwrap().as_str(), latest.info.reason.as_str()),
        ("dos", "restore")
    );
    fixture.workspace.restore(&renamed, &versions[1]).unwrap();
    assert_eq!(fixture.workspace.history(&renamed).len(), 3, "sin cambios no hay copia nueva");
}

#[test]
fn versionsKeepTheirNumberAfterRenamingAndMoving() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/a/SKILL.md", "uno");
    let skill = fixture.find("a");
    assert!(fixture.workspace.latestVersion(&skill).is_none());
    fixture.workspace.saveVersion(&skill, "  primera ").unwrap();
    fixture.workspace.rename(&skill, "b", &[]).unwrap();
    fixture.workspace.moveTo(&fixture.find("b"), &fixture.projectLevel(), &[]).unwrap();
    let moved = fixture.find("b");
    fixture.workspace.saveText(&moved, "uno", "dos", false).unwrap();
    fixture.workspace.saveVersion(&moved, "").unwrap();

    let labels: Vec<_> = fixture
        .workspace
        .history(&moved)
        .into_iter()
        .filter_map(|version| version.info.label)
        .map(|label| (label.number, label.note))
        .collect();
    assert_eq!(labels, [(2, String::new()), (1, "primera".to_owned())]);
    assert_eq!(versionText(&moved, &fixture.workspace.latestVersion(&moved).unwrap()).unwrap(), "dos");
}

#[test]
fn commandsHaveHistoryToo() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/commands/sub/x.md", "uno");
    let command = fixture.find("sub:x");
    fixture.workspace.saveText(&command, "uno", "dos", false).unwrap();
    let versions = fixture.workspace.history(&command);
    fixture.workspace.restore(&command, &versions[0]).unwrap();
    assert_eq!(fs::read_to_string(&command.file).unwrap(), "uno");
}

#[test]
fn exportsAndImportsTheSameSkill() {
    let fixture = Fixture::new();
    let text = "---\r\nname: notas\r\ndescription: x\r\nraro: 1\r\n---\r\nHola\r\n";
    fixture.write("home/.claude/skills/notas/SKILL.md", text);
    fixture.write("home/.claude/skills/notas/scripts/a.py", "print(1)");
    fixture.write("home/.claude/skills/notas/.git/config", "secreto");
    let skill = fixture.find("notas");
    let zip = fixture.root.path().join("notas.zip");
    fixture.workspace.export(&skill, &zip).unwrap();
    let package = package::read(&zip).unwrap();
    assert_eq!(
        package.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
        ["SKILL.md", "scripts/a.py"]
    );
    assert_eq!(package.risks.len(), 1);

    let import = |level: &Level, name: &str| fixture.workspace.import(&package, level, name, "x", false);
    assert!(matches!(import(&Level::Personal, "notas"), Err(CoreError::AlreadyExists(_))));
    assert!(matches!(import(&Level::Personal, "../fuera"), Err(CoreError::InvalidName)));
    assert_eq!(fs::read_to_string(&skill.file).unwrap(), text);
    let project = Level::Project(fixture.project.clone());
    let file = import(&project, "notas").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), text, "sin cambios si no cambia el nombre");
    assert_eq!(fs::read_to_string(file.with_file_name("scripts").join("a.py")).unwrap(), "print(1)");
    let renamed = import(&Level::Personal, "apuntes").unwrap();
    assert_eq!(fs::read_to_string(renamed).unwrap(), text.replace("name: notas", "name: apuntes"));
    // No quedan restos de la preparación.
    let leftovers = fs::read_dir(&fixture.workspace.dataDir).unwrap().flatten();
    assert_eq!(leftovers.filter(|e| e.file_name().to_string_lossy().starts_with("import-")).count(), 0);
}

#[test]
fn replacesOnlyWhenAskedAndKeepsABackup() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/notas/SKILL.md", "vieja");
    fixture.write("home/.claude/skills/notas/extra.txt", "x");
    let source = fixture.write("Notas sueltas.md", "# Notas\n\nOrdena las notas.\n");
    let package = package::read(&source).unwrap();
    let import = |replace| {
        fixture.workspace.import(&package, &Level::Personal, "notas", &package.description, replace)
    };
    assert!(matches!(import(false), Err(CoreError::AlreadyExists(_))));
    let old = fixture.find("notas");
    assert_eq!((old.lines[0].as_str(), fixture.backups(old.target())), ("vieja", 0));
    let file = import(true).unwrap();
    let expected = "---\nname: notas\ndescription: Ordena las notas.\n---\n\n# Notas\n\nOrdena las notas.\n";
    assert_eq!(fs::read_to_string(&file).unwrap(), expected);
    assert!(!file.with_file_name("extra.txt").exists(), "no se mezclan las dos");
    let skill = fixture.find("notas");
    let versions = fixture.workspace.history(&skill);
    assert_eq!(versionText(&skill, &versions[0]).unwrap(), "vieja");
    assert_eq!(fs::read_to_string(&source).unwrap(), "# Notas\n\nOrdena las notas.\n");
}

#[test]
fn replacesTheContentsOfAnExistingSkill() {
    let fixture = Fixture::new();
    let old = "---\r\nname: notas\r\ndescription: Ordena notas.\r\n---\r\n\r\nviejo\r\n";
    let file = fixture.write("home/.claude/skills/notas/SKILL.md", old);
    let extra = fixture.write("home/.claude/skills/notas/extra.txt", "x");
    let skill = fixture.find("notas");

    // Sin cabecera: conserva nombre, descripción, finales de línea y archivos.
    fixture.workspace.updateText(&skill, "nuevo\r\n").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), old.replace("viejo", "nuevo"));
    assert!(extra.exists());
    let versions = fixture.workspace.history(&skill);
    assert_eq!(versionText(&skill, &versions[0]).unwrap(), old);

    // Un archivo suelto con otro nombre no cambia el de la skill.
    let loose = fixture.write("otra.md", "---\nname: otra\ndescription: Nueva.\n---\n\nhola\n");
    let package = package::read(&loose).unwrap();
    assert!(fixture.workspace.removedBy(&skill, &package).unwrap().is_empty());
    fixture.workspace.updateFrom(&skill, &package).unwrap();
    let text = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
    assert_eq!(text, "---\nname: notas\ndescription: Nueva.\n---\n\nhola\n");
    assert!(extra.exists());

    // Un .zip sustituye la carpeta entera.
    let zip = fixture.root.path().join("otra.zip");
    let files = [("SKILL.md".into(), b"zip\n".to_vec()), ("scripts/a.py".into(), b"print(1)".to_vec())];
    fs::write(&zip, package::build("otra", &files).unwrap()).unwrap();
    let package = package::read(&zip).unwrap();
    assert_eq!(fixture.workspace.removedBy(&skill, &package).unwrap(), ["extra.txt"]);
    fixture.workspace.updateFrom(&skill, &package).unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(text, "---\nname: notas\ndescription: Nueva.\n---\n\nzip\n");
    assert!(!extra.exists());
    assert!(file.with_file_name("scripts").join("a.py").exists());
    assert_eq!(fixture.workspace.history(&skill).len(), 3);
}

#[test]
fn replacesDamagedFilesAndCommandsButNotReadOnlySkills() {
    let fixture = Fixture::new();
    let file = fixture.write("home/.claude/skills/rota/SKILL.md", "");
    fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
    let mut skill = fixture.find("rota");
    fixture.workspace.updateText(&skill, "Hola.\n").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "---\nname: rota\ndescription: Hola.\n---\n\nHola.\n");
    assert_eq!(fixture.workspace.history(&skill).len(), 1);

    let command = fixture.write("home/.claude/commands/ramas.md", "vieja\n");
    fixture.workspace.updateText(&fixture.find("ramas"), "nueva\n").unwrap();
    assert_eq!(fs::read_to_string(command).unwrap(), "nueva\n", "sin cabecera añadida");

    skill.origin = Origin::Plugin("x".into());
    assert!(matches!(fixture.workspace.updateText(&skill, "otra"), Err(CoreError::ReadOnly)));
}

#[cfg(windows)]
#[test]
fn neverReplacesALink() {
    let fixture = Fixture::new();
    let real = fixture.write("fuera/notas/SKILL.md", "ajena");
    let skills = fixture.workspace.claudeDir.join("skills");
    fs::create_dir_all(&skills).unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args(
            [skills.join("notas"), real.parent().unwrap().into()]
                .map(|p| p.display().to_string().replace('/', "\\")),
        )
        .output()
        .unwrap();
    assert!(made.status.success());
    let result = fixture.workspace.create(&Level::Personal, "notas", "x", true);
    assert!(matches!(result, Err(CoreError::Linked(_))));
    assert_eq!(fs::read_to_string(&real).unwrap(), "ajena");
}

#[test]
fn exportsCommandsAsSkills() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/commands/git/ramas.md", "Lista las ramas.\n");
    let zip = fixture.root.path().join("ramas.zip");
    fixture.workspace.export(&fixture.find("git:ramas"), &zip).unwrap();
    let package = package::read(&zip).unwrap();
    assert_eq!((package.name.as_str(), package.files.len()), ("ramas", 1));
    assert_eq!(package.files[0].text(), Some("Lista las ramas.\n"));
}

#[test]
fn backsUpEveryOwnSkillAndNothingElse() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/uno/SKILL.md", "uno");
    fixture.write("home/.claude/skills/uno/scripts/a.py", "print(1)");
    fixture.write("home/.claude/commands/git/ramas.md", "ramas");
    fixture.write("proyecto/.claude/skills/uno/SKILL.md", "del proyecto");
    fixture.write("otro/proyecto/.claude/skills/uno/SKILL.md", "del otro");
    fixture.write("home/.claude/skills/synced/x/mia/SKILL.md", "subida");
    fixture.write("home/.claude/skills/synced/x/pdf/SKILL.md", "de Anthropic");
    let manifest =
        r#"{"skills": [{"name": "mia", "source": "user"}, {"name": "pdf", "source": "anthropic"}]}"#;
    fixture.write("home/.claude/skills/synced/x/manifest.json", manifest);
    let projects = vec![fixture.project.clone(), fixture.root.path().join("otro/proyecto")];
    let skills = scan(&Locations { claudeDir: fixture.workspace.claudeDir.clone(), projects }).skills;

    let destination = fixture.write("copia.zip", "copia anterior");
    assert_eq!(fixture.workspace.backupAll(&skills, &Config::default(), &destination).unwrap(), 5);
    let mut archive = zip::ZipArchive::new(fs::File::open(&destination).unwrap()).unwrap();
    let mut found = Vec::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let mut text = String::new();
        std::io::Read::read_to_string(&mut file, &mut text).unwrap();
        found.push((file.name().unwrap().into_owned(), text));
    }
    found.retain(|(path, _)| path != "skilldeck.json");
    found.sort();
    let expected = [
        ("claude.ai/x/mia/SKILL.md", "subida"),
        ("personal/.claude/commands/git/ramas.md", "ramas"),
        ("personal/.claude/skills/uno/SKILL.md", "uno"),
        ("personal/.claude/skills/uno/scripts/a.py", "print(1)"),
        ("projects/proyecto-2/.claude/skills/uno/SKILL.md", "del otro"),
        ("projects/proyecto/.claude/skills/uno/SKILL.md", "del proyecto"),
    ];
    assert_eq!(found, expected.map(|(path, text)| (path.to_owned(), text.to_owned())));
}

#[test]
fn failedBackupKeepsThePreviousOne() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/uno/SKILL.md", "uno");
    let skills = fixture.scan().skills;
    fs::remove_dir_all(&skills[0].folder).unwrap();
    let destination = fixture.write("copias/copia.zip", "copia anterior");
    assert!(fixture.workspace.backupAll(&skills, &Config::default(), &destination).is_err());
    assert_eq!(fs::read_to_string(&destination).unwrap(), "copia anterior");
    assert_eq!(fs::read_dir(destination.parent().unwrap()).unwrap().count(), 1, "sin restos");
}

#[cfg(windows)]
#[test]
fn backupReportsOmittedLinks() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/uno/SKILL.md", "uno");
    let outside = fixture.write("fuera/x.txt", "ajeno");
    let skill = fixture.find("uno");
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args(
            [skill.folder.join("enlace"), outside.parent().unwrap().into()]
                .map(|p| p.display().to_string().replace('/', "\\")),
        )
        .output()
        .unwrap();
    assert!(made.status.success());
    let destination = fixture.root.path().join("copia.zip");
    let result = fixture.workspace.backupAll(&[skill], &Config::default(), &destination);
    assert!(matches!(result, Err(CoreError::Partial(_))));
    let archive = zip::ZipArchive::new(fs::File::open(&destination).unwrap()).unwrap();
    assert_eq!(archive.len(), 2, "la skill y los datos de SkillDeck");
}

#[test]
fn restoresTheWholeBackup() {
    let fixture = Fixture::new();
    fixture.write("home/.claude/skills/Mi_Skill/SKILL.md", "uno");
    fixture.write("home/.claude/skills/Mi_Skill/scripts/a.py", "print(1)");
    fixture.write("home/.claude/commands/git/ramas.md", "ramas");
    fixture.write("proyecto/.claude/skills/uno/SKILL.md", "del proyecto");
    fixture.workspace.setEnabled(&fixture.find("Mi_Skill"), false).unwrap();
    let mut config =
        Config { theme: ThemeChoice::Dark, projects: vec![fixture.project.clone()], ..Config::default() };
    config.marks.setTags(&fixture.find("uno").id(), ["web".to_owned()].into());
    let zip = fixture.root.path().join("copia.zip");
    fixture.workspace.backupAll(&fixture.scan().skills, &config, &zip).unwrap();

    let backup = readBackup(&zip).unwrap();
    assert!(backup.hasDetails && backup.ignored.is_empty());
    assert_eq!(backup.settings.as_ref().unwrap().theme, ThemeChoice::Dark);
    let keys: Vec<&str> = backup.items.iter().map(|item| item.key.as_str()).collect();
    assert_eq!(keys, ["git:ramas", "Mi_Skill", "uno"]);
    assert!(backup.items[2].saved.mark.tags.contains("web"));
    assert_eq!(backup.findProjects(&[])["proyecto"], fixture.project);
    let levels = [Level::Personal, Level::Personal, fixture.projectLevel()];
    let states = || -> Vec<ItemState> {
        let pairs = backup.items.iter().zip(&levels);
        pairs.map(|(item, level)| fixture.workspace.backupItemState(item, level)).collect()
    };
    assert_eq!(states(), [ItemState::Same; 3]);

    fs::remove_dir_all(&fixture.workspace.claudeDir).unwrap();
    let extra = fixture.write("proyecto/.claude/skills/uno/nuevo.md", "añadido después");
    assert_eq!(states(), [ItemState::Missing, ItemState::Missing, ItemState::Different]);
    let refused = fixture.workspace.restoreItem(&backup.items[2], &levels[2], false);
    assert!(matches!(refused, Err(CoreError::AlreadyExists(_))));
    for ((item, level), state) in backup.items.iter().zip(&levels).zip(states()) {
        fixture.workspace.restoreItem(item, level, state == ItemState::Different).unwrap();
    }
    assert_eq!(states(), [ItemState::Same; 3]);
    assert!(!extra.exists());
    assert_eq!(fixture.backups(&fixture.find("uno").folder), 1);
    assert!(!fixture.find("Mi_Skill").enabled, "sigue desactivada");
    assert!(fixture.find("git:ramas").enabled);

    fs::remove_dir_all(&fixture.project).unwrap();
    assert!(backup.findProjects(&[]).is_empty());
    let moved = fixture.root.path().join("otro/Proyecto");
    fs::create_dir_all(&moved).unwrap();
    assert_eq!(backup.findProjects(std::slice::from_ref(&moved))["proyecto"], moved);
}

#[test]
fn backsUpAndRestoresAgents() {
    let fixture = Fixture::new();
    let agent = "---\nname: revisor\ndescription: x\n---\nx\n";
    let personal = fixture.write("home/.claude/agents/sub/revisor.md", agent);
    // El proyecto no tiene ninguna skill, solo un subagente.
    let own = fixture.write("proyecto/.claude/agents/otro.md", agent);
    let config = Config { projects: vec![fixture.project.clone()], ..Config::default() };
    let zip = fixture.root.path().join("copia.zip");
    fixture.workspace.backupAll(&[], &config, &zip).unwrap();
    let backup = readBackup(&zip).unwrap();
    assert!(backup.ignored.is_empty());
    let keys: Vec<&str> = backup.items.iter().map(|item| item.key.as_str()).collect();
    assert_eq!(keys, ["sub:revisor", "otro"]);
    for (item, level, file) in
        [(&backup.items[0], Level::Personal, &personal), (&backup.items[1], fixture.projectLevel(), &own)]
    {
        assert_eq!(fixture.workspace.backupItemState(item, &level), ItemState::Same);
        fs::remove_file(file).unwrap();
        fixture.workspace.restoreItem(item, &level, false).unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), agent);
    }
}

#[test]
fn readsOldBackupsAndRejectsOtherFiles() {
    let fixture = Fixture::new();
    let write = |files: &[(&str, &str)]| {
        let files: Vec<(PathBuf, Vec<u8>)> =
            files.iter().map(|(path, text)| (path.into(), text.as_bytes().to_vec())).collect();
        let path = fixture.root.path().join("copia.zip");
        // `build` lo mete todo en una carpeta, que aquí es la primera de la copia.
        fs::write(&path, package::build("personal", &files).unwrap()).unwrap();
        readBackup(&path)
    };
    let old = write(&[
        (".claude/skills/uno/SKILL.md", "---\nallowed-tools: Bash\n---\n"),
        (".claude/skills/rota/x.md", "x"),
        (".claude/settings.json", "{}"),
    ])
    .unwrap();
    assert!(!old.hasDetails && old.settings.is_none());
    assert_eq!(old.items.len(), 1);
    assert_eq!(old.items[0].risks[0].path, "personal/.claude/skills/uno/SKILL.md");
    assert_eq!(old.ignored, ["personal/.claude/settings.json", "personal/.claude/skills/rota"]);
    let other = write(&[("SKILL.md", "Hola")]);
    assert!(matches!(other, Err(CoreError::Package(package::PackageProblem::NotBackup))));
    let unsafePath = write(&[("../../.claude/skills/uno/SKILL.md", "Hola")]);
    assert!(matches!(unsafePath, Err(CoreError::Package(package::PackageProblem::UnsafePath(_)))));
}
