//! Archivos que Claude Code lee en cada sesión y que se pueden editar:
//! `CLAUDE.md`, reglas, memoria y subagentes.

use std::path::{Path, PathBuf};

use super::notes::{Note, Place, ProjectNotes};
use crate::core::storage::files;

/// A partir de aquí, Claude Code recomienda dividir `CLAUDE.md`. También es lo
/// que lee de `MEMORY.md` al empezar.
pub const MAX_LINES: usize = 200;
/// De `MEMORY.md` no se lee más, aunque tenga pocas líneas.
pub const MAX_INDEX_BYTES: usize = 25 * 1024;
pub const MEMORY_INDEX: &str = "MEMORY.md";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    Instructions,
    Rule,
    Memory,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub kind: DocumentKind,
    /// Nombre corto, relativo a su carpeta.
    pub name: String,
    pub path: PathBuf,
    /// Los `CLAUDE.md` que faltan también se ofrecen, para crearlos.
    pub exists: bool,
}

impl Document {
    fn new(kind: DocumentKind, name: &str, path: PathBuf) -> Self {
        Self { kind, name: name.to_owned(), exists: path.is_file(), path }
    }

    pub fn isMemoryIndex(&self) -> bool {
        self.kind == DocumentKind::Memory && self.name == MEMORY_INDEX
    }

    /// Claude no lo leerá entero o lo seguirá peor.
    pub fn isTooLong(&self, text: &str) -> bool {
        match self.kind {
            DocumentKind::Instructions => text.lines().count() > MAX_LINES,
            DocumentKind::Memory if self.isMemoryIndex() => {
                text.lines().count() > MAX_LINES || text.len() > MAX_INDEX_BYTES
            }
            DocumentKind::Rule | DocumentKind::Memory | DocumentKind::Agent => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DocumentGroup {
    pub place: Place,
    pub documents: Vec<Document>,
}

impl DocumentGroup {
    /// Carpeta `.claude` del grupo.
    pub fn base(&self, claudeDir: &Path) -> PathBuf {
        match &self.place {
            Place::Project(root) => root.join(".claude"),
            Place::Personal | Place::Unknown(_) => claudeDir.to_path_buf(),
        }
    }
}

/// `CLAUDE.md` y reglas: lo personal, los proyectos añadidos y los que ya tienen
/// alguno.
pub fn instructions(claudeDir: &Path, projects: &[PathBuf], notes: &[ProjectNotes]) -> Vec<DocumentGroup> {
    let main = |name: &str, path: PathBuf| Document::new(DocumentKind::Instructions, name, path);
    let mut documents = vec![main("CLAUDE.md", claudeDir.join("CLAUDE.md"))];
    documents.extend(rulesIn(claudeDir));
    let mut groups = vec![DocumentGroup { place: Place::Personal, documents }];
    let mut roots: Vec<&PathBuf> = projects.iter().collect();
    for found in notes.iter().filter(|found| !found.instructions.is_empty()) {
        if let Place::Project(root) = &found.place
            && !roots.contains(&root)
        {
            roots.push(root);
        }
    }
    for root in roots.into_iter().filter(|root| root.join(".claude") != *claudeDir) {
        let inside = root.join(".claude");
        let mut documents = vec![main("CLAUDE.md", root.join("CLAUDE.md"))];
        let nested = main(".claude/CLAUDE.md", inside.join("CLAUDE.md"));
        if nested.exists {
            // Valen los dos sitios: el que falta solo se ofrece si no hay otro.
            documents.retain(|document| document.exists);
            documents.push(nested);
        }
        documents.push(main("CLAUDE.local.md", root.join("CLAUDE.local.md")));
        documents.extend(rulesIn(&inside));
        groups.push(DocumentGroup { place: Place::Project(root.clone()), documents });
    }
    groups
}

/// Lo que Claude ha anotado por su cuenta en cada proyecto.
pub fn memories(notes: &[ProjectNotes]) -> Vec<DocumentGroup> {
    let document = |note: &Note| {
        let name = note.path.file_name().unwrap_or_default().to_string_lossy();
        Document::new(DocumentKind::Memory, &name, note.path.clone())
    };
    notes
        .iter()
        .filter(|found| !found.memory.is_empty())
        .map(|found| DocumentGroup {
            place: found.place.clone(),
            documents: found.memory.iter().map(document).collect(),
        })
        .collect()
}

/// Subagentes personales y de los proyectos añadidos. Los sitios sin ninguno
/// también salen, para poder crearlos.
pub fn agents(claudeDir: &Path, projects: &[PathBuf]) -> Vec<DocumentGroup> {
    let group = |place: Place, base: &Path| {
        let folder = base.join("agents");
        let documents = markdownIn(&folder)
            .into_iter()
            .map(|path| Document::new(DocumentKind::Agent, &relativeName(&folder, &path), path))
            .collect();
        DocumentGroup { place, documents }
    };
    let mut groups = vec![group(Place::Personal, claudeDir)];
    for root in projects {
        let inside = root.join(".claude");
        if inside != *claudeDir {
            groups.push(group(Place::Project(root.clone()), &inside));
        }
    }
    groups
}

fn rulesIn(base: &Path) -> Vec<Document> {
    let paths = rulePaths(base).into_iter();
    paths.map(|path| Document::new(DocumentKind::Rule, &relativeName(base, &path), path)).collect()
}

pub(super) fn rulePaths(base: &Path) -> Vec<PathBuf> {
    markdownIn(&base.join("rules"))
}

fn markdownIn(folder: &Path) -> Vec<PathBuf> {
    let found = files::listFiles(folder, false).unwrap_or_default().into_iter();
    found.filter(|path| files::isMarkdown(path)).map(|path| folder.join(path)).collect()
}

fn relativeName(base: &Path, path: &Path) -> String {
    path.strip_prefix(base).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

/// Índice sin las entradas que enlazan a `name`.
pub fn withoutEntry(index: &str, name: &str) -> String {
    let link = format!("]({name})");
    index
        .split_inclusive('\n')
        .filter(|line| !(line.trim_start().starts_with(['-', '*']) && line.contains(&link)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removesOnlyTheEntry() {
        let index = "# Memoria\r\n- [Uno](uno.md) — a\r\n- [Otro](otro-uno.md) — b\r\nVer [Uno](uno.md)\r\n";
        assert_eq!(withoutEntry(index, "uno.md"), index.replace("- [Uno](uno.md) — a\r\n", ""));
        assert_eq!(withoutEntry(index, "nada.md"), index);
    }

    #[test]
    fn offersWhatIsMissingAndRules() {
        let temporary = tempfile::tempdir().unwrap();
        let (claude, web) = (temporary.path().join("home/.claude"), temporary.path().join("web"));
        for path in [claude.join("rules/a/b.md"), web.join(".claude/CLAUDE.md")] {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x").unwrap();
        }
        // La carpeta del usuario no es un proyecto: repetiría lo personal.
        let projects = [temporary.path().join("home"), web];
        let groups = instructions(&claude, &projects, &[]);
        let names: Vec<Vec<(&str, bool)>> = groups
            .iter()
            .map(|group| group.documents.iter().map(|found| (found.name.as_str(), found.exists)).collect())
            .collect();
        assert_eq!(
            names,
            [
                vec![("CLAUDE.md", false), ("rules/a/b.md", true)],
                vec![(".claude/CLAUDE.md", true), ("CLAUDE.local.md", false)],
            ]
        );
    }
}
