//! Ejecución del Claude Code instalado, sin ventana y con límite de tiempo.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::assistant::AssistantError;

/// Envía `input` y espera a que termine. Devuelve la salida y los errores.
pub(in crate::core) fn communicate(
    mut command: Command,
    input: String,
    timeout: Duration,
    cancelled: &AtomicBool,
) -> Result<(String, String), AssistantError> {
    let failed = |error: std::io::Error| AssistantError::Failed(error.to_string());
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    hideConsole(&mut command);
    let mut child = command.spawn().map_err(failed)?;
    if let Some(mut stdin) = child.stdin.take() {
        thread::spawn(move || {
            let _ = stdin.write_all(input.as_bytes());
        });
    }
    let output = child.stdout.take().map(readAll);
    let errors = child.stderr.take().map(readAll);
    let started = Instant::now();
    loop {
        let stop = if cancelled.load(Ordering::Relaxed) {
            Some(AssistantError::Cancelled)
        } else if started.elapsed() > timeout {
            Some(AssistantError::TimedOut)
        } else {
            None
        };
        if let Some(reason) = stop {
            stopAll(&mut child);
            return Err(reason);
        }
        if child.try_wait().map_err(failed)?.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(80));
    }
    let collect = |reader: Option<thread::JoinHandle<String>>| {
        reader.and_then(|reader| reader.join().ok()).unwrap_or_default()
    };
    Ok((collect(output), collect(errors)))
}

/// Cierra el proceso y los que haya abierto: con `claude.cmd`, Claude es un
/// hijo de `cmd` y seguiría gastando cuota.
fn stopAll(child: &mut Child) {
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        let mut command = Command::new(Path::new(&root).join("System32").join("taskkill.exe"));
        command.args(["/T", "/F", "/PID", &child.id().to_string()]);
        hideConsole(&mut command);
        let _ = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(windows)]
fn hideConsole(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

fn readAll(mut stream: impl Read + Send + 'static) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}
