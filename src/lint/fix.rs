//! Fix application engine for --fix and LSP code actions.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use super::diag::{Applicability, LintDiagnostic, TextEdit};

/// Result of applying fixes.
#[derive(Debug)]
pub struct FixResult {
    /// Number of fixes successfully applied.
    pub applied: usize,
    /// Number of fixes skipped due to conflicts.
    pub skipped: usize,
    /// Files that were modified.
    pub modified_files: Vec<String>,
    /// Errors encountered during fix application.
    pub errors: Vec<String>,
}

impl FixResult {
    pub fn new() -> Self {
        Self {
            applied: 0,
            skipped: 0,
            modified_files: Vec::new(),
            errors: Vec::new(),
        }
    }
}

impl Default for FixResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Applies machine-applicable fixes from diagnostics to source files.
///
/// Only applies fixes with `Applicability::MachineApplicable`.
/// Handles conflicts by skipping overlapping edits.
pub fn apply_fixes(diagnostics: &[LintDiagnostic], source_map: &HashMap<String, String>) -> FixResult {
    let mut result = FixResult::new();

    // Group edits by file
    let mut edits_by_file: HashMap<String, Vec<(&LintDiagnostic, &TextEdit)>> = HashMap::new();

    for diag in diagnostics {
        for suggestion in &diag.suggestions {
            if suggestion.applicability != Applicability::MachineApplicable {
                continue;
            }

            let file_path = diag
                .primary_span
                .path
                .as_ref()
                .map(|p| p.to_string())
                .unwrap_or_default();

            if file_path.is_empty() {
                continue;
            }

            for edit in &suggestion.edits {
                edits_by_file
                    .entry(file_path.clone())
                    .or_default()
                    .push((diag, edit));
            }
        }
    }

    // Apply edits to each file
    for (file_path, mut edits) in edits_by_file {
        let source = match source_map.get(&file_path) {
            Some(s) => s.clone(),
            None => match fs::read_to_string(&file_path) {
                Ok(s) => s,
                Err(e) => {
                    result.errors.push(format!("Failed to read {}: {}", file_path, e));
                    continue;
                }
            },
        };

        // Sort edits by position (reverse order for safe application)
        edits.sort_by(|a, b| b.1.start.cmp(&a.1.start));

        // Deduplicate identical edits and check for conflicting edits
        let mut applied_ranges: Vec<(usize, usize, &str)> = Vec::new();
        let mut applicable_edits: Vec<&TextEdit> = Vec::new();

        for (_diag, edit) in &edits {
            // Check if this is an identical edit (same range AND same replacement)
            let is_duplicate = applied_ranges
                .iter()
                .any(|(start, end, replacement)| {
                    edit.start == *start && edit.end == *end && edit.replacement == *replacement
                });

            if is_duplicate {
                // Silently skip identical edits (don't count as skipped/conflict)
                continue;
            }

            let overlaps = applied_ranges
                .iter()
                .any(|(start, end, _)| {
                    (edit.start >= *start && edit.start < *end)
                        || (edit.end > *start && edit.end <= *end)
                        || (edit.start <= *start && edit.end >= *end)
                });

            if overlaps {
                result.skipped += 1;
            } else {
                applied_ranges.push((edit.start, edit.end, &edit.replacement));
                applicable_edits.push(edit);
            }
        }

        // Apply non-conflicting edits
        let mut modified_source = source;
        let mut file_applied = 0;
        for edit in applicable_edits {
            if edit.start <= modified_source.len()
                && edit.end <= modified_source.len()
                && modified_source.is_char_boundary(edit.start)
                && modified_source.is_char_boundary(edit.end)
            {
                modified_source.replace_range(edit.start..edit.end, &edit.replacement);
                file_applied += 1;
                result.applied += 1;
            } else {
                result.skipped += 1;
            }
        }

        // Write back if changes were made to THIS file
        if file_applied > 0 {
            match fs::write(&file_path, &modified_source) {
                Ok(_) => {
                    result.modified_files.push(file_path);
                }
                Err(e) => {
                    result.errors.push(format!("Failed to write {}: {}", file_path, e));
                }
            }
        }
    }

    result
}

/// Applies fixes to source code in memory (for LSP).
pub fn apply_fixes_to_source(source: &str, edits: &[TextEdit]) -> Result<String, String> {
    // Deduplicate identical edits (same position and replacement)
    let mut unique_edits: Vec<&TextEdit> = Vec::new();
    for edit in edits {
        let is_duplicate = unique_edits.iter().any(|e| {
            e.start == edit.start && e.end == edit.end && e.replacement == edit.replacement
        });
        if !is_duplicate {
            unique_edits.push(edit);
        }
    }

    // Sort edits by position (reverse order)
    unique_edits.sort_by(|a, b| b.start.cmp(&a.start));

    // Check for conflicts (overlapping edits with different replacements)
    for window in unique_edits.windows(2) {
        let (later, earlier) = (window[0], window[1]);
        // Since sorted in reverse, later.start >= earlier.start
        // Conflict if later.start < earlier.end
        if later.start < earlier.end {
            return Err("Conflicting edits detected".to_string());
        }
    }

    // Apply edits
    let mut result = source.to_string();
    for edit in unique_edits {
        if edit.start > result.len() || edit.end > result.len() {
            return Err(format!(
                "Edit range {}..{} out of bounds for source length {}",
                edit.start,
                edit.end,
                result.len()
            ));
        }
        // Validate UTF-8 char boundaries to prevent panic on multibyte characters
        if !result.is_char_boundary(edit.start) {
            return Err(format!(
                "Edit start position {} is not a valid UTF-8 character boundary",
                edit.start
            ));
        }
        if !result.is_char_boundary(edit.end) {
            return Err(format!(
                "Edit end position {} is not a valid UTF-8 character boundary",
                edit.end
            ));
        }
        result.replace_range(edit.start..edit.end, &edit.replacement);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_single_edit() {
        let source = "hello world";
        let edits = vec![TextEdit::new(6, 11, "universe")];
        let result = apply_fixes_to_source(source, &edits).unwrap();
        assert_eq!(result, "hello universe");
    }

    #[test]
    fn test_apply_multiple_non_overlapping_edits() {
        let source = "aaa bbb ccc";
        let edits = vec![
            TextEdit::new(0, 3, "AAA"),
            TextEdit::new(8, 11, "CCC"),
        ];
        let result = apply_fixes_to_source(source, &edits).unwrap();
        assert_eq!(result, "AAA bbb CCC");
    }

    #[test]
    fn test_detect_overlapping_edits() {
        let source = "hello world";
        let edits = vec![
            TextEdit::new(0, 7, "hi"),
            TextEdit::new(5, 11, "everyone"),
        ];
        let result = apply_fixes_to_source(source, &edits);
        assert!(result.is_err());
    }

    #[test]
    fn test_insert_edit() {
        let source = "hello";
        let edits = vec![TextEdit::insert(5, " world")];
        let result = apply_fixes_to_source(source, &edits).unwrap();
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_delete_edit() {
        let source = "hello world";
        let edits = vec![TextEdit::delete(5, 11)];
        let result = apply_fixes_to_source(source, &edits).unwrap();
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_utf8_boundary_validation() {
        // 😀 is 4 bytes in UTF-8 (bytes 0-3)
        let source = "😀hello";
        // Try to edit at byte 1, which is in the middle of the emoji
        let edits = vec![TextEdit::new(1, 4, "x")];
        let result = apply_fixes_to_source(source, &edits);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("UTF-8 character boundary"));
    }

    #[test]
    fn test_utf8_valid_edit() {
        // 😀 is 4 bytes in UTF-8 (bytes 0-3)
        let source = "😀hello";
        // Edit starting at byte 4 (after the emoji) is valid
        let edits = vec![TextEdit::new(4, 9, "world")];
        let result = apply_fixes_to_source(source, &edits).unwrap();
        assert_eq!(result, "😀world");
    }

    #[test]
    fn test_identical_edits_deduplicated() {
        // When two lint rules produce the exact same fix, they should be deduplicated
        let source = "hello world";
        let edits = vec![
            TextEdit::new(6, 11, "universe"),
            TextEdit::new(6, 11, "universe"),  // Identical edit
        ];
        // Should succeed by deduplicating identical edits
        let result = apply_fixes_to_source(source, &edits).unwrap();
        assert_eq!(result, "hello universe");
    }

    #[test]
    fn test_same_position_different_replacement_conflicts() {
        // When two edits have the same position but different replacements, that's a real conflict
        let source = "hello world";
        let edits = vec![
            TextEdit::new(6, 11, "universe"),
            TextEdit::new(6, 11, "galaxy"),  // Same position, different replacement
        ];
        // This should fail - genuine conflict
        let result = apply_fixes_to_source(source, &edits);
        assert!(result.is_err());
    }
}
