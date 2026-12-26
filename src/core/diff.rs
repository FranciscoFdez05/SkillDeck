//! Diferencias entre dos textos, con bloques que se aceptan por separado.

use similar::{ChangeTag, TextDiff};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// Líneas iguales, con su salto final.
    Same(Vec<String>),
    Change {
        removed: Vec<String>,
        added: Vec<String>,
        accepted: bool,
    },
}

pub fn compare(old: &str, new: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    for change in TextDiff::from_lines(old, new).iter_all_changes() {
        let value: &str = change.value();
        let line = value.to_owned();
        match (change.tag(), blocks.last_mut()) {
            (ChangeTag::Equal, Some(Block::Same(lines))) => lines.push(line),
            (ChangeTag::Equal, _) => blocks.push(Block::Same(vec![line])),
            (ChangeTag::Delete, Some(Block::Change { removed, .. })) => removed.push(line),
            (ChangeTag::Insert, Some(Block::Change { added, .. })) => added.push(line),
            (ChangeTag::Delete, _) => {
                blocks.push(Block::Change { removed: vec![line], added: Vec::new(), accepted: false });
            }
            (ChangeTag::Insert, _) => {
                blocks.push(Block::Change { removed: Vec::new(), added: vec![line], accepted: false });
            }
        }
    }
    blocks
}

/// Texto original con solo los bloques aceptados.
pub fn apply(blocks: &[Block]) -> String {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::Same(lines) => lines,
            Block::Change { added, accepted: true, .. } => added,
            Block::Change { removed, .. } => removed,
        })
        .map(String::as_str)
        .collect()
}

pub fn hasChanges(blocks: &[Block]) -> bool {
    blocks.iter().any(|block| matches!(block, Block::Change { .. }))
}

pub fn setAll(blocks: &mut [Block], value: bool) {
    for block in blocks {
        if let Block::Change { accepted, .. } = block {
            *accepted = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appliesOnlyWhatIsAccepted() {
        let (old, new) = ("a\nb\nc\nd\ne", "a\nB\nc\nd\nnuevo\ne\n");
        let mut blocks = compare(old, new);
        assert_eq!(apply(&blocks), old);
        setAll(&mut blocks, true);
        assert_eq!(apply(&blocks), new);
        setAll(&mut blocks, false);
        if let Some(Block::Change { accepted, .. }) = blocks.get_mut(1) {
            *accepted = true;
        }
        assert_eq!(apply(&blocks), "a\nB\nc\nd\ne");
        assert!(!hasChanges(&compare(old, old)));
    }
}
