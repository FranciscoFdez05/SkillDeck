//! Cambios sobre el texto de un JSON, sin reformatear lo que no se toca.

use std::ops::Range;

use serde_json::Value;

struct Member {
    key: Range<usize>,
    value: Range<usize>,
}

struct Object {
    open: usize,
    members: Vec<Member>,
    close: usize,
}

fn skipSpace(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
        at += 1;
    }
    at
}

fn skipString(bytes: &[u8], mut at: usize) -> usize {
    at += 1;
    while at < bytes.len() && bytes[at] != b'"' {
        at += if bytes[at] == b'\\' { 2 } else { 1 };
    }
    at + 1
}

fn skipValue(bytes: &[u8], mut at: usize) -> usize {
    let mut depth = 0usize;
    loop {
        match bytes.get(at) {
            None => return bytes.len(),
            Some(b'"') => {
                at = skipString(bytes, at);
                if depth == 0 {
                    return at;
                }
                continue;
            }
            Some(b'{' | b'[') => depth += 1,
            Some(b'}' | b']') if depth <= 1 => return if depth == 0 { at } else { at + 1 },
            Some(b'}' | b']') => depth -= 1,
            Some(b',' | b' ' | b'\t' | b'\r' | b'\n') if depth == 0 => return at,
            Some(_) => {}
        }
        at += 1;
    }
}

/// Localiza los miembros de un objeto. El texto ya se ha validado como JSON.
fn scanObject(text: &str, open: usize) -> Object {
    let bytes = text.as_bytes();
    let mut members = Vec::new();
    let mut at = skipSpace(bytes, open + 1);
    while bytes.get(at) == Some(&b'"') {
        let keyEnd = skipString(bytes, at);
        let valueStart = skipSpace(bytes, skipSpace(bytes, keyEnd) + 1);
        let valueEnd = skipValue(bytes, valueStart);
        members.push(Member { key: at..keyEnd, value: valueStart..valueEnd });
        at = skipSpace(bytes, valueEnd);
        if bytes.get(at) == Some(&b',') {
            at = skipSpace(bytes, at + 1);
        }
    }
    Object { open, members, close: at }
}

impl Object {
    fn find(&self, text: &str, key: &str) -> Option<usize> {
        self.members.iter().rposition(|member| {
            serde_json::from_str::<String>(&text[member.key.clone()]).is_ok_and(|name| name == key)
        })
    }

    fn without(&self, text: &str, index: usize) -> String {
        let range = if index > 0 {
            self.members[index - 1].value.end..self.members[index].value.end
        } else if let Some(next) = self.members.get(1) {
            self.members[0].key.start..next.key.start
        } else {
            self.open + 1..self.close
        };
        format!("{}{}", &text[..range.start], &text[range.end..])
    }

    /// Añade un miembro al final, con la misma sangría que los demás.
    fn with(&self, text: &str, member: &str, indent: &str, outerIndent: &str) -> String {
        match self.members.last() {
            Some(last) => {
                let lead = &text[self.open + 1..self.members[0].key.start];
                format!("{},{lead}{member}{}", &text[..last.value.end], &text[last.value.end..])
            }
            None => {
                format!("{}{{{indent}{member}{outerIndent}}}{}", &text[..self.open], &text[self.close + 1..])
            }
        }
    }
}

/// Pone (`Some`) o quita (`None`) un campo de primer nivel.
pub(super) fn setField(text: &str, key: &str, value: Option<&Value>) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let Some(open) = text.find('{') else {
        return match value {
            Some(_) => setField(&format!("{{}}{newline}"), key, value),
            None => text.to_owned(),
        };
    };
    let root = scanObject(text, open);
    match (root.find(text, key), value) {
        (Some(index), Some(value)) => {
            let range = root.members[index].value.clone();
            format!("{}{value}{}", &text[..range.start], &text[range.end..])
        }
        (Some(index), None) => root.without(text, index),
        (None, Some(value)) => {
            let lead = match root.members.first() {
                Some(first) => text[open + 1..first.key.start].to_owned(),
                None => format!("{newline}  "),
            };
            root.with(text, &format!("{}: {value}", Value::from(key)), &lead, newline)
        }
        (None, None) => text.to_owned(),
    }
}

/// Elementos de una lista, tratados como miembros sin nombre.
fn scanArray(text: &str, open: usize) -> Object {
    let bytes = text.as_bytes();
    let mut members = Vec::new();
    let mut at = skipSpace(bytes, open + 1);
    while bytes.get(at).is_some_and(|byte| *byte != b']') {
        let end = skipValue(bytes, at);
        members.push(Member { key: at..at, value: at..end });
        at = skipSpace(bytes, end);
        if bytes.get(at) == Some(&b',') {
            at = skipSpace(bytes, at + 1);
        }
    }
    Object { open, members, close: at }
}

/// La lista `key` del objeto `field`, si existe.
fn findArray(text: &str, field: &str, key: &str) -> Option<Object> {
    let root = scanObject(text, text.find('{')?);
    let object = scanObject(text, root.members[root.find(text, field)?].value.start);
    Some(scanArray(text, object.members[object.find(text, key)?].value.start))
}

/// Añade un texto al final de una lista, que crea si hace falta.
pub(super) fn addItem(text: &str, field: &str, key: &str, item: &str) -> String {
    let item = Value::from(item).to_string();
    if let Some(array) = findArray(text, field, key).filter(|array| !array.members.is_empty()) {
        return array.with(text, &item, "", "");
    }
    // Una por línea, como las escribe Claude Code, si el archivo tiene varias.
    let first = text.find('{').map(|open| (open, skipSpace(text.as_bytes(), open + 1)));
    let lead = match first {
        Some((open, first)) if text.as_bytes().get(first) == Some(&b'"') => &text[open + 1..first],
        _ if text.contains("\r\n") => "\r\n  ",
        _ => "\n  ",
    };
    let unit = lead.trim_start_matches(['\r', '\n']);
    let list = if lead.contains('\n') {
        format!("[{lead}{unit}{unit}{item}{lead}{unit}]")
    } else {
        format!("[{item}]")
    };
    setWritten(text, field, key, Some(&list))
}

/// Quita un elemento de una lista. Si se queda vacía, la quita también.
pub(super) fn removeItem(text: &str, field: &str, key: &str, position: usize) -> String {
    match findArray(text, field, key) {
        Some(array) if array.members.len() > 1 => array.without(text, position),
        Some(_) => setWritten(text, field, key, None),
        None => text.to_owned(),
    }
}

/// Pone (`Some`) o quita (`None`) una entrada del objeto `field`. Si se queda
/// vacío, lo quita también.
pub(super) fn setMember(text: &str, field: &str, key: &str, value: Option<&Value>) -> String {
    setWritten(text, field, key, value.map(Value::to_string).as_deref())
}

/// `value` ya va escrito como JSON.
fn setWritten(text: &str, field: &str, key: &str, value: Option<&str>) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let Some(open) = text.find('{') else {
        return if value.is_some() {
            setWritten(&format!("{{}}{newline}"), field, key, value)
        } else {
            text.to_owned()
        };
    };
    let root = scanObject(text, open);
    let inner =
        root.find(text, field).map(|index| (index, scanObject(text, root.members[index].value.start)));
    let quotedKey = Value::from(key).to_string();

    let Some(value) = value else {
        return match inner {
            Some((index, object)) => match object.find(text, key) {
                Some(_) if object.members.len() == 1 => root.without(text, index),
                Some(position) => object.without(text, position),
                None => text.to_owned(),
            },
            None => text.to_owned(),
        };
    };

    // Sangría de los campos de primer nivel; dos espacios si no hay ninguno.
    let lead = match root.members.first() {
        Some(first) => text[open + 1..first.key.start].to_owned(),
        None => format!("{newline}  "),
    };
    let unit = lead.trim_start_matches(['\r', '\n']);
    let innerLead = if lead.contains('\n') { format!("{lead}{unit}") } else { String::new() };
    let innerEnd = if lead.contains('\n') { lead.as_str() } else { "" };
    let member = format!("{quotedKey}: {value}");
    match inner {
        Some((_, object)) => match object.find(text, key) {
            Some(position) => {
                let range = object.members[position].value.clone();
                format!("{}{value}{}", &text[..range.start], &text[range.end..])
            }
            None => object.with(text, &member, &innerLead, innerEnd),
        },
        None => {
            let field = format!("{}: {{{innerLead}{member}{innerEnd}}}", Value::from(field));
            root.with(text, &field, &lead, newline)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELD: &str = "skillOverrides";

    fn setOverride(text: &str, key: &str, value: Option<&str>) -> String {
        setMember(text, FIELD, key, value.map(Value::from).as_ref())
    }

    #[test]
    fn setsAndRemovesPlainFields() {
        for sample in ["{\n  \"a\": {\"language\": 1}\n}\n", "{\r\n\t\"a\": true\r\n}", "{\"a\":1}", "{}"] {
            let set = setField(sample, "language", Some(&Value::from("a \"b\"")));
            assert_eq!(serde_json::from_str::<Value>(&set).expect(&set)["language"], "a \"b\"");
            let changed = setField(&set, "language", Some(&Value::Bool(false)));
            assert_eq!(serde_json::from_str::<Value>(&changed).unwrap()["language"], false);
            assert_eq!(setField(&changed, "language", None), sample);
        }
        assert_eq!(setField("", "a", Some(&Value::Bool(true))), "{\n  \"a\": true\n}\n");
        assert_eq!(setField("", "a", None), "");
    }

    #[test]
    fn addsAndRemovesWithoutTouchingTheRest() {
        let samples = [
            "{\n  \"hooks\": {\"a\": [1, \"}{,\\\"\"]},\n\n  \"x\":   1.50\n}\n",
            "{\r\n\t\"a\": true\r\n}",
            "{\"a\":1}",
            "{}",
            "\u{feff}{\n    \"skillOverrides\": {\n        \"otra\": \"name-only\"\n    },\n    \"z\": null\n}",
        ];
        for sample in samples {
            let off = setOverride(sample, "sub:una", Some("off"));
            let parsed: Value = serde_json::from_str(off.trim_start_matches('\u{feff}')).expect(&off);
            assert_eq!(parsed[FIELD]["sub:una"], "off");
            assert_eq!(setOverride(&off, "sub:una", None), sample);
        }
    }

    #[test]
    fn editsListsWithoutTouchingTheRest() {
        let samples = [
            "{\n  \"a\": [1, \"],\"]\n}\n",
            "{\"a\":1}",
            "{}",
            "{\r\n\t\"permissions\": {\r\n\t\t\"deny\": [\"x\"]\r\n\t}\r\n}",
            "{\n  \"permissions\": {\n    \"allow\": [\n      \"A(b, c)\",\n      \"D\"\n    ]\n  }\n}",
        ];
        for sample in samples {
            let before = findArray(sample, "permissions", "allow").map_or(0, |array| array.members.len());
            let added = addItem(sample, "permissions", "allow", "Bash(\"x\" [*])");
            let parsed: Value = serde_json::from_str(&added).expect(&added);
            assert_eq!(parsed["permissions"]["allow"][before], "Bash(\"x\" [*])");
            assert_eq!(removeItem(&added, "permissions", "allow", before), sample);
        }
        let first = removeItem(samples[4], "permissions", "allow", 0);
        assert_eq!(first, samples[4].replace("\"A(b, c)\",\n      ", ""));
    }

    #[test]
    fn keepsReadableFormatting() {
        let off = setOverride("{\n  \"a\": 1\n}\n", "una", Some("off"));
        assert_eq!(off, "{\n  \"a\": 1,\n  \"skillOverrides\": {\n    \"una\": \"off\"\n  }\n}\n");
        assert_eq!(
            setOverride("", "una", Some("off")),
            "{\n  \"skillOverrides\": {\n    \"una\": \"off\"\n  }\n}\n"
        );
    }

    #[test]
    fn removesFirstMiddleAndReplaces() {
        let text = "{\"skillOverrides\": {\"a\": \"off\", \"b\": \"off\", \"c\": \"off\"}}";
        assert_eq!(setOverride(text, "a", None), "{\"skillOverrides\": {\"b\": \"off\", \"c\": \"off\"}}");
        assert_eq!(setOverride(text, "b", None), "{\"skillOverrides\": {\"a\": \"off\", \"c\": \"off\"}}");
        assert_eq!(setOverride(text, "b", Some("on")), text.replace("\"b\": \"off\"", "\"b\": \"on\""));
    }
}
