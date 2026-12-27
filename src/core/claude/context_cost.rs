//! Cuánto ocupa lo que Claude Code carga al empezar cada sesión. Es una
//! estimación: Claude Code no publica cómo se cuentan los tokens.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::agents::{self, Agent};
use super::discovery::pluginFolders;
use super::documents::{MAX_INDEX_BYTES, MAX_LINES, MEMORY_INDEX, rulePaths};
use super::listing::listed;
use super::notes::{Place, ProjectNotes, isSame};
use super::preferences::Preferences;
use super::rules::{Scope, scopeOf};
use crate::core::skill::Skill;

/// Saltos de `@archivo` que sigue Claude Code.
const MAX_IMPORTS: usize = 4;
/// Un archivo mayor no se carga.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// `CLAUDE.md`, con lo que importe.
    Instructions,
    Rules,
    Memory,
    Skills,
    Agents,
}

impl Part {
    pub const ALL: [Self; 5] = [Self::Instructions, Self::Rules, Self::Memory, Self::Skills, Self::Agents];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub part: Part,
    pub name: String,
    pub path: PathBuf,
    pub tokens: usize,
}

/// Sesión abierta en un proyecto o, con `None`, en cualquier otra carpeta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub project: Option<PathBuf>,
    /// De más a menos tokens.
    pub items: Vec<Item>,
}

impl Session {
    pub fn total(&self) -> usize {
        self.items.iter().map(|item| item.tokens).sum()
    }

    pub fn of(&self, part: Part) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |item| item.part == part)
    }
}

/// Unos 3,5 caracteres por token: entre lo habitual en inglés y en español.
fn estimate(text: &str) -> usize {
    (text.chars().count() * 2).div_ceil(7)
}

pub fn measure(
    claudeDir: &Path,
    projects: &[PathBuf],
    skills: &[Skill],
    notes: &[ProjectNotes],
) -> Vec<Session> {
    let pluginAgents: Vec<Agent> = pluginFolders(claudeDir)
        .into_iter()
        .filter(|plugin| plugin.enabled)
        .flat_map(|plugin| {
            agents::find(&plugin.folder).into_iter().map(move |mut agent| {
                agent.name = format!("{}:{}", plugin.name, agent.name);
                agent
            })
        })
        .collect();
    let autoMemory = Preferences::load(claudeDir).is_ok_and(|preferences| preferences.autoMemory);
    let known = projects.iter().filter(|root| root.join(".claude") != *claudeDir);
    std::iter::once(None)
        .chain(known.map(Some))
        .map(|project| {
            let mut items = Vec::new();
            documents(claudeDir, project, &mut items);
            if let Some(root) = project
                && autoMemory
            {
                items.extend(memory(root, notes));
            }
            for found in listed(skills, claudeDir, project.map(PathBuf::as_path)) {
                items.push(Item {
                    part: Part::Skills,
                    name: found.skill.command.clone(),
                    path: found.skill.file.clone(),
                    tokens: estimate(&format!("- {}: {}\n", found.name, found.description)),
                });
            }
            // Los del proyecto tienen preferencia sobre los personales.
            let mut used = HashSet::new();
            let own = project.map(|root| agents::find(&root.join(".claude"))).unwrap_or_default();
            for agent in own.into_iter().chain(agents::find(claudeDir)).chain(pluginAgents.iter().cloned()) {
                if used.insert(agent.name.clone()) {
                    items.push(Item {
                        part: Part::Agents,
                        tokens: estimate(&format!("- {}: {}\n", agent.name, agent.description)),
                        name: agent.name,
                        path: agent.path,
                    });
                }
            }
            items.sort_by(|a, b| b.tokens.cmp(&a.tokens).then_with(|| a.name.cmp(&b.name)));
            Session { project: project.cloned(), items }
        })
        .collect()
}

fn documents(claudeDir: &Path, project: Option<&PathBuf>, items: &mut Vec<Item>) {
    let mut files = vec![claudeDir.join("CLAUDE.md")];
    let mut ruleFolders = vec![claudeDir.to_path_buf()];
    if let Some(root) = project {
        // Claude Code lee también los de las carpetas de encima, menos la raíz del disco.
        for folder in root.ancestors().filter(|folder| folder.parent().is_some()) {
            let inside = folder.join(".claude");
            files.extend([folder.join("CLAUDE.md"), folder.join("CLAUDE.local.md")]);
            if !isSame(&inside, claudeDir) {
                files.push(inside.join("CLAUDE.md"));
            }
        }
        ruleFolders.push(root.join(".claude"));
    }
    let mut add = |part, path: PathBuf, text: &str| {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        items.push(Item { part, name, tokens: estimate(text), path });
    };
    for path in files {
        let mut seen = HashSet::new();
        if let Some(text) = withImports(&path, 0, &mut seen) {
            add(Part::Instructions, path, &text);
        }
    }
    for path in ruleFolders.iter().flat_map(|folder| rulePaths(folder)) {
        // Con archivos indicados, solo se lee al trabajar con ellos.
        if let Some(text) = read(&path)
            && !matches!(scopeOf(&text), Scope::Files(_))
        {
            add(Part::Rules, path, &text);
        }
    }
}

fn memory(root: &Path, notes: &[ProjectNotes]) -> Option<Item> {
    let found =
        notes.iter().find(|notes| matches!(&notes.place, Place::Project(path) if isSame(path, root)))?;
    let index = found.memory.iter().find(|note| note.path.ends_with(MEMORY_INDEX))?;
    let mut text = String::new();
    for line in index.lines.iter().take(MAX_LINES) {
        if text.len() + line.len() > MAX_INDEX_BYTES {
            break;
        }
        text.push_str(line);
        text.push('\n');
    }
    Some(Item {
        part: Part::Memory,
        name: MEMORY_INDEX.to_owned(),
        path: index.path.clone(),
        tokens: estimate(&text),
    })
}

fn read(path: &Path) -> Option<String> {
    let size = fs::metadata(path).ok().filter(|metadata| metadata.is_file())?.len();
    if size > MAX_FILE_BYTES {
        return None;
    }
    Some(String::from_utf8_lossy(&fs::read(path).ok()?).into_owned())
}

/// Texto que llega a Claude: sin comentarios HTML y con los archivos importados.
fn withImports(path: &Path, depth: usize, seen: &mut HashSet<PathBuf>) -> Option<String> {
    if !seen.insert(path.to_path_buf()) {
        return None;
    }
    let (mut text, imports) = clean(&read(path)?);
    if depth < MAX_IMPORTS {
        let folder = path.parent().unwrap_or(path);
        for written in imports {
            if let Some(found) = importPath(&written, folder)
                && let Some(inner) = withImports(&found, depth + 1, seen)
            {
                text.push_str(&inner);
            }
        }
    }
    Some(text)
}

fn importPath(written: &str, folder: &Path) -> Option<PathBuf> {
    // Mirar una ruta de red haría que Windows se conectara a ella.
    if written.starts_with("//") || written.starts_with('\\') {
        return None;
    }
    let locate = |written: &str| match written.strip_prefix("~/") {
        Some(rest) => std::env::home_dir().map(|home| home.join(rest)),
        None => Some(folder.join(written)),
    };
    // En una frase, el punto final no es parte de la ruta.
    let trimmed = written.trim_end_matches(['.', ',', ';', ':', ')', '!', '?']);
    [written, trimmed].into_iter().filter_map(locate).find(|path| path.is_file())
}

/// Quita los comentarios HTML y busca los `@archivo`, sin mirar dentro del código.
fn clean(text: &str) -> (String, Vec<String>) {
    let mut kept = String::new();
    let mut imports = Vec::new();
    let (mut inFence, mut inComment) = (false, false);
    for line in text.split_inclusive('\n') {
        let mut line = line;
        if !inFence {
            if !inComment && line.trim_start().starts_with("<!--") {
                inComment = true;
            }
            if inComment {
                let Some(end) = line.find("-->") else { continue };
                inComment = false;
                line = &line[end + 3..];
                if line.trim().is_empty() {
                    continue;
                }
            }
        }
        kept.push_str(line);
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            inFence = !inFence;
        } else if !inFence {
            // Los trozos impares van entre acentos graves.
            for outside in line.split('`').step_by(2) {
                imports.extend(importsIn(outside));
            }
        }
    }
    (kept, imports)
}

fn importsIn(text: &str) -> Vec<String> {
    // `\ ` es un espacio dentro de la ruta.
    const SPACE: char = '\u{0}';
    text.replace("\\ ", &SPACE.to_string())
        .split_whitespace()
        .filter_map(|word| word.strip_prefix('@'))
        .filter(|path| !path.is_empty())
        .map(|path| path.replace(SPACE, " "))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readsWhatReachesClaude() {
        let text = "Lee @docs/a\\ b.md y `@no.md`.\n<!-- nota\n@tampoco.md -->\n```\n@ni.md\n<!-- se queda -->\n```\nana@correo.es @README.\n";
        let (kept, imports) = clean(text);
        assert_eq!(imports, ["docs/a b.md", "README."]);
        assert!(!kept.contains("nota") && kept.contains("se queda") && kept.contains("ana@"));
    }

    #[test]
    fn followsImportsOnce() {
        let temporary = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| std::fs::write(temporary.path().join(name), text).unwrap();
        write("CLAUDE.md", "raíz\n@uno.md @falta.md\n");
        write("uno.md", "dentro\n@CLAUDE.md\n");
        let text = withImports(&temporary.path().join("CLAUDE.md"), 0, &mut HashSet::new()).unwrap();
        assert_eq!(text.matches("raíz").count(), 1);
        assert_eq!(text.matches("dentro").count(), 1);
        assert_eq!(importPath("//servidor/x.md", temporary.path()), None);
    }

    #[test]
    fn addsUpEachSession() {
        let temporary = tempfile::tempdir().unwrap();
        let (claude, web) = (temporary.path().join("claude"), temporary.path().join("obra/web"));
        let write = |path: PathBuf, text: &str| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write(claude.join("CLAUDE.md"), &"a".repeat(35));
        write(claude.join("rules/git.md"), "siempre");
        write(claude.join("rules/rust.md"), "---\npaths: [\"*.rs\"]\n---\nx");
        write(temporary.path().join("obra/CLAUDE.md"), "de encima");
        write(web.join("CLAUDE.md"), "del proyecto");
        let agent = |description| agents::template("revisor", description, false, "x");
        write(claude.join("agents/a.md"), &agent("personal"));
        write(web.join(".claude/agents/b.md"), &agent("del proyecto"));
        let sessions = measure(&claude, std::slice::from_ref(&web), &[], &[]);
        let paths = |session: &Session, part| -> Vec<PathBuf> {
            // Las carpetas de encima de la temporal pueden tener el suyo.
            session
                .of(part)
                .map(|item| item.path.clone())
                .filter(|path| path.starts_with(temporary.path()))
                .collect()
        };
        assert_eq!(sessions[0].project, None);
        assert_eq!(sessions[0].of(Part::Instructions).next().unwrap().tokens, 10);
        assert_eq!(paths(&sessions[0], Part::Rules), [claude.join("rules/git.md")]);
        assert_eq!(paths(&sessions[0], Part::Agents), [claude.join("agents/a.md")]);
        assert_eq!(paths(&sessions[1], Part::Instructions).len(), 3);
        assert_eq!(paths(&sessions[1], Part::Agents), [web.join(".claude/agents/b.md")]);
        assert!(sessions[1].total() > sessions[0].total());
    }
}
