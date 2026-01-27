//! Lint diagnostic types and conversion to compiler messages.

use heraclitus_compiler::prelude::{Message, MessageType, PositionInfo};
use crate::utils::ParserMetadata;
use super::ids::LintId;
use super::levels::Level;

/// How applicable a suggested fix is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applicability {
    /// The fix is guaranteed to be correct and can be applied automatically.
    MachineApplicable,
    /// The fix might be correct but should be reviewed by a human.
    MaybeIncorrect,
    /// The fix contains placeholders that need to be filled in.
    HasPlaceholders,
}

impl Applicability {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MachineApplicable => "MachineApplicable",
            Self::MaybeIncorrect => "MaybeIncorrect",
            Self::HasPlaceholders => "HasPlaceholders",
        }
    }
}

/// A text edit representing a replacement in source code.
#[derive(Debug, Clone)]
pub struct TextEdit {
    /// The start position of the edit (byte offset).
    pub start: usize,
    /// The end position of the edit (byte offset).
    pub end: usize,
    /// The replacement text.
    pub replacement: String,
}

impl TextEdit {
    pub fn new(start: usize, end: usize, replacement: impl Into<String>) -> Self {
        Self {
            start,
            end,
            replacement: replacement.into(),
        }
    }

    /// Creates an insertion edit at a position.
    pub fn insert(pos: usize, text: impl Into<String>) -> Self {
        Self::new(pos, pos, text)
    }

    /// Creates a deletion edit for a range.
    pub fn delete(start: usize, end: usize) -> Self {
        Self::new(start, end, "")
    }
}

/// A suggestion for fixing a lint issue.
#[derive(Debug, Clone)]
pub struct Suggestion {
    /// A human-readable description of the fix.
    pub message: String,
    /// The text edits to apply.
    pub edits: Vec<TextEdit>,
    /// How applicable this fix is.
    pub applicability: Applicability,
}

impl Suggestion {
    pub fn new(message: impl Into<String>, edits: Vec<TextEdit>, applicability: Applicability) -> Self {
        Self {
            message: message.into(),
            edits,
            applicability,
        }
    }

    /// Creates a simple single-edit suggestion.
    pub fn simple(
        message: impl Into<String>,
        start: usize,
        end: usize,
        replacement: impl Into<String>,
        applicability: Applicability,
    ) -> Self {
        Self::new(
            message,
            vec![TextEdit::new(start, end, replacement)],
            applicability,
        )
    }

    /// Returns true if this suggestion can be applied automatically.
    pub fn is_machine_applicable(&self) -> bool {
        matches!(self.applicability, Applicability::MachineApplicable)
    }
}

/// A lint diagnostic with all associated information.
#[derive(Debug, Clone)]
pub struct LintDiagnostic {
    /// The lint that triggered this diagnostic.
    pub id: LintId,
    /// The resolved severity level.
    pub level: Level,
    /// The primary source location.
    pub primary_span: PositionInfo,
    /// The main diagnostic message.
    pub message: String,
    /// Optional help text explaining how to fix the issue.
    pub help: Option<String>,
    /// Additional notes providing context.
    pub notes: Vec<String>,
    /// Suggested fixes.
    pub suggestions: Vec<Suggestion>,
}

impl LintDiagnostic {
    /// Creates a new lint diagnostic.
    pub fn new(id: LintId, level: Level, span: PositionInfo, message: impl Into<String>) -> Self {
        Self {
            id,
            level,
            primary_span: span,
            message: message.into(),
            help: None,
            notes: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// Adds help text to the diagnostic.
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Adds a note to the diagnostic.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Adds a suggestion to the diagnostic.
    pub fn with_suggestion(mut self, suggestion: Suggestion) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    /// Converts this lint diagnostic to a compiler Message.
    pub fn to_message(&self, meta: &ParserMetadata) -> Message {
        let kind = match self.level {
            Level::Allow => return Message::new_info_msg(""), // Should never happen
            Level::Warn => MessageType::Warning,
            Level::Deny | Level::Forbid => MessageType::Error,
        };

        // Format the message with lint ID
        let formatted_message = format!("[{}] {}", self.id, self.message);

        let mut msg = match kind {
            MessageType::Warning => Message::new_warn_at_position(meta, self.primary_span.clone()),
            MessageType::Error => Message::new_err_at_position(meta, self.primary_span.clone()),
            _ => unreachable!(),
        };

        msg = msg.message(formatted_message);

        // Add help text as a comment
        if let Some(help) = &self.help {
            msg = msg.comment(help.clone());
        }

        // Add notes
        for note in &self.notes {
            msg = msg.comment(format!("Note: {}", note));
        }

        // Add suggestion info if available
        if let Some(suggestion) = self.suggestions.first() {
            if suggestion.is_machine_applicable() {
                msg = msg.comment(format!("Suggestion: {} (--fix to apply)", suggestion.message));
            } else {
                msg = msg.comment(format!("Suggestion: {}", suggestion.message));
            }
        }

        msg
    }
}

/// A builder for creating lint diagnostics.
pub struct DiagnosticBuilder {
    id: LintId,
    level: Level,
    span: PositionInfo,
    message: String,
    help: Option<String>,
    notes: Vec<String>,
    suggestions: Vec<Suggestion>,
}

impl DiagnosticBuilder {
    pub fn new(id: LintId, level: Level, span: PositionInfo, message: impl Into<String>) -> Self {
        Self {
            id,
            level,
            span,
            message: message.into(),
            help: None,
            notes: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn suggestion(mut self, suggestion: Suggestion) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    pub fn build(self) -> LintDiagnostic {
        LintDiagnostic {
            id: self.id,
            level: self.level,
            primary_span: self.span,
            message: self.message,
            help: self.help,
            notes: self.notes,
            suggestions: self.suggestions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_edit_insert() {
        let edit = TextEdit::insert(10, "foo");
        assert_eq!(edit.start, 10);
        assert_eq!(edit.end, 10);
        assert_eq!(edit.replacement, "foo");
    }

    #[test]
    fn test_text_edit_delete() {
        let edit = TextEdit::delete(5, 15);
        assert_eq!(edit.start, 5);
        assert_eq!(edit.end, 15);
        assert_eq!(edit.replacement, "");
    }

    #[test]
    fn test_suggestion_machine_applicable() {
        let suggestion = Suggestion::simple(
            "Use if-chain instead",
            0,
            10,
            "replacement",
            Applicability::MachineApplicable,
        );
        assert!(suggestion.is_machine_applicable());
    }
}
