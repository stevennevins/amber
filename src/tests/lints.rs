/// Tests for the linter framework.
/// UI tests verify lint warnings are emitted correctly.
/// Fix tests verify --fix applies corrections properly.

use crate::compiler::{AmberCompiler, CompilerOptions};
use crate::lint::context::LintConfig;
use pretty_assertions::assert_eq;
use std::fs;
use std::path::PathBuf;
use test_generator::test_resources;

/// Extract warning messages from compiler output.
/// Returns a list of warning message texts, one per line.
fn extract_warning_messages(messages: &[heraclitus_compiler::prelude::Message]) -> Vec<String> {
    messages
        .iter()
        .filter_map(|msg| msg.message.clone())
        .collect()
}

/// Run lint check on a file and return the warning messages
fn run_lint_check(input_path: &str) -> Vec<String> {
    let code = fs::read_to_string(input_path)
        .unwrap_or_else(|_| panic!("Failed to read test file: {}", input_path));

    let options = CompilerOptions::default()
        .with_lints(LintConfig::new());

    let compiler = AmberCompiler::new(code, Some(input_path.to_string()), options);

    match compiler.compile_with_diagnostics() {
        Ok((messages, _, _lint_diagnostics)) => {
            extract_warning_messages(&messages)
        }
        Err(err) => {
            // Compilation error - return as single error message
            vec![err.message.unwrap_or_else(|| "Unknown compilation error".to_string())]
        }
    }
}

/// UI lint test: verifies expected warnings are present
///
/// The .stderr file contains expected warning messages, one per line.
/// Lines starting with # are comments.
/// Lines starting with ! are negative patterns (should NOT appear).
fn ui_lint_test(input: &str) {
    let stderr_path = input.replace(".ab", ".stderr");

    // Get actual warnings
    let actual_warnings = run_lint_check(input);

    // Read expected patterns from .stderr file
    let expected_patterns: Vec<String> = if PathBuf::from(&stderr_path).exists() {
        fs::read_to_string(&stderr_path)
            .unwrap_or_else(|_| panic!("Failed to read stderr file: {}", stderr_path))
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
            .map(|s| s.to_string())
            .collect()
    } else {
        // No stderr file means we expect no warnings
        vec![]
    };

    // Check expected patterns
    for pattern in &expected_patterns {
        if pattern.starts_with('!') {
            // Negative pattern - should NOT appear
            let neg_pattern = pattern.trim_start_matches('!').trim();
            let found = actual_warnings.iter().any(|w| w.contains(neg_pattern));
            assert!(
                !found,
                "\n\nUnexpected warning found in {}:\n  Pattern '{}' should NOT appear but was found.\n\nActual warnings:\n{}\n",
                input,
                neg_pattern,
                actual_warnings.join("\n")
            );
        } else {
            // Positive pattern - should appear
            let found = actual_warnings.iter().any(|w| w.contains(pattern));
            assert!(
                found,
                "\n\nExpected warning not found in {}:\n  Pattern '{}' was not found.\n\nActual warnings:\n{}\n",
                input,
                pattern,
                actual_warnings.join("\n")
            );
        }
    }

    // If we expect no warnings, verify there are none
    if expected_patterns.is_empty() && !actual_warnings.is_empty() {
        panic!(
            "\n\nUnexpected warnings in {} (expected none):\n{}\n",
            input,
            actual_warnings.join("\n")
        );
    }
}

/// Autoload and run UI lint tests from tests/lints/ui/*.ab
#[test_resources("tests/lints/ui/*.ab")]
fn test_lint_ui(input: &str) {
    ui_lint_test(input);
}

// ============================================
// Fix Tests
// ============================================

use crate::lint::fix::apply_fixes_to_source;
use crate::lint::diag::{LintDiagnostic, Suggestion, TextEdit, Applicability};
use std::collections::HashMap;

/// Run lint check and apply fixes, returning the fixed source code.
fn run_lint_fix(input_path: &str) -> String {
    let code = fs::read_to_string(input_path)
        .unwrap_or_else(|_| panic!("Failed to read test file: {}", input_path));

    let mut lint_config = LintConfig::new();
    lint_config.fix_mode = true;

    let options = CompilerOptions::default()
        .with_lints(lint_config);

    let compiler = AmberCompiler::new(code.clone(), Some(input_path.to_string()), options);

    match compiler.compile_with_diagnostics() {
        Ok((_messages, _, lint_diagnostics)) => {
            // Collect all machine-applicable edits
            let edits: Vec<TextEdit> = lint_diagnostics
                .iter()
                .flat_map(|diag| &diag.suggestions)
                .filter(|s| s.applicability == Applicability::MachineApplicable)
                .flat_map(|s| &s.edits)
                .cloned()
                .collect();

            if edits.is_empty() {
                // No fixes to apply
                code
            } else {
                apply_fixes_to_source(&code, &edits).unwrap_or(code)
            }
        }
        Err(_) => {
            // Compilation error - return original code
            code
        }
    }
}

/// Fix lint test: compares fixed source against .fixed.ab snapshot
fn fix_lint_test(input: &str) {
    let fixed_path = input.replace(".ab", ".fixed.ab");

    // Get actual fixed code
    let actual_fixed = run_lint_fix(input);

    // Read expected fixed code
    let expected_fixed = if PathBuf::from(&fixed_path).exists() {
        fs::read_to_string(&fixed_path)
            .unwrap_or_else(|_| panic!("Failed to read fixed file: {}", fixed_path))
    } else {
        // No .fixed.ab file - expect no changes
        fs::read_to_string(input)
            .unwrap_or_else(|_| panic!("Failed to read input file: {}", input))
    };

    // Compare
    assert_eq!(
        actual_fixed.trim(),
        expected_fixed.trim(),
        "\n\nFix output mismatch for {}\n\nActual fixed:\n{}\n\nExpected fixed:\n{}\n",
        input,
        actual_fixed,
        expected_fixed
    );
}

/// Autoload and run fix lint tests from tests/lints/fix/*.ab
#[test_resources("tests/lints/fix/*.ab")]
fn test_lint_fix(input: &str) {
    // Skip .fixed.ab files
    if input.ends_with(".fixed.ab") {
        return;
    }
    fix_lint_test(input);
}

#[cfg(test)]
mod tests {
    use super::extract_warning_messages;

    #[test]
    fn test_extract_warnings_empty() {
        let messages: Vec<heraclitus_compiler::prelude::Message> = vec![];
        assert!(extract_warning_messages(&messages).is_empty());
    }
}
