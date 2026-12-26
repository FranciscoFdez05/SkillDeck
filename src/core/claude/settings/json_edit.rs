//! Cambios sobre el texto de un JSON, sin reformatear lo que no se toca.

use std::ops::Range;

use serde_json::Value;

use super::FIELD;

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

/// Pone (`Some`) o quita (`None`) una entrada de `skillOverrides`.
pub(super) fn setOverride(text: &str, key: &str, value: Option<&str>) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let Some(open) = text.find('{') else {
        return if value.is_some() {
            setOverride(&format!("{{}}{newline}"), key, value)
        } else {
            text.to_owned()
        };
    };
    let root = scanObject(text, open);
    let inner =
        root.find(text, FIELD).map(|index| (index, scanObject(text, root.members[index].value.start)));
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
    let member = format!("{quotedKey}: \"{value}\"");
    match inner {
        Some((_, object)) => match object.find(text, key) {
            Some(position) => {
                let range = object.members[position].value.clone();
                format!("{}\"{value}\"{}", &text[..range.start], &text[range.end..])
            }
            None => object.with(text, &member, &innerLead, innerEnd),
        },
        None => {
            let field = format!("\"{FIELD}\": {{{innerLead}{member}{innerEnd}}}");
            root.with(text, &field, &lead, newline)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
