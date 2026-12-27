//! Usos de cada skill según los registros locales de Claude Code. Solo lee.
//!
//! El formato no está documentado y puede cambiar. Si aparece algo que no se
//! entiende, el resultado es `UsageData::Unknown`: nunca una cifra aproximada.
//! Claude Code borra los registros antiguos, así que lo ya leído se guarda en
//! la carpeta de SkillDeck.
//!
//! Los tokens salen de `attributionSkill`: Claude Code marca con ella cada
//! respuesta que da con la skill activa, hasta el siguiente mensaje del usuario.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{BufRead, BufReader};
use std::ops::AddAssign;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use memchr::memmem;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::{Kind, Origin, Skill};
use crate::core::storage::files;

/// Cambia cuando cambia la forma de leer los registros, para releerlos.
const STORE_VERSION: u32 = 2;
const MAX_DEPTH: usize = 6;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tokens {
    /// Texto nuevo que Claude lee, se guarde en la caché o no.
    pub input: u64,
    /// Conversación ya leída antes, que se vuelve a leer de la caché.
    pub cached: u64,
    pub output: u64,
}

impl Tokens {
    pub fn total(self) -> u64 {
        self.input + self.cached + self.output
    }

    fn read(usage: &Value) -> Option<Self> {
        let field = |name: &str| usage[name].as_u64();
        Some(Self {
            input: field("input_tokens")?.checked_add(field("cache_creation_input_tokens")?)?,
            cached: field("cache_read_input_tokens")?,
            output: field("output_tokens")?,
        })
    }
}

impl AddAssign for Tokens {
    fn add_assign(&mut self, other: Self) {
        self.input += other.input;
        self.cached += other.cached;
        self.output += other.output;
    }
}

/// Lo que ha gastado una skill en los usos que se pudieron medir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    pub tokens: Tokens,
    /// Usos medidos, al menos uno.
    pub measured: usize,
}

impl Cost {
    /// `None` si no se pudo medir ningún uso.
    pub fn of<'a>(uses: impl IntoIterator<Item = &'a Use>) -> Option<Self> {
        let mut cost = Self { tokens: Tokens::default(), measured: 0 };
        for tokens in uses.into_iter().filter_map(Use::tokens) {
            cost.tokens += tokens;
            cost.measured += 1;
        }
        (cost.measured > 0).then_some(cost)
    }

    pub fn average(&self) -> u64 {
        let measured = self.measured as u64;
        (self.tokens.total() + measured / 2) / measured
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Use {
    /// Igual en las copias que hace Claude Code al continuar una sesión.
    id: String,
    /// Nombre sin la barra inicial.
    pub name: String,
    /// Milisegundos desde 1970.
    at: u64,
    /// La lanzó Claude por su cuenta; si no, se escribió el comando.
    pub byClaude: bool,
    cwd: PathBuf,
    /// Tokens de cada respuesta, por su identificador: un registro repite la
    /// misma cifra en cada parte de una respuesta. `None` si no se entienden.
    #[serde(default)]
    replies: BTreeMap<String, Option<Tokens>>,
}

impl Use {
    /// Gasto de este uso, o `None` si el registro no lo dice.
    pub fn tokens(&self) -> Option<Tokens> {
        let mut sum = Tokens::default();
        for tokens in self.replies.values() {
            sum += (*tokens)?;
        }
        (!self.replies.is_empty()).then_some(sum)
    }

    /// Carpeta en la que se trabajaba.
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn time(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.at)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Usage {
    /// Del más reciente al más antiguo.
    pub uses: Vec<Use>,
    /// Fecha del registro más antiguo que se ha leído.
    pub since: Option<SystemTime>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageData {
    /// No hay registros o no se entienden.
    Unknown,
    Known(Usage),
}

/// Lo leído de un archivo de registro.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct LogRecord {
    size: u64,
    modified: u64,
    /// Primer mensaje con el formato conocido; `None` si no hay ninguno.
    firstAt: Option<u64>,
    /// Hay algún uso con un formato que no se entiende.
    unclear: bool,
    uses: Vec<Use>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Store {
    version: u32,
    logs: HashMap<String, LogRecord>,
}

fn millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn storeFile(dataDir: &Path) -> PathBuf {
    dataDir.join("usage.json")
}

/// Lee los registros nuevos o cambiados y los une a lo ya guardado.
pub fn load(claudeDir: &Path, dataDir: &Path) -> UsageData {
    let mut store = readStore(dataDir);
    if store.version != STORE_VERSION {
        store.version = STORE_VERSION;
        // Se vuelven a leer los que siguen en el disco. De los que Claude Code ya
        // borró se conserva lo que se sabía.
        for record in store.logs.values_mut() {
            (record.size, record.modified) = (0, 0);
        }
    }
    let mut logs = Vec::new();
    findLogs(&claudeDir.join("projects"), 0, &mut logs);
    let mut understood = true;
    let mut changed = false;
    for path in logs {
        let key = path.to_string_lossy().into_owned();
        let Ok(metadata) = fs::metadata(&path) else { continue };
        let signature = (metadata.len(), metadata.modified().map_or(0, millis));
        let current = store.logs.get(&key).filter(|record| (record.size, record.modified) == signature);
        if let Some(record) = current {
            understood &= !record.unclear;
            continue;
        }
        let Ok(mut record) = readLog(&path) else {
            understood = false;
            continue;
        };
        (record.size, record.modified) = signature;
        understood &= !record.unclear;
        store.logs.insert(key, record);
        changed = true;
    }
    if changed {
        // Si no se puede guardar, solo se pierde velocidad la próxima vez.
        let _ = save(&store, dataDir);
    }
    if !understood { UsageData::Unknown } else { summarize(store) }
}

/// Un recuento dañado o de otra versión se aparta antes de escribir encima: lo
/// que Claude Code ya borró no se puede volver a leer.
fn readStore(dataDir: &Path) -> Store {
    let path = storeFile(dataDir);
    let Ok(bytes) = fs::read(&path) else { return Store::default() };
    match serde_json::from_slice::<Store>(&bytes) {
        Ok(store) => {
            if store.version != STORE_VERSION {
                let _ = fs::copy(&path, path.with_extension(format!("v{}.json", store.version)));
            }
            store
        }
        Err(_) => {
            let _ = fs::rename(&path, path.with_extension("json.bad"));
            Store::default()
        }
    }
}

fn save(store: &Store, dataDir: &Path) -> CoreResult<()> {
    let path = storeFile(dataDir);
    let json = serde_json::to_vec(store).map_err(|e| CoreError::io(&path, e))?;
    files::writeAtomic(&path, &json)
}

fn summarize(store: Store) -> UsageData {
    let Some(first) = store.logs.values().filter_map(|record| record.firstAt).min() else {
        return UsageData::Unknown;
    };
    let mut known: HashMap<String, Use> = HashMap::new();
    for mut used in store.logs.into_values().flat_map(|record| record.uses) {
        match known.get_mut(&used.id) {
            // Cada copia de una sesión puede tener respuestas que le faltan a la otra.
            Some(same) => same.replies.append(&mut used.replies),
            None => {
                known.insert(used.id.clone(), used);
            }
        }
    }
    let mut uses: Vec<Use> = known.into_values().collect();
    uses.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    UsageData::Known(Usage { uses, since: Some(UNIX_EPOCH + Duration::from_millis(first)) })
}

fn findLogs(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH {
        return;
    }
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            findLogs(&path, depth + 1, found);
        } else if path.extension().is_some_and(|extension| extension == "jsonl") {
            found.push(path);
        }
    }
}

/// Uso visto en un registro. Sin nombre, es una llamada que no se entiende.
struct Candidate {
    id: String,
    used: Option<Use>,
}

fn readLog(path: &Path) -> std::io::Result<LogRecord> {
    let mut reader = BufReader::with_capacity(1 << 16, fs::File::open(path)?);
    // Solo se interpretan las líneas que pueden interesar: los registros son grandes.
    let toolCall = memmem::Finder::new("\"Skill\"");
    let typed = memmem::Finder::new("<command-name>");
    let attributed = memmem::Finder::new("\"attributionSkill\"");
    let failure = memmem::Finder::new("\"is_error\":true");
    let mut record = LogRecord::default();
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let interesting = toolCall.find(&line).is_some()
            || typed.find(&line).is_some()
            || (!candidates.is_empty()
                && (failure.find(&line).is_some() || attributed.find(&line).is_some()));
        if !interesting && record.firstAt.is_some() {
            continue;
        }
        // Una línea a medias es de una sesión abierta o cortada.
        let Ok(entry) = serde_json::from_slice::<Value>(&line) else { continue };
        readEntry(&entry, &mut record, &mut candidates);
    }
    record.unclear |= candidates.iter().any(|candidate| candidate.used.is_none());
    record.uses = candidates.into_iter().filter_map(|candidate| candidate.used).collect();
    Ok(record)
}

fn readEntry(entry: &Value, record: &mut LogRecord, candidates: &mut Vec<Candidate>) {
    let byAssistant = match entry["type"].as_str() {
        Some("assistant") => true,
        Some("user") => false,
        // Otras líneas, como `api-request-blob`, repiten los mismos mensajes.
        _ => return,
    };
    let at = entry["timestamp"]
        .as_str()
        .and_then(|text| chrono::DateTime::parse_from_rfc3339(text).ok())
        .and_then(|time| u64::try_from(time.timestamp_millis()).ok());
    let content = &entry["message"]["content"];
    if record.firstAt.is_none() && (content.is_string() || content.is_array()) {
        record.firstAt = at;
    }
    let build = |id: &str, name: &str, byClaude| {
        let cwd = PathBuf::from(entry["cwd"].as_str().unwrap_or_default());
        Some(Use {
            id: id.to_owned(),
            name: name.trim_start_matches('/').to_owned(),
            at: at?,
            byClaude,
            cwd,
            replies: BTreeMap::new(),
        })
    };
    let blocks = content.as_array().map(Vec::as_slice).unwrap_or_default();
    if byAssistant {
        addReply(entry, candidates);
        for block in blocks.iter().filter(|block| block["type"] == "tool_use" && block["name"] == "Skill") {
            let id = block["id"].as_str().unwrap_or_default();
            let name = block["input"]["skill"].as_str().map(str::trim).filter(|name| !name.is_empty());
            let used = name.filter(|_| !id.is_empty()).and_then(|name| build(id, name, true));
            candidates.push(Candidate { id: id.to_owned(), used });
        }
        return;
    }
    for block in blocks.iter().filter(|block| block["type"] == "tool_result" && block["is_error"] == true) {
        // La llamada falló o se rechazó: la skill no llegó a usarse.
        candidates.retain(|candidate| block["tool_use_id"] != candidate.id.as_str());
    }
    if entry["isMeta"] == true {
        return;
    }
    let text = content.as_str().or_else(|| blocks.first()?["text"].as_str()).unwrap_or_default();
    if let Some(name) = typedCommand(text) {
        // Las copias de una sesión conservan la fecha, pero no siempre el identificador.
        let id = format!("{} /{name}", entry["timestamp"].as_str().unwrap_or_default());
        let used = build(&id, name, false);
        candidates.push(Candidate { id, used });
    }
}

/// Suma la respuesta al último uso de la skill que Claude Code dice que estaba activa.
fn addReply(entry: &Value, candidates: &mut [Candidate]) {
    let Some(name) = entry["attributionSkill"].as_str() else { return };
    let Some(id) = entry["message"]["id"].as_str() else { return };
    let name = name.trim_start_matches('/');
    let withPlugin = entry["attributionPlugin"].as_str().map(|plugin| format!("{plugin}:{name}"));
    let isSame = |used: &&mut Use| used.name == name || withPlugin.as_ref() == Some(&used.name);
    let mut uses = candidates.iter_mut().rev().filter_map(|candidate| candidate.used.as_mut());
    if let Some(used) = uses.find(isSame) {
        used.replies.insert(id.to_owned(), Tokens::read(&entry["message"]["usage"]));
    }
}

/// Comando de un mensaje que Claude Code marcó como tal. No vale que alguien
/// mencione la marca en mitad de un texto.
fn typedCommand(text: &str) -> Option<&str> {
    let text = text.trim_start();
    if !text.starts_with("<command-name>") && !text.starts_with("<command-message>") {
        return None;
    }
    let (_, rest) = text.split_once("<command-name>")?;
    let (name, _) = rest.split_once("</command-name>")?;
    Some(name.trim().trim_start_matches('/')).filter(|name| !name.is_empty())
}

/// Usos de cada skill, como posiciones de `usage.uses`. Un uso cuenta solo para
/// la skill que tiene preferencia entre las que comparten ese nombre.
pub fn assign(skills: &[Skill], usage: &Usage) -> Vec<Vec<usize>> {
    let mut assigned = vec![Vec::new(); skills.len()];
    for (position, used) in usage.uses.iter().enumerate() {
        let best = skills
            .iter()
            .enumerate()
            .filter_map(|(index, skill)| Some((rank(skill, used)?, index)))
            .min_by_key(|(rank, _)| *rank);
        if let Some((_, index)) = best {
            assigned[index].push(position);
        }
    }
    assigned
}

fn rank(skill: &Skill, used: &Use) -> Option<(bool, u8)> {
    let exact = skill.command.strip_prefix('/') == Some(used.name.as_str());
    let level = match &skill.origin {
        Origin::Personal if skill.answersTo(&used.name) => 0,
        Origin::Project(root) if skill.answersTo(&used.name) && isInside(&used.cwd, root) => 1,
        // Sin el prefijo podría ser otra skill con el mismo nombre.
        Origin::Synced | Origin::Plugin(_) if exact => 2,
        Origin::Builtin if skill.answersTo(&used.name) => 3,
        _ => return None,
    };
    Some((skill.kind == Kind::Command, level))
}

pub(super) fn isInside(path: &Path, root: &Path) -> bool {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase().replace('/', "\\"));
    lower(path).starts_with(lower(root))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onlyReadsRealCommands() {
        let marked = "<command-message>a</command-message>\n<command-name>/sub:a</command-name>\n<command-args>x</command-args>";
        assert_eq!(typedCommand(marked), Some("sub:a"));
        assert_eq!(typedCommand("Mira <command-name>/a</command-name>"), None);
        assert_eq!(typedCommand("<command-name>sin cerrar"), None);
    }

    #[test]
    fn comparesFoldersLikeWindows() {
        assert!(isInside(Path::new("c:\\Web\\src"), Path::new("C:/web")));
        assert!(!isInside(Path::new("C:\\web2"), Path::new("C:\\web")));
    }
}
