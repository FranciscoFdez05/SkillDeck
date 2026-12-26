//! Procedencia de las skills descargadas de claude.ai, según su `manifest.json`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

/// Nombres de las skills que no son de Anthropic (`anthropic`,
/// `anthropic-example`...). Sin procedencia conocida, se toman por suyas.
pub(super) fn uploadedByUser(bucket: &Path) -> BTreeSet<String> {
    let manifest: Value = fs::read(bucket.join("manifest.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let entries = manifest["skills"].as_array().into_iter().flatten();
    entries
        .filter(|entry| entry["source"].as_str().is_some_and(|source| !source.starts_with("anthropic")))
        .flat_map(|entry| [&entry["skillId"], &entry["name"]])
        .filter_map(|name| name.as_str().map(str::to_owned))
        .collect()
}
