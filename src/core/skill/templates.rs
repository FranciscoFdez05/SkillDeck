//! Plantillas para skills nuevas.

use super::frontmatter::quoteScalar;
use crate::core::storage::config::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Blank,
    /// Pasos que solo se lanzan a mano.
    ManualTask,
    /// Normas o conocimientos que Claude consulta cuando hacen falta.
    Reference,
    /// Investigación en un subagente, sin llenar la conversación.
    Research,
}

impl Template {
    pub const ALL: [Self; 4] = [Self::Blank, Self::ManualTask, Self::Reference, Self::Research];

    pub fn text(self, language: Language, name: &str, description: &str) -> String {
        let spanish = language == Language::Spanish;
        let extra = match self {
            Self::Blank => "",
            Self::ManualTask if spanish => "argument-hint: \"[detalle]\"\ndisable-model-invocation: true\n",
            Self::ManualTask => "argument-hint: \"[detail]\"\ndisable-model-invocation: true\n",
            Self::Reference => "user-invocable: false\n",
            Self::Research => "context: fork\nagent: Explore\n",
        };
        let body = match (self, spanish) {
            (Self::Blank, _) => "",
            (Self::ManualTask, true) => {
                "Objetivo: $ARGUMENTS\n\n## Pasos\n\n1. Comprueba el estado actual antes de cambiar nada.\n2. \n3. \n\n## Al terminar\n\n- Comprueba el resultado y resume lo que has hecho.\n"
            }
            (Self::ManualTask, false) => {
                "Goal: $ARGUMENTS\n\n## Steps\n\n1. Check the current state before changing anything.\n2. \n3. \n\n## When done\n\n- Check the result and sum up what you did.\n"
            }
            (Self::Reference, true) => "## Normas\n\n- \n- \n\n## Ejemplo\n\n```\n\n```\n",
            (Self::Reference, false) => "## Rules\n\n- \n- \n\n## Example\n\n```\n\n```\n",
            (Self::Research, true) => {
                "Investiga: $ARGUMENTS\n\n1. Busca los archivos relacionados.\n2. Lee los importantes.\n3. Resume lo que has encontrado, con la ruta y la línea de cada dato.\n\nNo modifiques nada.\n"
            }
            (Self::Research, false) => {
                "Research: $ARGUMENTS\n\n1. Find the related files.\n2. Read the important ones.\n3. Sum up what you found, with the path and line of each fact.\n\nDo not change anything.\n"
            }
        };
        let description = quoteScalar(description);
        format!("---\nname: {name}\ndescription: {description}\n{extra}---\n\n# {name}\n\n{body}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::skill::Kind;
    use crate::core::skill::review::review;

    #[test]
    fn templatesPassTheReview() {
        for template in Template::ALL {
            for language in [Language::Spanish, Language::English] {
                let text =
                    template.text(language, "prueba", "Ordena las notas: una por una, cuando se pide.");
                assert_eq!(review(&text, Kind::Skill, &|_| false), [], "{template:?}");
            }
        }
    }
}
