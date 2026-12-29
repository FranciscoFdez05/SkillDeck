//! Skills en archivos `.zip` o en un solo archivo de texto. El contenido se lee entero en memoria, con
//! límites, y se revisa antes de escribir nada: lo que se enseña es
//! exactamente lo que se importa. Aquí no se ejecuta ni se extrae nada.

use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::draft;
use crate::core::skill::frontmatter;
use crate::core::skill::names::validateName;

mod names;
mod risks;

pub(crate) use risks::find as findRisks;
pub use risks::{Risk, RiskKind};

pub const MAX_FILES: usize = 1000;
pub const MAX_BYTES: u64 = 50 * 1024 * 1024;
pub(crate) const MAIN_FILE: &str = "SKILL.md";

/// Lo más que se acepta leer de un `.zip`.
pub(crate) struct Limits {
    pub files: usize,
    pub bytes: u64,
    pub depth: usize,
    pub pathChars: usize,
}

const SKILL_LIMITS: Limits = Limits { files: MAX_FILES, bytes: MAX_BYTES, depth: 12, pathChars: 180 };
/// La copia de todas las skills reúne muchas y añade carpetas a sus rutas.
pub(crate) const BACKUP_LIMITS: Limits =
    Limits { files: 20_000, bytes: 500 * 1024 * 1024, depth: 40, pathChars: 400 };

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageProblem {
    /// Ni `.zip` ni `.md` ni `.txt`.
    Unsupported,
    NotText,
    NotZip,
    /// Con el máximo de bytes.
    TooBig(u64),
    /// Con el máximo de archivos.
    TooManyFiles(usize),
    Encrypted,
    /// Rutas que saldrían de la carpeta o que Windows no admite.
    UnsafePath(String),
    Repeated(String),
    LinkInside(String),
    NoSkill,
    SeveralSkills,
    /// No es una copia de todas las skills.
    NotBackup,
}

impl From<PackageProblem> for CoreError {
    fn from(problem: PackageProblem) -> Self {
        Self::Package(problem)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageFile {
    /// Ruta dentro de la skill, siempre con `/`.
    pub path: String,
    pub contents: Vec<u8>,
}

impl PackageFile {
    /// Texto del archivo, o `None` si es binario.
    pub fn text(&self) -> Option<&str> {
        std::str::from_utf8(&self.contents).ok().filter(|text| !text.contains('\0'))
    }
}

/// Skill leída de un archivo y todavía sin importar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub files: Vec<PackageFile>,
    /// Lo que hay fuera de la carpeta de la skill, que no se importa.
    pub ignored: Vec<String>,
    pub risks: Vec<Risk>,
    /// La que trae la skill o, si no tiene, una propuesta.
    pub description: String,
    /// La cabecera no es YAML válido, así que no se puede completar.
    pub invalidHeader: bool,
    /// Nombre propuesto; vacío si ninguno vale.
    pub name: String,
    /// Viene de un `.zip` con la carpeta entera, no de un solo archivo de texto.
    pub wholeFolder: bool,
}

pub fn read(path: &Path) -> CoreResult<Package> {
    let extension = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if !["zip", "md", "txt"].contains(&extension.as_str()) {
        return Err(PackageProblem::Unsupported.into());
    }
    let size = std::fs::metadata(path).map_err(|e| CoreError::io(path, e))?.len();
    if size > MAX_BYTES {
        return Err(PackageProblem::TooBig(MAX_BYTES).into());
    }
    let bytes = std::fs::read(path).map_err(|e| CoreError::io(path, e))?;
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    if extension == "zip" {
        return Ok(parse(&bytes, &stem)?);
    }
    // Un `SKILL.md` suelto se llama como la carpeta en la que estaba.
    let folder = path.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy();
    let title = if stem.eq_ignore_ascii_case("skill") { folder } else { stem };
    Ok(single(bytes, &title)?)
}

/// Un archivo de texto pasa a ser el `SKILL.md` de una skill nueva.
fn single(contents: Vec<u8>, title: &str) -> Result<Package, PackageProblem> {
    let main = PackageFile { path: MAIN_FILE.to_owned(), contents };
    let text = main.text().ok_or(PackageProblem::NotText)?;
    let name = draft::proposeName(text).unwrap_or_else(|| draft::nameFrom(title));
    Ok(describe(name, vec![main], Vec::new(), false))
}

fn describe(name: String, files: Vec<PackageFile>, ignored: Vec<String>, wholeFolder: bool) -> Package {
    let main = files[0].text().unwrap_or_default();
    Package {
        risks: findRisks(&files),
        description: draft::proposeDescription(main),
        invalidHeader: frontmatter::readMetadata(main).invalid,
        name,
        files,
        ignored,
        wholeFolder,
    }
}

fn parse(bytes: &[u8], zipName: &str) -> Result<Package, PackageProblem> {
    let entries = unpack(bytes, &SKILL_LIMITS)?;
    let root = findRoot(&entries)?;
    let mut files = Vec::new();
    let mut ignored = Vec::new();
    for entry in entries {
        match entry.path.strip_prefix(&root) {
            Some(inside) => files.push(PackageFile { path: inside.to_owned(), contents: entry.contents }),
            None => ignored.push(entry.path),
        }
    }
    files.sort_by_cached_key(|file| (file.path != MAIN_FILE, file.path.to_lowercase()));
    let main = files[0].text().ok_or(PackageProblem::NoSkill)?;
    let metadata = frontmatter::readMetadata(main);
    let folder = root.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let name = [folder, metadata.name.as_deref().unwrap_or_default(), zipName]
        .into_iter()
        .find(|name| validateName(name).is_ok())
        .unwrap_or_default()
        .to_owned();
    Ok(describe(name, files, ignored, true))
}

/// Lee todos los archivos. Basta una entrada peligrosa para rechazar el `.zip`.
pub(crate) fn unpack(bytes: &[u8], limits: &Limits) -> Result<Vec<PackageFile>, PackageProblem> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| PackageProblem::NotZip)?;
    if archive.len() > limits.files {
        return Err(PackageProblem::TooManyFiles(limits.files));
    }
    let mut files = Vec::new();
    let mut known = names::KnownPaths::default();
    let mut remaining = limits.bytes;
    for index in 0..archive.len() {
        let raw = archive.by_index_raw(index).map_err(|_| PackageProblem::NotZip)?;
        if raw.encrypted() {
            return Err(PackageProblem::Encrypted);
        }
        let rawName = || String::from_utf8_lossy(raw.name_raw()).into_owned();
        let original = raw.name().map_err(|_| PackageProblem::UnsafePath(rawName()))?.into_owned();
        // Tipo de archivo de Unix: solo valen archivos y carpetas normales.
        let isSpecial =
            raw.unix_mode().is_some_and(|mode| ![0, 0o100_000, 0o040_000].contains(&(mode & 0o170_000)));
        if raw.is_symlink() || isSpecial {
            return Err(PackageProblem::LinkInside(original));
        }
        drop(raw);
        let isFolder = original.ends_with(['/', '\\']);
        let path = names::cleanPath(&original, limits)
            .ok_or_else(|| PackageProblem::UnsafePath(original.clone()))?;
        if !known.add(&path, isFolder) {
            return Err(PackageProblem::Repeated(original));
        }
        if isFolder {
            continue;
        }
        // El tamaño que declara el `.zip` puede ser falso: se cuenta lo leído.
        let mut contents = Vec::new();
        let file = archive.by_index(index).map_err(|_| PackageProblem::NotZip)?;
        file.take(remaining + 1).read_to_end(&mut contents).map_err(|_| PackageProblem::NotZip)?;
        remaining =
            remaining.checked_sub(contents.len() as u64).ok_or(PackageProblem::TooBig(limits.bytes))?;
        files.push(PackageFile { path, contents });
    }
    Ok(files)
}

/// Carpeta del `SKILL.md` menos profundo, con `/` final o vacía.
fn findRoot(files: &[PackageFile]) -> Result<String, PackageProblem> {
    let mut roots: Vec<&str> = files
        .iter()
        .filter_map(|file| file.path.strip_suffix(MAIN_FILE))
        .filter(|root| root.is_empty() || root.ends_with('/'))
        .filter(|root| !root.starts_with("__MACOSX/"))
        .collect();
    roots.sort_by_key(|root| root.matches('/').count());
    match roots[..] {
        [] => Err(PackageProblem::NoSkill),
        [first, second, ..] if first.matches('/').count() == second.matches('/').count() => {
            Err(PackageProblem::SeveralSkills)
        }
        [first, ..] => Ok(first.to_owned()),
    }
}

/// Crea un `.zip` con los archivos dentro de una carpeta llamada `name`.
pub fn build(name: &str, files: &[(PathBuf, Vec<u8>)]) -> std::io::Result<Vec<u8>> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (path, contents) in files {
        let path = path.to_string_lossy().replace('\\', "/");
        writer.start_file(format!("{name}/{path}"), options)?;
        writer.write_all(contents)?;
    }
    Ok(writer.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKILL: &str = "---\nname: notas\ndescription: Ordena notas.\n---\nHola\n";

    /// `.zip` sin las comprobaciones de nombres de la biblioteca.
    fn zip(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in entries {
            writer.start_file(*name, SimpleFileOptions::default()).unwrap();
            writer.write_all(text.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn findsTheSkillAndSeparatesTheRest() {
        let bytes = zip(&[
            ("repo/README.md", "x"),
            ("repo/notas/SKILL.md", SKILL),
            ("repo/notas/docs/SKILL.md", "otra"),
            ("__MACOSX/SKILL.md", "x"),
        ]);
        let package = parse(&bytes, "descarga").unwrap();
        let paths: Vec<&str> = package.files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["SKILL.md", "docs/SKILL.md"]);
        assert_eq!(package.ignored, ["repo/README.md", "__MACOSX/SKILL.md"]);
        assert_eq!((package.name.as_str(), package.description.as_str()), ("notas", "Ordena notas."));
        assert_eq!(parse(&zip(&[("SKILL.md", "Hola")]), "mi-skill").unwrap().name, "mi-skill");
        assert_eq!(parse(&zip(&[("SKILL.md", "Hola")]), "Mi skill (1)").unwrap().name, "");
    }

    #[test]
    fn readsLooseTextFiles() {
        let temporary = tempfile::tempdir().unwrap();
        let write = |path: &str, contents: &[u8]| {
            let path = temporary.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, contents).unwrap();
            read(&path)
        };
        let package = write("Mis Notas.txt", b"Ordena notas.\n!`git status`\n").unwrap();
        assert_eq!((package.name.as_str(), package.description.as_str()), ("mis-notas", "Ordena notas."));
        assert_eq!(package.files[0].path, "SKILL.md");
        assert_eq!(package.risks[0].kind, RiskKind::AutoCommand("git status".into()));
        assert_eq!(write("resumen/SKILL.md", b"Hola").unwrap().name, "resumen");
        assert_eq!(write("otra.md", SKILL.as_bytes()).unwrap().name, "notas");
        assert!(write("rota.md", b"---\na: b: c\n---\n").unwrap().invalidHeader);
        let problem = |result: CoreResult<Package>| match result {
            Err(CoreError::Package(problem)) => problem,
            other => panic!("{other:?}"),
        };
        assert_eq!(problem(write("a.md", b"\xff\xfeH\0")), PackageProblem::NotText);
        assert_eq!(problem(write("a.exe", b"MZ")), PackageProblem::Unsupported);
        assert_eq!(problem(read(temporary.path())), PackageProblem::Unsupported);
    }

    #[test]
    fn rejectsDangerousArchives() {
        for bad in
            ["../x.md", "a/../../x", "/x", "C:/x", "C:x", "..\\x", "a/con.txt", "x.md:oculto", "x ", "//s/x"]
        {
            let result = parse(&zip(&[("SKILL.md", SKILL), (bad, "x")]), "a");
            assert!(matches!(result, Err(PackageProblem::UnsafePath(_))), "{bad}: {result:?}");
        }
        let repeated = parse(&zip(&[("SKILL.md", SKILL), ("a.md", "1"), ("A.md", "2")]), "a");
        assert_eq!(repeated, Err(PackageProblem::Repeated("A.md".into())));
        let both = parse(&zip(&[("SKILL.md", SKILL), ("a", "1"), ("a/b", "2")]), "a");
        assert_eq!(both, Err(PackageProblem::Repeated("a/b".into())));
        assert_eq!(parse(b"nada", "a"), Err(PackageProblem::NotZip));
        assert_eq!(parse(&zip(&[("a.md", "x")]), "a"), Err(PackageProblem::NoSkill));
        let several = zip(&[("a/SKILL.md", SKILL), ("b/SKILL.md", SKILL)]);
        assert_eq!(parse(&several, "a"), Err(PackageProblem::SeveralSkills));
        let mut writer = ZipWriter::new(Cursor::new(zip(&[("SKILL.md", SKILL)])));
        writer = ZipWriter::new(Cursor::new(writer.finish().unwrap().into_inner()));
        writer.add_symlink("enlace", "C:/Windows", SimpleFileOptions::default()).unwrap();
        let linked = parse(&writer.finish().unwrap().into_inner(), "a");
        assert_eq!(linked, Err(PackageProblem::LinkInside("enlace".into())));
    }

    #[test]
    fn stopsZipBombs() {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer.start_file("SKILL.md", options).unwrap();
        let block = vec![b'a'; 1024 * 1024];
        for _ in 0..=MAX_BYTES / (1024 * 1024) {
            writer.write_all(&block).unwrap();
        }
        let bytes = writer.finish().unwrap().into_inner();
        assert!(bytes.len() < 1024 * 1024);
        assert_eq!(parse(&bytes, "a"), Err(PackageProblem::TooBig(MAX_BYTES)));
        let names: Vec<String> = (0..=MAX_FILES).map(|index| format!("{index}")).collect();
        let many: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "")).collect();
        assert_eq!(parse(&zip(&many), "a"), Err(PackageProblem::TooManyFiles(MAX_FILES)));
    }

    #[test]
    fn whatIsBuiltCanBeRead() {
        let files =
            [(PathBuf::from("SKILL.md"), SKILL.into()), (Path::new("ref").join("ñ.md"), b"x".to_vec())];
        let package = parse(&build("notas", &files).unwrap(), "z").unwrap();
        assert_eq!(package.name, "notas");
        assert_eq!(package.files[1], PackageFile { path: "ref/ñ.md".into(), contents: b"x".to_vec() });
    }
}
