//! Favoritas y etiquetas. Se guardan en la configuración de SkillDeck, nunca en
//! los archivos de las skills.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const MAX_TAG_CHARS: usize = 30;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Mark {
    pub favorite: bool,
    pub tags: BTreeSet<String>,
}

/// Marcas de cada skill, por su identificador (`Skill::id`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Marks(BTreeMap<String, Mark>);

impl Marks {
    pub fn of(&self, id: &str) -> Mark {
        self.0.get(id).cloned().unwrap_or_default()
    }

    pub fn toggleFavorite(&mut self, id: &str) {
        self.change(id, |mark| mark.favorite = !mark.favorite);
    }

    pub fn setTags(&mut self, id: &str, tags: BTreeSet<String>) {
        self.change(id, |mark| mark.tags = tags);
    }

    /// Añade las marcas de una copia sin quitar las que ya hay.
    pub fn merge(&mut self, id: &str, saved: &Mark) {
        let known: BTreeSet<String> = self.0.values().flat_map(|mark| mark.tags.clone()).collect();
        self.change(id, |mark| {
            mark.favorite |= saved.favorite;
            let clean = |tag: &String| cleanTag(tag, known.iter().map(String::as_str));
            mark.tags.extend(saved.tags.iter().filter_map(clean));
        });
    }

    /// Lleva las marcas a otro identificador, o las quita si no hay ninguno.
    pub fn carry(&mut self, old: &str, new: Option<&str>) {
        if let (Some(mark), Some(new)) = (self.0.remove(old), new) {
            self.0.insert(new.to_owned(), mark);
        }
    }

    fn change(&mut self, id: &str, edit: impl FnOnce(&mut Mark)) {
        let mark = self.0.entry(id.to_owned()).or_default();
        edit(mark);
        if *mark == Mark::default() {
            self.0.remove(id);
        }
    }
}

/// Etiqueta limpia, con la misma grafía que otra igual que ya exista. `None` si
/// queda vacía.
pub fn cleanTag<'a>(written: &str, known: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let words: Vec<&str> = written.split_whitespace().collect();
    let tag: String = words.join(" ").chars().filter(|c| !c.is_control()).take(MAX_TAG_CHARS).collect();
    let tag = tag.trim_end();
    if tag.is_empty() {
        return None;
    }
    let lower = tag.to_lowercase();
    let same = known.into_iter().find(|other| other.to_lowercase() == lower);
    Some(same.unwrap_or(tag).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keepsOnlyWhatIsMarkedAndCarriesIt() {
        let mut marks = Marks::default();
        marks.toggleFavorite("a");
        marks.setTags("a", ["web".to_owned()].into());
        marks.toggleFavorite("b");
        marks.toggleFavorite("b");
        assert_eq!(marks.0.len(), 1, "sin marcas no se guarda nada");
        marks.carry("a", Some("c"));
        assert_eq!(marks.of("c"), Mark { favorite: true, tags: ["web".to_owned()].into() });
        assert_eq!(marks.of("a"), Mark::default());
        let json = serde_json::to_string(&marks).unwrap();
        assert_eq!(serde_json::from_str::<Marks>(&json).unwrap(), marks);
        marks.carry("c", None);
        assert_eq!(marks, Marks::default());
    }

    #[test]
    fn mergesWithoutLosingAnything() {
        let mut marks = Marks::default();
        marks.toggleFavorite("a");
        marks.setTags("a", ["web".to_owned()].into());
        let saved = Mark { favorite: false, tags: ["WEB", "  ", "css"].map(str::to_owned).into() };
        marks.merge("a", &saved);
        assert_eq!(marks.of("a"), Mark { favorite: true, tags: ["css", "web"].map(str::to_owned).into() });
        marks.merge("b", &Mark::default());
        assert_eq!(marks.0.len(), 1);
    }

    #[test]
    fn cleansTags() {
        assert_eq!(cleanTag("  mi \n web ", []).as_deref(), Some("mi web"));
        assert_eq!(cleanTag("WEB", ["web"]).as_deref(), Some("web"));
        assert_eq!(cleanTag(" \t", []), None);
        assert_eq!(cleanTag(&"ñ".repeat(99), []).unwrap().chars().count(), MAX_TAG_CHARS);
    }
}
