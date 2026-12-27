//! Comprueba si hay una versión nueva. Solo se conecta cuando se lo piden.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::claude::assistant::AssistantError;
use super::claude::process::communicate;

pub const RELEASES_PAGE: &str = "https://github.com/FranciscoFdez05/SkillDeck/releases/latest";
const TIMEOUT: Duration = Duration::from_secs(30);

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

/// Usa el `curl` que trae Windows, que ya sabe de certificados y proxies.
pub fn latestVersion() -> Result<String, UpdateError> {
    let program = std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32").join("curl.exe"))
        .filter(|path| path.is_file())
        .ok_or_else(|| UpdateError::Failed("curl.exe".to_owned()))?;
    let mut command = Command::new(program);
    // `-q` va primero: así no se lee la configuración de curl del usuario.
    // La página, y no la API, que limita las consultas de cada dirección IP.
    command
        .args(["-q", "--silent", "--show-error", "--fail", "--head", "--location"])
        .args(["--proto", "=https", "--max-time", "20", "--output", "NUL"])
        .args(["--write-out", "%{url_effective}", RELEASES_PAGE]);
    match communicate(command, String::new(), TIMEOUT, &AtomicBool::new(false)) {
        Ok((output, errors)) => parse(&output, &errors),
        Err(AssistantError::Failed(detail)) => Err(UpdateError::Failed(detail)),
        Err(_) => Err(UpdateError::Failed(String::new())),
    }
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

    /// Consulta GitHub de verdad: `cargo test -- --ignored realGitHubAnswers`.
    #[test]
    #[ignore = "usa la red"]
    fn realGitHubAnswers() {
        let answer = latestVersion();
        println!("{answer:?}");
        assert!(matches!(answer, Ok(_) | Err(UpdateError::NoRelease)), "{answer:?}");
    }
}
