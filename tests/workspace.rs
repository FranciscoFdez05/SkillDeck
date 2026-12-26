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
use skilldeck::core::storage::config::Language;
use skilldeck::core::workspace::{Level, Workspace, versionText};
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
    assert_eq!((old.preview[0].as_str(), fixture.backups(old.target())), ("vieja", 0));
    let file = import(true).unwrap();
    let expected = "---\nname: notas\ndescription: Ordena las notas.\n---\n\n# Notas\n\nOrdena las notas.\n";
    assert_eq!(fs::read_to_string(&file).unwrap(), expected);
    assert!(!file.with_file_name("extra.txt").exists(), "no se mezclan las dos");
    let skill = fixture.find("notas");
    let versions = fixture.workspace.history(&skill);
    assert_eq!(versionText(&skill, &versions[0]).unwrap(), "vieja");
    assert_eq!(fs::read_to_string(&source).unwrap(), "# Notas\n\nOrdena las notas.\n");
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
