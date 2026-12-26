//! Conserva los finales de línea al guardar.

/// Aplica al texto editado (con `\n`) los finales de línea del original. Las
/// líneas sin cambios conservan el suyo aunque el archivo los mezcle.
pub fn restoreLineEndings(original: &str, edited: &str) -> String {
    if !original.contains('\r') {
        return edited.to_owned();
    }
    let normalized = original.replace("\r\n", "\n");
    if normalized == edited {
        return original.to_owned();
    }
    let originalLines: Vec<&str> = original.split_inclusive('\n').collect();
    let crlfCount = originalLines.iter().filter(|line| line.ends_with("\r\n")).count();
    let mainEnding = if crlfCount * 2 >= originalLines.len() { "\r\n" } else { "\n" };
    let diff = similar::TextDiff::from_lines(normalized.as_str(), edited);
    let mut result = String::with_capacity(original.len().max(edited.len()));
    for change in diff.iter_all_changes() {
        match (change.tag(), change.old_index()) {
            (similar::ChangeTag::Equal, Some(index)) => result.push_str(originalLines[index]),
            (similar::ChangeTag::Insert, _) => {
                let value: &str = change.value();
                match value.strip_suffix('\n') {
                    Some(line) => {
                        result.push_str(line);
                        result.push_str(mainEnding);
                    }
                    None => result.push_str(value),
                }
            }
            _ => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keepsLineEndings() {
        let mixed = "a\r\nb\nc\r\n";
        assert_eq!(restoreLineEndings(mixed, "a\nb\nc\n"), mixed);
        assert_eq!(restoreLineEndings(mixed, "a\nb\nnueva\nc\n"), "a\r\nb\nnueva\r\nc\r\n");
        assert_eq!(restoreLineEndings("a\nb\n", "a\nx\n"), "a\nx\n");
        assert_eq!(restoreLineEndings("a\r\nb", "a\nb\nc"), "a\r\nb\r\nc");
    }
}
