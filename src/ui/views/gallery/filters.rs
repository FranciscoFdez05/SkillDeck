//! Búsqueda, filtros y orden de la lista.

use std::collections::BTreeSet;

use crate::core::claude::usage::Cost;
use crate::core::skill::precedence::Conflict;
use crate::core::skill::{Group, Kind, Origin, Skill};
use crate::core::storage::config::SortOrder;
use crate::core::storage::marks::Mark;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OriginFilter {
    All,
    Personal,
    Projects,
    Commands,
    Plugins,
    Synced,
    Builtin,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateFilter {
    Any,
    Enabled,
    Disabled,
    Repeated,
}

pub struct Filters {
    pub search: String,
    /// `None` muestra todas.
    pub group: Option<Group>,
    pub onlyFavorites: bool,
    pub origin: OriginFilter,
    pub state: StateFilter,
    /// Una skill debe tenerlas todas.
    pub tags: BTreeSet<String>,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            search: String::new(),
            group: None,
            onlyFavorites: false,
            origin: OriginFilter::All,
            state: StateFilter::Any,
            tags: BTreeSet::new(),
        }
    }
}

impl Filters {
    /// Índices visibles, ya ordenados.
    pub fn apply(
        &self,
        skills: &[Skill],
        conflicts: &[Vec<Conflict>],
        uses: &[Vec<usize>],
        costs: &[Option<Cost>],
        marks: &[Mark],
        order: SortOrder,
    ) -> Vec<usize> {
        let words: Vec<String> = self.search.split_whitespace().map(simplify).collect();
        let mut visible: Vec<usize> = (0..skills.len())
            .filter(|&index| {
                let skill = &skills[index];
                if self.group.is_some_and(|group| group != skill.group())
                    || (self.onlyFavorites && !marks[index].favorite)
                {
                    return false;
                }
                let originOk = match self.origin {
                    OriginFilter::All => true,
                    OriginFilter::Personal => skill.origin == Origin::Personal,
                    OriginFilter::Projects => matches!(skill.origin, Origin::Project(_)),
                    OriginFilter::Commands => skill.kind == Kind::Command && skill.hasFile(),
                    OriginFilter::Plugins => matches!(skill.origin, Origin::Plugin(_)),
                    OriginFilter::Synced => skill.origin == Origin::Synced,
                    OriginFilter::Builtin => skill.origin == Origin::Builtin,
                };
                let stateOk = match self.state {
                    StateFilter::Any => true,
                    StateFilter::Enabled => skill.enabled,
                    StateFilter::Disabled => !skill.enabled,
                    StateFilter::Repeated => !conflicts[index].is_empty(),
                };
                if !originOk || !stateOk || !self.tags.is_subset(&marks[index].tags) {
                    return false;
                }
                if words.is_empty() {
                    return true;
                }
                let origin = match &skill.origin {
                    Origin::Project(root) => {
                        root.file_name().unwrap_or_default().to_string_lossy().into_owned()
                    }
                    Origin::Plugin(name) => name.clone(),
                    _ => String::new(),
                };
                let aliases = skill.aliases.join(" ");
                let haystack = simplify(&format!(
                    "{} {} {aliases} {} {origin}",
                    skill.command, skill.key, skill.description
                ));
                words.iter().all(|word| haystack.contains(word))
            })
            .collect();
        match order {
            SortOrder::Name => visible.sort_by_cached_key(|&index| simplify(&skills[index].name)),
            // Los usos van del más reciente al más antiguo, así que el primero desempata.
            SortOrder::MostUsed => visible.sort_by_cached_key(|&index| {
                let own = &uses[index];
                (std::cmp::Reverse(own.len()), own.first().copied(), simplify(&skills[index].name))
            }),
            SortOrder::MostTokens => visible.sort_by_cached_key(|&index| {
                let total = costs[index].map(|cost| cost.tokens.total());
                (std::cmp::Reverse(total), simplify(&skills[index].name))
            }),
            SortOrder::Newest => visible.sort_by_key(|&index| std::cmp::Reverse(skills[index].modified)),
        }
        // Orden estable: las favoritas suben y cada grupo conserva el suyo.
        visible.sort_by_key(|&index| !marks[index].favorite);
        visible
    }
}

/// Minúsculas y sin acentos, para que "version" encuentre "versión".
fn simplify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}
