//! Operaciones de disco compartidas.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::error::{CoreError, CoreResult};

pub fn readText(path: &Path) -> CoreResult<String> {
    let bytes = fs::read(path).map_err(|e| CoreError::io(path, e))?;
    String::from_utf8(bytes).map_err(|_| CoreError::NotUtf8)
}

/// Escribe en un temporal de la misma carpeta y lo renombra, para no dejar
/// nunca un archivo a medias. Si `path` es un enlace, conserva el enlace.
pub fn writeAtomic(path: &Path, contents: &[u8]) -> CoreResult<()> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let parent = real.parent().ok_or_else(|| CoreError::OutsideRoot(path.to_path_buf()))?;
    fs::create_dir_all(parent).map_err(|e| CoreError::io(parent, e))?;
    let fileName = real.file_name().unwrap_or_default().to_string_lossy();
    let temporary = parent.join(format!(".{fileName}.skilldeck-{}.tmp", std::process::id()));
    let result = fs::write(&temporary, contents).and_then(|()| fs::rename(&temporary, &real));
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(CoreError::io(path, error));
    }
    Ok(())
}

/// Enlaces simbólicos y uniones de Windows.
pub fn isLink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const REPARSE_POINT: u32 = 0x400;
            // OneDrive también usa puntos de reanálisis; `read_link` los distingue.
            metadata.file_attributes() & REPARSE_POINT != 0 && fs::read_link(path).is_ok()
        }
        #[cfg(not(windows))]
        metadata.file_type().is_symlink()
    })
}

/// Copia un archivo o una carpeta a un destino que no existe. No sigue enlaces
/// internos: falla si `strict`, o los omite si no.
pub fn copyTree(source: &Path, destination: &Path, strict: bool) -> CoreResult<()> {
    if fs::symlink_metadata(destination).is_ok() {
        return Err(CoreError::AlreadyExists(destination.to_path_buf()));
    }
    let parent = destination.parent().unwrap_or(destination);
    fs::create_dir_all(parent).map_err(|e| CoreError::io(parent, e))?;
    let result = copyInto(source, destination, strict);
    if result.is_err() {
        // El destino lo hemos creado nosotros, así que se puede retirar.
        let _ = if destination.is_dir() {
            fs::remove_dir_all(destination)
        } else {
            fs::remove_file(destination)
        };
    }
    result
}

fn copyInto(source: &Path, destination: &Path, strict: bool) -> CoreResult<()> {
    if !source.is_dir() {
        fs::copy(source, destination).map_err(|e| CoreError::io(source, e))?;
        return Ok(());
    }
    fs::create_dir(destination).map_err(|e| CoreError::io(destination, e))?;
    for entry in fs::read_dir(source).map_err(|e| CoreError::io(source, e))? {
        let path = entry.map_err(|e| CoreError::io(source, e))?.path();
        if isLink(&path) {
            if strict {
                return Err(CoreError::Linked(path));
            }
            continue;
        }
        copyInto(&path, &destination.join(path.file_name().unwrap_or_default()), strict)?;
    }
    Ok(())
}

/// Comprueba que `path` queda dentro de `root` sin usar `..`.
pub fn ensureInside(root: &Path, path: &Path) -> CoreResult<()> {
    let outside = || CoreError::OutsideRoot(path.to_path_buf());
    let relative = path.strip_prefix(root).map_err(|_| outside())?;
    let safe = relative.components().all(|part| matches!(part, Component::Normal(_)));
    if safe && relative.components().next().is_some() { Ok(()) } else { Err(outside()) }
}

/// Aplica al texto editado (con `\n`) los finales de línea del original. Las
/// líneas sin cambios conservan el suyo aunque el archivo los mezcle.
pub fn restoreLineEndings(original: &str, edited: &str) -> String {
    if !original.contains('\r') {
        return edited.to_owned();
    }
    let normalized = original.replace("\r\n", "\n");
    if normalized == edited {
        return original.to_owned();
    }
    let originalLines: Vec<&str> = original.split_inclusive('\n').collect();
    let crlfCount = originalLines.iter().filter(|line| line.ends_with("\r\n")).count();
    let mainEnding = if crlfCount * 2 >= originalLines.len() { "\r\n" } else { "\n" };
    let diff = similar::TextDiff::from_lines(normalized.as_str(), edited);
    let mut result = String::with_capacity(original.len().max(edited.len()));
    for change in diff.iter_all_changes() {
        match (change.tag(), change.old_index()) {
            (similar::ChangeTag::Equal, Some(index)) => result.push_str(originalLines[index]),
            (similar::ChangeTag::Insert, _) => {
                let value: &str = change.value();
                match value.strip_suffix('\n') {
                    Some(line) => {
                        result.push_str(line);
                        result.push_str(mainEnding);
                    }
                    None => result.push_str(value),
                }
            }
            _ => {}
        }
    }
    result
}

/// Ruta con `~` en lugar de la carpeta del usuario.
pub fn displayPath(path: &Path, home: Option<&PathBuf>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) => format!("~/{}", rest.display()).replace('\\', "/"),
        None => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keepsLineEndings() {
        let mixed = "a\r\nb\nc\r\n";
        assert_eq!(restoreLineEndings(mixed, "a\nb\nc\n"), mixed);
        assert_eq!(restoreLineEndings(mixed, "a\nb\nnueva\nc\n"), "a\r\nb\nnueva\r\nc\r\n");
        assert_eq!(restoreLineEndings("a\nb\n", "a\nx\n"), "a\nx\n");
        assert_eq!(restoreLineEndings("a\r\nb", "a\nb\nc"), "a\r\nb\r\nc");
    }

    #[test]
    fn detectsPathsOutsideRoot() {
        let root = Path::new("raiz");
        assert!(ensureInside(root, &root.join("a").join("b")).is_ok());
        assert!(ensureInside(root, &root.join("..").join("b")).is_err());
        assert!(ensureInside(root, root).is_err());
        assert!(ensureInside(root, Path::new("otra")).is_err());
    }

    #[test]
    fn copyNeverOverwritesAndCleansUp() {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("a");
        fs::create_dir_all(source.join("sub")).unwrap();
        fs::write(source.join("sub/x.txt"), "x").unwrap();
        let destination = temporary.path().join("b");
        copyTree(&source, &destination, true).unwrap();
        assert_eq!(fs::read(destination.join("sub/x.txt")).unwrap(), b"x");
        assert!(matches!(copyTree(&source, &destination, true), Err(CoreError::AlreadyExists(_))));
        assert!(destination.join("sub/x.txt").exists());
    }
}
