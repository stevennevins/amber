// Lint Diagnostics Module
// Provides structured diagnostic types for lint findings.

use super::ids::LintId;
use super::levels::Level;

/// A span representing a range in the source code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Start byte offset in the source.
    pub start: usize,
    /// End byte offset in the source (exclusive).
    pub end: usize,
}

impl Span {
    /// Creates a new span.
    pub const fn new(start: usize, end: usize) -> Self {
        Span { start, end }
    }

    /// Creates a span from line and column information.
    /// Note: This is a simplified version; actual implementation would need
    /// access to the source to compute byte offsets.
    pub fn from_line_col(line: usize, col: usize, length: usize) -> Self {
        // Placeholder - actual implementation needs source text
        Span {
            start: line * 100 + col, // Simplified placeholder
            end: line * 100 + col + length,
        }
    }

    /// Returns the length of the span in bytes.
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns true if the span is empty.
    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }

    /// Checks if this span overlaps with another span.
    pub fn overlaps(&self, other: &Span) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Merges two spans into one that covers both.
    pub fn merge(&self, other: &Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// A text edit that can be applied to fix a lint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    /// The span to replace.
    pub span: Span,
    /// The replacement text.
    pub replacement: String,
}

impl TextEdit {
    /// Creates a new text edit.
    pub fn new(span: Span, replacement: String) -> Self {
        TextEdit { span, replacement }
    }

    /// Creates an insertion at a specific position.
    pub fn insert(position: usize, text: String) -> Self {
        TextEdit {
            span: Span::new(position, position),
            replacement: text,
        }
    }

    /// Creates a deletion of a span.
    pub fn delete(span: Span) -> Self {
        TextEdit {
            span,
            replacement: String::new(),
        }
    }
}

/// How confident we are that a suggestion is correct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applicability {
    /// The fix is definitely correct and can be applied automatically.
    MachineApplicable,
    /// The fix might not be correct in all cases.
    MaybeIncorrect,
    /// The fix contains placeholders that need manual editing.
    HasPlaceholders,
}

impl Applicability {
    /// Returns true if this suggestion can be automatically applied.
    pub fn is_machine_applicable(&self) -> bool {
        matches!(self, Applicability::MachineApplicable)
    }
}

/// A suggested fix for a lint finding.
#[derive(Clone, Debug)]
pub struct Suggestion {
    /// Human-readable description of the fix.
    pub message: String,
    /// The edits to apply.
    pub edits: Vec<TextEdit>,
    /// How confident we are in this suggestion.
    pub applicability: Applicability,
}

impl Suggestion {
    /// Creates a new suggestion with a single edit.
    pub fn new(message: String, span: Span, replacement: String, applicability: Applicability) -> Self {
        Suggestion {
            message,
            edits: vec![TextEdit::new(span, replacement)],
            applicability,
        }
    }

    /// Creates a suggestion with multiple edits.
    pub fn with_edits(message: String, edits: Vec<TextEdit>, applicability: Applicability) -> Self {
        Suggestion {
            message,
            edits,
            applicability,
        }
    }
}

/// A lint diagnostic - a finding from a lint rule.
#[derive(Clone, Debug)]
pub struct LintDiagnostic {
    /// The lint that produced this diagnostic.
    pub id: LintId,
    /// The resolved severity level.
    pub level: Level,
    /// The primary span where the issue was found.
    pub primary_span: Span,
    /// The main diagnostic message.
    pub message: String,
    /// Optional help text.
    pub help: Option<String>,
    /// Additional notes.
    pub notes: Vec<String>,
    /// Suggested fixes.
    pub suggestions: Vec<Suggestion>,
}

impl LintDiagnostic {
    /// Creates a new lint diagnostic.
    pub fn new(id: LintId, level: Level, span: Span, message: String) -> Self {
        LintDiagnostic {
            id,
            level,
            primary_span: span,
            message,
            help: None,
            notes: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// Adds help text to the diagnostic.
    pub fn with_help(mut self, help: String) -> Self {
        self.help = Some(help);
        self
    }

    /// Adds a note to the diagnostic.
    pub fn with_note(mut self, note: String) -> Self {
        self.notes.push(note);
        self
    }

    /// Adds a suggestion to the diagnostic.
    pub fn with_suggestion(mut self, suggestion: Suggestion) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    /// Adds a machine-applicable suggestion.
    pub fn with_fix(mut self, message: String, replacement: String) -> Self {
        self.suggestions.push(Suggestion::new(
            message,
            self.primary_span,
            replacement,
            Applicability::MachineApplicable,
        ));
        self
    }

    /// Returns true if this diagnostic has any machine-applicable suggestions.
    pub fn has_fix(&self) -> bool {
        self.suggestions
            .iter()
            .any(|s| s.applicability.is_machine_applicable())
    }

    /// Returns all machine-applicable suggestions.
    pub fn get_fixes(&self) -> Vec<&Suggestion> {
        self.suggestions
            .iter()
            .filter(|s| s.applicability.is_machine_applicable())
            .collect()
    }
}

/// Converts a LintDiagnostic to a format suitable for JSON output.
#[derive(Clone, Debug)]
pub struct JsonDiagnostic {
    pub lint_id: String,
    pub level: String,
    pub message: String,
    pub help: Option<String>,
    pub file: String,
    pub range: JsonRange,
    pub suggestions: Vec<JsonSuggestion>,
}

#[derive(Clone, Debug)]
pub struct JsonRange {
    pub start: JsonPosition,
    pub end: JsonPosition,
}

#[derive(Clone, Debug)]
pub struct JsonPosition {
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug)]
pub struct JsonSuggestion {
    pub message: String,
    pub applicability: String,
    pub edits: Vec<JsonEdit>,
}

#[derive(Clone, Debug)]
pub struct JsonEdit {
    pub range: JsonRange,
    pub replacement: String,
}

impl LintDiagnostic {
    /// Converts to JSON-serializable format.
    /// Note: This requires source text to compute line/column positions.
    pub fn to_json(&self, file_path: &str, source: &str) -> JsonDiagnostic {
        let (start_line, start_col) = offset_to_line_col(source, self.primary_span.start);
        let (end_line, end_col) = offset_to_line_col(source, self.primary_span.end);

        JsonDiagnostic {
            lint_id: self.id.as_str().to_string(),
            level: self.level.as_str().to_string(),
            message: self.message.clone(),
            help: self.help.clone(),
            file: file_path.to_string(),
            range: JsonRange {
                start: JsonPosition {
                    line: start_line,
                    col: start_col,
                },
                end: JsonPosition {
                    line: end_line,
                    col: end_col,
                },
            },
            suggestions: self
                .suggestions
                .iter()
                .map(|s| JsonSuggestion {
                    message: s.message.clone(),
                    applicability: format!("{:?}", s.applicability),
                    edits: s
                        .edits
                        .iter()
                        .map(|e| {
                            let (sl, sc) = offset_to_line_col(source, e.span.start);
                            let (el, ec) = offset_to_line_col(source, e.span.end);
                            JsonEdit {
                                range: JsonRange {
                                    start: JsonPosition { line: sl, col: sc },
                                    end: JsonPosition { line: el, col: ec },
                                },
                                replacement: e.replacement.clone(),
                            }
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// Helper function to convert byte offset to line/column.
fn offset_to_line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut line = 1;
    let mut col = 1;
    let mut current_offset = 0;

    for ch in source.chars() {
        if current_offset >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
        current_offset += ch.len_utf8();
    }

    (line, col)
}

/// Helper function to convert line/column to byte offset.
pub fn line_col_to_offset(source: &str, line: usize, col: usize) -> usize {
    let mut current_line = 1;
    let mut current_col = 1;
    let mut offset = 0;

    for ch in source.chars() {
        if current_line == line && current_col == col {
            return offset;
        }
        if ch == '\n' {
            current_line += 1;
            current_col = 1;
        } else {
            current_col += 1;
        }
        offset += ch.len_utf8();
    }

    offset
}

// ============================================================================
// Adapter to integrate with existing Amber Message system
// ============================================================================

use heraclitus_compiler::prelude::{Message, PositionInfo, Metadata};
use crate::utils::metadata::ParserMetadata;

/// Adapter to convert LintDiagnostic to Amber's Message type.
pub struct MessageAdapter;

impl MessageAdapter {
    /// Converts a LintDiagnostic to an Amber Message using a PositionInfo.
    /// This is the primary way to create messages in the existing Amber system.
    pub fn to_message_with_position(
        diag: &LintDiagnostic,
        meta: &ParserMetadata,
        position: PositionInfo,
    ) -> Message {
        // Format the message with lint ID prefix
        let message_text = format!("[{}] {}", diag.id, diag.message);

        // Create the base message
        let mut message = match diag.level {
            Level::Allow => return Message::new_info_msg(message_text),
            Level::Warn => Message::new_warn_at_position(meta, position),
            Level::Deny | Level::Forbid => Message::new_err_at_position(meta, position),
        };

        message = message.message(message_text);

        // Add help text as comment if present
        if let Some(ref help) = diag.help {
            message = message.comment(help.clone());
        }

        // Add notes as additional comments
        for note in &diag.notes {
            message = message.comment(note.clone());
        }

        // Add suppression hint
        let suppress_hint = format!(
            "To suppress this lint, use '#[allow({})]' or the legacy '#[{}]' flag if available",
            diag.id,
            legacy_flag_name(&diag.id)
        );
        message = message.comment(suppress_hint);

        message
    }

    /// Creates a simple message without position information.
    /// Use this when position info is not available.
    pub fn to_simple_message(diag: &LintDiagnostic) -> Message {
        let message_text = format!("[{}] {}", diag.id, diag.message);

        let mut message = match diag.level {
            Level::Allow => Message::new_info_msg(message_text.clone()),
            Level::Warn => Message::new_warn_msg(message_text.clone()),
            Level::Deny | Level::Forbid => Message::new_err_msg(message_text.clone()),
        };

        message = message.message(message_text);

        if let Some(ref help) = diag.help {
            message = message.comment(help.clone());
        }

        for note in &diag.notes {
            message = message.comment(note.clone());
        }

        message
    }

    /// Emits a LintDiagnostic to ParserMetadata using a PositionInfo.
    pub fn emit_to_meta_with_position(
        diag: &LintDiagnostic,
        meta: &mut ParserMetadata,
        position: PositionInfo,
    ) {
        let message = Self::to_message_with_position(diag, meta, position);
        meta.add_message(message);
    }
}

/// Gets the legacy flag name for a lint ID if one exists.
pub fn legacy_flag_name(lint_id: &LintId) -> String {
    match lint_id.as_str() {
        "style::nested_if_else" => "allow_nested_if_else".to_string(),
        "correctness::absurd_cast" => "allow_absurd_cast".to_string(),
        "correctness::dead_code" => "allow_dead_code".to_string(),
        "style::camel_case" => "allow_camel_case".to_string(),
        _ => format!("allow_{}", lint_id.name()),
    }
}
