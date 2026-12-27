//! Bloques para `CLAUDE.md` y las reglas: los de ejemplo, que son un punto de
//! partida, y los que guarda el usuario para reutilizarlos.

use serde::{Deserialize, Serialize};

use crate::core::storage::config::Language;

/// Bloque del usuario. Se guarda en la configuración de SkillDeck.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnBlock {
    pub title: String,
    pub text: String,
}

impl OwnBlock {
    /// A partir de un texto seleccionado: si empieza por un título, es el suyo.
    pub fn fromSelection(selection: &str) -> Self {
        let selection = selection.trim();
        let (first, rest) = selection.split_once('\n').unwrap_or((selection, ""));
        match first.strip_prefix('#') {
            Some(title) => {
                let title = title.trim_start_matches('#').trim().to_owned();
                Self { title, text: rest.trim().to_owned() }
            }
            None => Self { title: String::new(), text: selection.to_owned() },
        }
    }

    pub fn trimmed(&self) -> Self {
        Self { title: self.title.trim().to_owned(), text: self.text.trim().to_owned() }
    }

    pub fn isComplete(&self) -> bool {
        !self.title.trim().is_empty() && !self.text.trim().is_empty()
    }

    pub fn isIn(&self, text: &str) -> bool {
        hasHeading(text, &self.title)
    }

    pub fn addTo(&self, text: &str) -> String {
        append(text, &self.title, &self.text)
    }
}

/// Añade los bloques de una copia sin quitar ninguno. Si ya hay otro distinto con
/// el mismo título, el de la copia entra como `Título (2)`.
pub fn merge(blocks: &mut Vec<OwnBlock>, saved: &[OwnBlock]) {
    for block in saved.iter().map(OwnBlock::trimmed).filter(OwnBlock::isComplete) {
        let mut title = block.title.clone();
        let mut number = 2;
        let isNew = loop {
            let lower = title.to_lowercase();
            match blocks.iter().find(|other| other.title.to_lowercase() == lower) {
                None => break true,
                Some(other) if other.text == block.text => break false,
                Some(_) => title = format!("{} ({number})", block.title),
            }
            number += 1;
        };
        if isNew {
            blocks.push(OwnBlock { title, text: block.text });
        }
    }
}

fn hasHeading(text: &str, title: &str) -> bool {
    let heading = format!("## {title}");
    text.lines().any(|line| line.trim_end() == heading)
}

fn append(text: &str, title: &str, body: &str) -> String {
    let before = text.trim_end();
    let gap = if before.is_empty() { "" } else { "\n\n" };
    format!("{before}{gap}## {title}\n\n{body}\n")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Behavior,
    Project,
    Classes,
    Comments,
    Naming,
    Tests,
    Git,
    Answers,
}

impl Block {
    pub const ALL: [Block; 8] = [
        Block::Behavior,
        Block::Project,
        Block::Classes,
        Block::Comments,
        Block::Naming,
        Block::Tests,
        Block::Git,
        Block::Answers,
    ];

    pub fn title(self, language: Language) -> &'static str {
        self.parts(language).0
    }

    /// El título ya está en el texto.
    pub fn isIn(self, text: &str, language: Language) -> bool {
        hasHeading(text, self.title(language))
    }

    /// Añade el bloque al final, separado por una línea en blanco.
    pub fn addTo(self, text: &str, language: Language) -> String {
        let (title, body) = self.parts(language);
        append(text, title, body)
    }

    fn parts(self, language: Language) -> (&'static str, &'static str) {
        let (spanish, english) = match self {
            Block::Behavior => (
                (
                    "Forma de actuar",
                    "- Lee el código relacionado antes de cambiar nada y sigue su estilo.\n\
                     - Haz solo lo que se pide. Si ves otro problema, dilo sin arreglarlo.\n\
                     - Si el encargo se puede entender de varias formas y cambia el resultado, pregunta antes.\n\
                     - No añadas dependencias sin consultarlo.\n\
                     - No des algo por terminado sin comprobarlo. Si no has podido, dilo.",
                ),
                (
                    "How to work",
                    "- Read the related code before changing anything and follow its style.\n\
                     - Do only what is asked. If you see another problem, mention it without fixing it.\n\
                     - If the request can be read in several ways that change the result, ask first.\n\
                     - Do not add dependencies without asking.\n\
                     - Do not call something done without checking it. If you could not, say so.",
                ),
            ),
            Block::Project => (
                (
                    "Proyecto",
                    "- Qué es: [una frase].\n\
                     - Compilar: `[orden]`\n\
                     - Probar: `[orden]`\n\
                     - Revisar el estilo: `[orden]`\n\
                     - Carpetas importantes: `[ruta]`, [qué contiene].",
                ),
                (
                    "Project",
                    "- What it is: [one sentence].\n\
                     - Build: `[command]`\n\
                     - Test: `[command]`\n\
                     - Check the style: `[command]`\n\
                     - Important folders: `[path]`, [what is in it].",
                ),
            ),
            Block::Classes => (
                (
                    "Clases y estructura",
                    "- Una clase por archivo, con una sola responsabilidad.\n\
                     - Orden dentro de la clase: constantes, campos, constructor, métodos públicos y métodos privados.\n\
                     - Todo privado salvo lo que se use desde fuera.\n\
                     - Prefiere la composición a la herencia.\n\
                     - Divide las funciones de más de 40 líneas.",
                ),
                (
                    "Classes and structure",
                    "- One class per file, with a single responsibility.\n\
                     - Order inside the class: constants, fields, constructor, public methods and private methods.\n\
                     - Everything private unless it is used from outside.\n\
                     - Prefer composition over inheritance.\n\
                     - Split functions longer than 40 lines.",
                ),
            ),
            Block::Comments => (
                (
                    "Comentarios",
                    "- En español, breves y con frases completas.\n\
                     - Explica el porqué, no lo que ya dice el código.\n\
                     - Documenta las clases y funciones públicas en una o dos líneas.\n\
                     - No dejes código comentado ni comentarios sobre el cambio que acabas de hacer.",
                ),
                (
                    "Comments",
                    "- In English, short and in full sentences.\n\
                     - Explain why, not what the code already says.\n\
                     - Document public classes and functions in one or two lines.\n\
                     - Do not leave commented-out code or comments about the change you have just made.",
                ),
            ),
            Block::Naming => (
                (
                    "Nombres",
                    "- Clases en `PascalCase`; variables y funciones en `camelCase`; constantes en `MAYUSCULAS`.\n\
                     - Nombres completos y descriptivos, sin abreviaturas.\n\
                     - Las funciones empiezan por un verbo; los booleanos, por `is`, `has` o `can`.",
                ),
                (
                    "Naming",
                    "- Classes in `PascalCase`; variables and functions in `camelCase`; constants in `UPPER_CASE`.\n\
                     - Full, descriptive names without abbreviations.\n\
                     - Functions start with a verb; booleans start with `is`, `has` or `can`.",
                ),
            ),
            Block::Tests => (
                (
                    "Pruebas",
                    "- Cada función nueva y cada error corregido llevan su prueba.\n\
                     - Ejecuta las pruebas antes de terminar y enseña los fallos tal cual.\n\
                     - No cambies una prueba solo para que pase.",
                ),
                (
                    "Tests",
                    "- Every new feature and every fixed bug comes with a test.\n\
                     - Run the tests before finishing and show failures as they are.\n\
                     - Do not change a test just to make it pass.",
                ),
            ),
            Block::Git => (
                (
                    "Git",
                    "- No hagas commit ni push si no lo pido.\n\
                     - Mensajes en español, en infinitivo y con menos de 72 caracteres en la primera línea.\n\
                     - Un commit por cambio, sin mezclar arreglos que no tienen relación.",
                ),
                (
                    "Git",
                    "- Do not commit or push unless I ask.\n\
                     - Messages in English, in the imperative and with a first line under 72 characters.\n\
                     - One commit per change, without mixing unrelated fixes.",
                ),
            ),
            Block::Answers => (
                (
                    "Respuestas",
                    "- Responde en español, directo y sin repetir lo que he dicho.\n\
                     - Al terminar, resume qué ha cambiado y qué falta por comprobar.\n\
                     - Si algo es una suposición, dilo.",
                ),
                (
                    "Answers",
                    "- Answer in English, straight to the point and without repeating what I said.\n\
                     - When you finish, sum up what changed and what is left to check.\n\
                     - If something is an assumption, say so.",
                ),
            ),
        };
        if language == Language::Spanish { spanish } else { english }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takesTheTitleFromTheSelection() {
        let block = OwnBlock::fromSelection("\n## Mi estilo \n\n- Uno\n- Dos\n\n");
        assert_eq!(block, OwnBlock { title: "Mi estilo".into(), text: "- Uno\n- Dos".into() });
        assert_eq!(OwnBlock::fromSelection("- Uno").title, "");
        assert_eq!(block.addTo("a\n"), "a\n\n## Mi estilo\n\n- Uno\n- Dos\n");
        assert!(block.isIn(&block.addTo("")));
    }

    #[test]
    fn mergesWithoutLosingAnything() {
        let block = |title: &str, text: &str| OwnBlock { title: title.into(), text: text.into() };
        let mut blocks = vec![block("Estilo", "a")];
        let saved = [block("estilo", "b"), block("Estilo", "a"), block("Git", " c "), block("", "d")];
        let expected = [block("Estilo", "a"), block("estilo (2)", "b"), block("Git", "c")];
        merge(&mut blocks, &saved);
        assert_eq!(blocks, expected);
        merge(&mut blocks, &saved);
        assert_eq!(blocks, expected, "repetirlo no duplica nada");
    }

    #[test]
    fn addsBlocksOnceAndKeepsTheText() {
        let language = Language::Spanish;
        let mut text = "# Mis normas\n\nAlgo.\n\n\n".to_owned();
        for block in Block::ALL {
            assert!(!block.isIn(&text, language));
            text = block.addTo(&text, language);
            assert!(block.isIn(&text, language));
        }
        assert!(text.starts_with("# Mis normas\n\nAlgo.\n\n## Forma de actuar\n\n- Lee"));
        assert!(!text.contains("\n\n\n") && !text.contains("\n "));
        assert!(Block::Git.addTo("", language).starts_with("## Git\n"));
    }
}
