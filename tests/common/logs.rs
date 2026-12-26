//! Registros de sesión con el mismo formato que escribe Claude Code 2.1.

use serde_json::{Value, json};

pub fn typed(command: &str, time: &str, cwd: &str) -> Value {
    let content = format!(
        "<command-message>{command}</command-message>\n<command-name>/{command}</command-name>\n<command-args>x</command-args>"
    );
    json!({"type": "user", "timestamp": time, "cwd": cwd, "uuid": time, "message": {"role": "user", "content": content}})
}

pub fn called(id: &str, skill: &str, time: &str, cwd: &str) -> Value {
    let block = json!({"type": "tool_use", "id": id, "name": "Skill", "input": {"skill": skill}});
    json!({"type": "assistant", "timestamp": time, "cwd": cwd, "message": {"role": "assistant", "content": [block]}})
}

/// Respuesta con la skill activa: tokens nuevos, releídos y escritos.
pub fn reply(id: &str, skill: &str, time: &str, [input, cached, output]: [u64; 3]) -> Value {
    let usage = json!({
        "input_tokens": 2, "cache_creation_input_tokens": input - 2,
        "cache_read_input_tokens": cached, "output_tokens": output,
    });
    json!({"type": "assistant", "timestamp": time, "attributionSkill": skill,
        "message": {"id": id, "role": "assistant", "content": [{"type": "text", "text": "x"}], "usage": usage}})
}

pub fn failed(id: &str, time: &str) -> Value {
    let block =
        json!({"type": "tool_result", "tool_use_id": id, "is_error": true, "content": "Unknown skill"});
    json!({"type": "user", "timestamp": time, "message": {"role": "user", "content": [block]}})
}

pub fn message(text: &str, time: &str) -> Value {
    json!({"type": "user", "timestamp": time, "message": {"role": "user", "content": text}})
}

pub fn lines(entries: &[Value]) -> String {
    entries.iter().map(|entry| format!("{entry}\n")).collect()
}
