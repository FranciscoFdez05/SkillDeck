//! Un `claude` de mentira que guarda lo que recibe y da una respuesta fija.

use std::fs;
use std::path::{Path, PathBuf};

pub fn answering(folder: &Path, summary: &str, skill: &str) -> PathBuf {
    saying(folder, &format!("{summary}\n<skill-file>\n{skill}\n</skill-file>"))
}

/// Responde siempre con `result`.
pub fn saying(folder: &Path, result: &str) -> PathBuf {
    let answer = serde_json::json!({"is_error": false, "result": result}).to_string();
    fs::write(folder.join("answer.json"), answer).unwrap();
    let program = folder.join("claude.cmd");
    let script = "@echo off\r\n\
        echo %* > \"%~dp0arguments.txt\"\r\n\
        findstr \"^\" > \"%~dp0received.txt\"\r\n\
        type \"%~dp0answer.json\"\r\n";
    fs::write(&program, script).unwrap();
    program
}

/// Tarda unos segundos en un proceso hijo y al acabar crea `finished.txt`.
pub fn slow(folder: &Path) -> PathBuf {
    let child = "@echo off\r\n\
        echo x > \"%~dp0started.txt\"\r\n\
        ping -n 4 127.0.0.1 > nul\r\n\
        echo x > \"%~dp0finished.txt\"\r\n";
    fs::write(folder.join("child.cmd"), child).unwrap();
    let program = folder.join("claude.cmd");
    fs::write(&program, "@echo off\r\ncmd /c \"%~dp0child.cmd\"\r\n").unwrap();
    program
}
