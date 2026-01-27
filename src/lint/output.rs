//! Output formatting for lint diagnostics.
//!
//! Supports text and JSON output formats for CLI and CI integration.

use super::diag::LintDiagnostic;

/// Output format for lint diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable text format (default).
    Text,
    /// JSON format for tooling integration.
    Json,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Text
    }
}

/// Escapes a string for JSON output.
fn escape_json_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c.is_control() => {
                result.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => result.push(c),
        }
    }
    result
}

/// Formats a lint diagnostic as JSON.
pub fn format_diagnostic_json(diag: &LintDiagnostic) -> String {
    let mut suggestions_json = String::from("[");
    for (i, s) in diag.suggestions.iter().enumerate() {
        if i > 0 {
            suggestions_json.push_str(", ");
        }
        let mut edits_json = String::from("[");
        for (j, e) in s.edits.iter().enumerate() {
            if j > 0 {
                edits_json.push_str(", ");
            }
            edits_json.push_str(&format!(
                r#"{{"start": {}, "end": {}, "replacement": "{}"}}"#,
                e.start,
                e.end,
                escape_json_string(&e.replacement)
            ));
        }
        edits_json.push(']');

        suggestions_json.push_str(&format!(
            r#"{{"message": "{}", "applicability": "{}", "edits": {}}}"#,
            escape_json_string(&s.message),
            s.applicability.as_str(),
            edits_json
        ));
    }
    suggestions_json.push(']');

    let file_str = diag
        .primary_span
        .path
        .as_ref()
        .map(|p| format!(r#""{}""#, escape_json_string(p)))
        .unwrap_or_else(|| "null".to_string());

    let help_str = diag
        .help
        .as_ref()
        .map(|h| format!(r#""{}""#, escape_json_string(h)))
        .unwrap_or_else(|| "null".to_string());

    // PositionInfo has: path, position (enum), start, len, data
    // start/len are the token indices in the token stream
    let start_offset = diag.primary_span.start;
    let len = diag.primary_span.len;

    format!(
        r#"{{"lint_id": "{}", "level": "{}", "message": "{}", "help": {}, "file": {}, "range": {{"start": {}, "len": {}}}, "suggestions": {}}}"#,
        escape_json_string(diag.id.as_str()),
        diag.level.as_str(),
        escape_json_string(&diag.message),
        help_str,
        file_str,
        start_offset,
        len,
        suggestions_json
    )
}

/// Formats multiple diagnostics as a JSON array.
pub fn format_diagnostics_json(diags: &[LintDiagnostic]) -> String {
    if diags.is_empty() {
        return "[]".to_string();
    }

    let json_diags: Vec<String> = diags.iter().map(format_diagnostic_json).collect();
    format!("[\n  {}\n]", json_diags.join(",\n  "))
}

/// Formats lint list output for --list-lints.
pub fn format_lint_list(registry: &super::registry::LintRegistry) -> String {
    let mut output = String::new();
    output.push_str("Available lints:\n\n");

    let mut lints: Vec<_> = registry.all_lints().collect();
    lints.sort_by_key(|l| l.id.as_str());

    for lint in lints {
        let fix_marker = if lint.has_fix { " [has fix]" } else { "" };
        output.push_str(&format!(
            "  {} ({}, default: {}){}\n    {}\n\n",
            lint.id, lint.group, lint.default_level, fix_marker, lint.summary
        ));
    }

    output
}

/// Formats lint explanation for --explain.
pub fn format_lint_explanation(
    lint_id: &str,
    registry: &super::registry::LintRegistry,
) -> Option<String> {
    registry.get(lint_id).map(|lint| {
        let mut output = String::new();
        output.push_str(&format!("Lint: {}\n", lint.id));
        output.push_str(&format!("Group: {}\n", lint.group));
        output.push_str(&format!("Default level: {}\n", lint.default_level));
        output.push_str(&format!(
            "Has fix: {}\n\n",
            if lint.has_fix { "yes" } else { "no" }
        ));
        output.push_str("Explanation:\n\n");
        output.push_str(lint.explanation);
        output
    })
}
