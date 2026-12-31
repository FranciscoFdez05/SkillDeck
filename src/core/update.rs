//! Busca, descarga e instala versiones nuevas. Solo se conecta cuando se lo
//! piden o si se ha activado la búsqueda al abrir.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::claude::assistant::{AssistantError, Job};
use super::claude::process::communicate;

pub const RELEASES_PAGE: &str = "https://github.com/FranciscoFdez05/SkillDeck/releases/latest";
const DOWNLOADS: &str = "https://github.com/FranciscoFdez05/SkillDeck/releases/download";
const TIMEOUT: Duration = Duration::from_secs(30);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    /// No se pudo consultar, con el detalle que haya.
    Failed(String),
    /// GitHub no tiene ninguna versión publicada.
    NoRelease,
    Unreadable,
}

/// Número de la última versión publicada.
pub type CheckFn = fn() -> Result<String, UpdateError>;

/// Cómo está puesto SkillDeck en este equipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    Installed,
    Portable,
}

impl Edition {
    /// `None` si no se puede actualizar solo, como al compilarlo desde el código.
    pub fn current() -> Option<Self> {
        if cfg!(feature = "portable") {
            return Some(Self::Portable);
        }
        // El desinstalador solo está junto al programa si lo puso el instalador.
        let exe = std::env::current_exe().ok()?;
        exe.with_file_name("unins000.exe").is_file().then_some(Self::Installed)
    }

    /// Nombre del archivo en la release, el que le da `scripts/package.ps1`.
    fn fileName(self, version: &str) -> String {
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else if cfg!(target_arch = "x86") {
            "x86"
        } else {
            "x64"
        };
        let kind = if self == Self::Installed { "setup" } else { "portable" };
        format!("SkillDeck-{version}-win-{arch}-{kind}.exe")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallError {
    Download(String),
    /// Lo descargado no coincide con `SHA256SUMS`.
    Corrupted,
    Install(String),
}

/// Descarga una versión en una carpeta y devuelve el archivo.
pub type DownloadFn = fn(Edition, &str, &Path, &AtomicBool) -> Result<PathBuf, InstallError>;
/// Pone en marcha el archivo descargado. Después hay que cerrar SkillDeck.
pub type InstallFn = fn(Edition, &Path) -> io::Result<()>;
/// Descarga en marcha. Al soltarla se cancela.
pub type Download = Job<Result<PathBuf, InstallError>>;

/// Usa los programas que trae Windows: `curl` ya sabe de certificados y proxies.
fn systemProgram(name: &str) -> Result<Command, String> {
    std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32").join(name))
        .filter(|path| path.is_file())
        .map(Command::new)
        .ok_or_else(|| name.to_owned())
}

fn curl() -> Result<Command, String> {
    let mut command = systemProgram("curl.exe")?;
    // `-q` va primero: así no se lee la configuración de curl del usuario.
    command.args(["-q", "--silent", "--show-error", "--fail", "--location", "--proto", "=https"]);
    Ok(command)
}

/// Devuelve la salida y los errores.
fn run(command: Command, timeout: Duration, cancelled: &AtomicBool) -> Result<(String, String), String> {
    communicate(command, String::new(), timeout, cancelled).map_err(|error| match error {
        AssistantError::Failed(detail) => detail,
        _ => String::new(),
    })
}

pub fn latestVersion() -> Result<String, UpdateError> {
    let mut command = curl().map_err(UpdateError::Failed)?;
    // La página, y no la API, que limita las consultas de cada dirección IP.
    command.args(["--head", "--max-time", "20", "--output", "NUL"]).args([
        "--write-out",
        "%{url_effective}",
        RELEASES_PAGE,
    ]);
    let (output, errors) = run(command, TIMEOUT, &AtomicBool::new(false)).map_err(UpdateError::Failed)?;
    parse(&output, &errors)
}

/// Descarga en otro hilo. `onFinish` avisa a la interfaz.
pub fn startDownload(
    download: DownloadFn,
    edition: Edition,
    version: String,
    dataDir: &Path,
    onFinish: impl FnOnce() + Send + 'static,
) -> Download {
    let folder = downloadsDir(dataDir);
    Job::start(move |cancelled| Ok(download(edition, &version, &folder, cancelled)), onFinish)
}

fn downloadsDir(dataDir: &Path) -> PathBuf {
    dataDir.join("updates")
}

pub fn download(
    edition: Edition,
    version: &str,
    folder: &Path,
    cancelled: &AtomicBool,
) -> Result<PathBuf, InstallError> {
    let name = edition.fileName(version);
    let path = folder.join(&name);
    fs::create_dir_all(folder).map_err(|error| InstallError::Download(error.to_string()))?;
    let sums = fetch(&format!("{DOWNLOADS}/v{version}/SHA256SUMS"), None, folder, cancelled)?;
    let expected = sumOf(&sums, &name).ok_or(InstallError::Corrupted)?;
    fetch(&format!("{DOWNLOADS}/v{version}/{name}"), Some(&name), folder, cancelled)?;
    let mut command = systemProgram("certutil.exe").map_err(InstallError::Download)?;
    command.current_dir(folder).args(["-hashfile", &name, "SHA256"]);
    let (output, _) = run(command, TIMEOUT, cancelled).map_err(InstallError::Download)?;
    if hashIn(&output).as_deref() != Some(expected.as_str()) {
        let _ = fs::remove_file(&path);
        return Err(InstallError::Corrupted);
    }
    Ok(path)
}

/// Guarda `address` en `file`, dentro de `folder`, o devuelve su texto.
fn fetch(
    address: &str,
    file: Option<&str>,
    folder: &Path,
    cancelled: &AtomicBool,
) -> Result<String, InstallError> {
    let mut command = curl().map_err(InstallError::Download)?;
    // Con la carpeta como actual, curl no recibe rutas con acentos.
    command.current_dir(folder).args(["--connect-timeout", "20"]);
    if let Some(file) = file {
        command.args(["--output", file]);
    }
    command.arg(address);
    let (output, errors) = run(command, DOWNLOAD_TIMEOUT, cancelled).map_err(InstallError::Download)?;
    let errors = errors.trim();
    if errors.is_empty() {
        Ok(output)
    } else {
        Err(InstallError::Download(errors.chars().take(300).collect()))
    }
}

/// Hash de `name` en `SHA256SUMS`.
fn sumOf(sums: &str, name: &str) -> Option<String> {
    sums.lines()
        .filter_map(|line| line.split_once("  "))
        .find(|(_, file)| file.trim() == name)
        .and_then(|(hash, _)| hashIn(hash))
}

/// El texto que rodea al hash en la respuesta de `certutil` depende del idioma.
fn hashIn(text: &str) -> Option<String> {
    text.lines()
        .map(|line| line.split_whitespace().collect::<String>().to_lowercase())
        .find(|line| line.len() == 64 && line.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

pub fn install(edition: Edition, file: &Path) -> io::Result<()> {
    if edition == Edition::Installed {
        // `relaunch` lo entiende `installer/SkillDeck.iss`: vuelve a abrir el programa.
        return Command::new(file)
            .args(["/SILENT", "/NORESTART", "/CLOSEAPPLICATIONS", "/relaunch=1"])
            .spawn()
            .map(|_| ());
    }
    let exe = std::env::current_exe()?;
    replaceProgram(&exe, file)?;
    let opened = Command::new(&exe).args(std::env::args_os().skip(1)).spawn();
    if opened.is_err() {
        let _ = fs::rename(oldProgram(&exe), &exe);
    }
    opened.map(|_| ())
}

fn oldProgram(exe: &Path) -> PathBuf {
    exe.with_extension("exe.old")
}

/// Windows no deja sobrescribir un programa abierto, pero sí cambiarle el nombre.
fn replaceProgram(exe: &Path, new: &Path) -> io::Result<()> {
    let (old, copy) = (oldProgram(exe), exe.with_extension("exe.new"));
    let result = fs::copy(new, &copy).and_then(|_| fs::rename(exe, &old)).and_then(|()| {
        fs::rename(&copy, exe).inspect_err(|_| {
            let _ = fs::rename(&old, exe);
        })
    });
    if result.is_err() {
        let _ = fs::remove_file(&copy);
    }
    result
}

/// Retira lo que dejó la última actualización. Va en otro hilo y lo reintenta:
/// la versión anterior o el instalador pueden tardar un poco en cerrarse.
pub fn cleanUp(dataDir: &Path) {
    let downloads = downloadsDir(dataDir);
    let old = std::env::current_exe().ok().filter(|_| cfg!(feature = "portable")).map(|exe| oldProgram(&exe));
    std::thread::spawn(move || {
        for _ in 0..10 {
            let _ = fs::remove_dir_all(&downloads);
            if let Some(old) = &old {
                let _ = fs::remove_file(old);
            }
            if !downloads.exists() && !old.as_ref().is_some_and(|old| old.exists()) {
                return;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

/// `address` es la página a la que lleva la última versión: `.../releases/tag/v1.2.3`.
/// Sin ninguna publicada, GitHub se queda en la lista.
fn parse(address: &str, errors: &str) -> Result<String, UpdateError> {
    let detail = errors.trim();
    if detail.contains("error: 404") {
        return Err(UpdateError::NoRelease);
    }
    if !detail.is_empty() {
        return Err(UpdateError::Failed(detail.chars().take(300).collect()));
    }
    let address = address.trim();
    if address.ends_with("/releases") {
        return Err(UpdateError::NoRelease);
    }
    let tag = address.rsplit_once("/releases/tag/").map(|(_, tag)| tag.trim_start_matches('v'));
    tag.filter(|version| numbers(version).is_some()).map(str::to_owned).ok_or(UpdateError::Unreadable)
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.split('.').map(|part| part.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

pub fn isNewer(version: &str, current: &str) -> bool {
    numbers(version).zip(numbers(current)).is_some_and(|(version, current)| version > current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readsAndComparesVersions() {
        let page = |end: &str| format!("https://github.com/x/SkillDeck/releases{end}");
        assert_eq!(parse(&page("/tag/v0.10.0"), ""), Ok("0.10.0".into()));
        assert_eq!(parse(&page(""), ""), Err(UpdateError::NoRelease));
        for bad in ["", "https://github.com/login", &page("/tag/nightly")] {
            assert_eq!(parse(bad, ""), Err(UpdateError::Unreadable), "{bad}");
        }
        let missing = "curl: (22) The requested URL returned error: 404";
        assert_eq!(parse(&page("/latest"), missing), Err(UpdateError::NoRelease));
        assert_eq!(parse(&page("/latest"), "sin red\n"), Err(UpdateError::Failed("sin red".into())));
        assert!(isNewer("0.10.0", "0.9.9") && isNewer("1.0.0", "0.10.0"));
        assert!(!isNewer("0.8.0", "0.8.0") && !isNewer("0.7.9", "0.8.0"));
    }

    #[test]
    fn findsTheHashOfEachFile() {
        let (first, second) = ("a1".repeat(32), "b2".repeat(32));
        let sums = format!("{first}  uno.exe\n{second}  dos.exe\n");
        assert_eq!(sumOf(&sums, "dos.exe"), Some(second.clone()));
        assert_eq!(sumOf(&sums, "tres.exe"), None);
        assert_eq!(sumOf("corto  uno.exe\n", "uno.exe"), None);
        let answer = format!("Hash SHA256 de uno.exe:\r\n{}\r\nCertUtil: correcto\r\n", first.to_uppercase());
        assert_eq!(hashIn(&answer), Some(first));
        assert_eq!(hashIn("CertUtil: error"), None);
    }

    #[test]
    fn replacesThePortableProgram() {
        let temporary = tempfile::tempdir().unwrap();
        let exe = temporary.path().join("SkillDeck-1.0.0-win-x64-portable.exe");
        let new = temporary.path().join("nueva.exe");
        fs::write(&exe, "vieja").unwrap();
        assert!(replaceProgram(&exe, &new).is_err());
        assert_eq!(fs::read_to_string(&exe).unwrap(), "vieja", "sin la nueva, la actual sigue ahí");
        fs::write(&new, "nueva").unwrap();
        // La de una actualización anterior no estorba.
        fs::write(oldProgram(&exe), "antigua").unwrap();
        replaceProgram(&exe, &new).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "nueva");
        assert_eq!(fs::read_to_string(oldProgram(&exe)).unwrap(), "vieja");
        assert!(!exe.with_extension("exe.new").exists());
    }

    /// Descarga de GitHub de verdad, sin instalar nada.
    #[test]
    #[ignore = "usa la red"]
    fn realGitHubDownloads() {
        let temporary = tempfile::tempdir().unwrap();
        let folder = temporary.path().join("descargas ñ 日本");
        let version = latestVersion().unwrap();
        for edition in [Edition::Installed, Edition::Portable] {
            let path = download(edition, &version, &folder, &AtomicBool::new(false)).unwrap();
            assert!(fs::read(path).unwrap().starts_with(b"MZ"));
        }
        let missing = download(Edition::Portable, "0.0.1", &folder, &AtomicBool::new(false));
        assert!(matches!(missing, Err(InstallError::Download(_))), "{missing:?}");
    }

    /// Consulta GitHub de verdad: `cargo test -- --ignored realGitHubAnswers`.
    #[test]
    #[ignore = "usa la red"]
    fn realGitHubAnswers() {
        let answer = latestVersion();
        println!("{answer:?}");
        assert!(matches!(answer, Ok(_) | Err(UpdateError::NoRelease)), "{answer:?}");
    }
}
