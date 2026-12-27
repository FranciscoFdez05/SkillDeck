//! Cambios en `CLAUDE.md`, las reglas, la memoria y los subagentes, siempre con copia previa.

use std::path::PathBuf;

use super::{Level, Workspace};
use crate::core::claude::documents::{Document, DocumentKind, MEMORY_INDEX, withoutEntry};
use crate::core::claude::{agents, rules};
use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::names::validateName;
use crate::core::storage::backup::{self, Version};
use crate::core::storage::files;
use crate::core::storage::line_endings::restoreLineEndings;

impl Workspace {
    /// Contenido actual; `None` si el archivo no existe.
    pub fn readDocument(&self, document: &Document) -> CoreResult<Option<String>> {
        if document.path.exists() { files::readText(&document.path).map(Some) } else { Ok(None) }
    }

    /// `loaded` es lo que había al abrirlo. Si ya no coincide con el disco, no lo
    /// pisa salvo con `force`. Devuelve el contenido escrito.
    pub fn saveDocument(
        &self,
        document: &Document,
        loaded: Option<&str>,
        edited: &str,
        force: bool,
    ) -> CoreResult<String> {
        let contents = restoreLineEndings(loaded.unwrap_or_default(), edited);
        if !force && self.readDocument(document)?.as_deref() != loaded {
            return Err(CoreError::ChangedOnDisk);
        }
        if document.path.exists() {
            backup::save(&self.dataDir, &document.path, "edit")?;
        }
        files::writeAtomic(&document.path, contents.as_bytes())?;
        Ok(contents)
    }

    /// Regla nueva con su título. Sin `patterns`, vale para todas las sesiones.
    pub fn createRule(&self, level: &Level, name: &str, patterns: &[String]) -> CoreResult<PathBuf> {
        validateName(name)?;
        let path = self.claudeFolder(level).join("rules").join(format!("{name}.md"));
        if path.exists() {
            return Err(CoreError::AlreadyExists(path));
        }
        let text = format!("# {name}\n");
        let text = rules::withPatterns(&text, patterns).ok_or(CoreError::HeaderNotEditable)?;
        files::writeAtomic(&path, text.as_bytes())?;
        Ok(path)
    }

    /// Subagente nuevo, con unas instrucciones iniciales para completarlas.
    pub fn createAgent(
        &self,
        level: &Level,
        name: &str,
        description: &str,
        readOnly: bool,
        body: &str,
    ) -> CoreResult<PathBuf> {
        validateName(name)?;
        let base = self.claudeFolder(level);
        // Cuenta el nombre de la cabecera, no el del archivo: con dos iguales solo se carga uno.
        if let Some(other) = agents::find(&base).into_iter().find(|agent| agent.name == name) {
            return Err(CoreError::AlreadyExists(other.path));
        }
        let path = base.join("agents").join(format!("{name}.md"));
        if path.exists() {
            return Err(CoreError::AlreadyExists(path));
        }
        files::writeAtomic(&path, agents::template(name, description, readOnly, body).as_bytes())?;
        Ok(path)
    }

    pub(super) fn claudeFolder(&self, level: &Level) -> PathBuf {
        match level {
            Level::Personal => self.claudeDir.clone(),
            Level::Project(root) => root.join(".claude"),
        }
    }

    /// Lo manda a la papelera. Si es una nota de la memoria, quita también su
    /// entrada del índice, para que Claude no busque un archivo que ya no está.
    pub fn deleteDocument(&self, document: &Document) -> CoreResult<()> {
        if files::isLink(&document.path) {
            return Err(CoreError::Linked(document.path.clone()));
        }
        backup::save(&self.dataDir, &document.path, "delete")?;
        (self.trash)(&document.path).map_err(CoreError::Trash)?;
        if document.kind != DocumentKind::Memory || document.isMemoryIndex() {
            return Ok(());
        }
        self.removeFromIndex(document).map_err(|error| CoreError::Partial(Box::new(error)))
    }

    fn removeFromIndex(&self, document: &Document) -> CoreResult<()> {
        let index = document.path.with_file_name(MEMORY_INDEX);
        if !index.exists() {
            return Ok(());
        }
        let text = files::readText(&index)?;
        let name = document.path.file_name().unwrap_or_default().to_string_lossy();
        let changed = withoutEntry(&text, &name);
        if changed == text {
            return Ok(());
        }
        backup::save(&self.dataDir, &index, "edit")?;
        files::writeAtomic(&index, changed.as_bytes())
    }

    pub fn documentHistory(&self, document: &Document) -> Vec<Version> {
        backup::history(&self.dataDir, &document.path)
    }
}
