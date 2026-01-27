// Lint Context Module
// Provides the context for lint passes to access source, emit diagnostics, etc.

use std::collections::HashSet;

use super::diag::{LintDiagnostic, Span};
use super::ids::LintId;
use super::levels::Level;
use super::registry::LintRegistry;
use super::suppression::{Directive, ScopedSuppressions};

/// The context provided to lint passes during analysis.
/// This struct provides access to source code, type information (when available),
/// and the ability to emit diagnostics.
pub struct LintContext<'a> {
    /// Path to the file being linted.
    file_path: &'a str,
    /// Source code of the file.
    source: &'a str,
    /// Collected diagnostics.
    diagnostics: Vec<LintDiagnostic>,
    /// Suppression tracking for nested scopes.
    suppressions: ScopedSuppressions,
    /// Set of lint IDs that are explicitly suppressed.
    suppressed_lints: HashSet<String>,
    /// Reference to the lint registry.
    registry: Option<&'a LintRegistry>,
    /// Whether to suppress all warnings (e.g., during first-pass typechecking).
    suppress_all_warnings: bool,
}

impl<'a> LintContext<'a> {
    /// Creates a new lint context.
    pub fn new(file_path: &'a str, source: &'a str) -> Self {
        LintContext {
            file_path,
            source,
            diagnostics: Vec::new(),
            suppressions: ScopedSuppressions::new(),
            suppressed_lints: HashSet::new(),
            registry: None,
            suppress_all_warnings: false,
        }
    }

    /// Creates a new lint context with a registry.
    pub fn with_registry(file_path: &'a str, source: &'a str, registry: &'a LintRegistry) -> Self {
        LintContext {
            file_path,
            source,
            diagnostics: Vec::new(),
            suppressions: ScopedSuppressions::new(),
            suppressed_lints: HashSet::new(),
            registry: Some(registry),
            suppress_all_warnings: false,
        }
    }

    /// Returns the file path being linted.
    pub fn file_path(&self) -> &str {
        self.file_path
    }

    /// Returns the source code being linted.
    pub fn source(&self) -> &str {
        self.source
    }

    /// Returns the collected diagnostics.
    pub fn diagnostics(&self) -> &[LintDiagnostic] {
        &self.diagnostics
    }

    /// Takes ownership of the collected diagnostics.
    pub fn take_diagnostics(&mut self) -> Vec<LintDiagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    /// Sets whether to suppress all warnings.
    pub fn set_suppress_warnings(&mut self, suppress: bool) {
        self.suppress_all_warnings = suppress;
    }

    /// Emits a lint diagnostic.
    /// The diagnostic will be filtered based on suppression rules.
    pub fn emit(&mut self, diag: LintDiagnostic) {
        // If suppressing all warnings, skip warning-level diagnostics
        if self.suppress_all_warnings && diag.level == Level::Warn {
            return;
        }

        // Check if this specific lint is suppressed
        if self.is_lint_allowed(&diag.id) {
            return;
        }

        // Check suppression map
        let default_level = self
            .registry
            .and_then(|r| r.get(&diag.id))
            .map(|def| def.default_level)
            .unwrap_or(Level::Warn);

        let resolved_level = self.suppressions.resolve_level(&diag.id, default_level);

        if resolved_level == Level::Allow {
            return;
        }

        // Update the diagnostic level if needed
        let mut diag = diag;
        if resolved_level != diag.level {
            diag.level = resolved_level;
        }

        self.diagnostics.push(diag);
    }

    /// Emits a warning for a specific lint.
    pub fn warn(&mut self, lint_id: LintId, span: Span, message: String) {
        self.emit(LintDiagnostic::new(lint_id, Level::Warn, span, message));
    }

    /// Emits an error for a specific lint.
    pub fn error(&mut self, lint_id: LintId, span: Span, message: String) {
        self.emit(LintDiagnostic::new(lint_id, Level::Deny, span, message));
    }

    /// Suppresses a specific lint by ID.
    pub fn suppress_lint(&mut self, lint_id: LintId) {
        self.suppressed_lints.insert(lint_id.as_str().to_string());
    }

    /// Checks if a lint is currently allowed (suppressed).
    pub fn is_lint_allowed(&self, lint_id: &LintId) -> bool {
        self.suppressed_lints.contains(lint_id.as_str())
    }

    /// Adds a directive to the current scope.
    pub fn add_directive(&mut self, directive: Directive) {
        self.suppressions.add_directive(directive);
    }

    /// Pushes a new scope for suppression tracking.
    pub fn push_scope(&mut self) {
        self.suppressions.push_scope();
    }

    /// Pops the current scope for suppression tracking.
    pub fn pop_scope(&mut self) {
        self.suppressions.pop_scope();
    }

    /// Gets a slice of source code by span.
    pub fn snippet(&self, span: Span) -> &str {
        let start = span.start.min(self.source.len());
        let end = span.end.min(self.source.len());
        &self.source[start..end]
    }

    /// Gets the line number for a byte offset.
    pub fn line_number(&self, offset: usize) -> usize {
        self.source[..offset.min(self.source.len())]
            .chars()
            .filter(|&c| c == '\n')
            .count()
            + 1
    }

    /// Gets the column number for a byte offset.
    pub fn column_number(&self, offset: usize) -> usize {
        let offset = offset.min(self.source.len());
        let last_newline = self.source[..offset]
            .rfind('\n')
            .map(|pos| pos + 1)
            .unwrap_or(0);
        offset - last_newline + 1
    }

    /// Returns true if there are any error-level diagnostics.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.level.is_error())
    }

    /// Returns the count of diagnostics at each level.
    pub fn counts(&self) -> DiagnosticCounts {
        let mut counts = DiagnosticCounts::default();
        for diag in &self.diagnostics {
            match diag.level {
                Level::Allow => {}
                Level::Warn => counts.warnings += 1,
                Level::Deny => counts.errors += 1,
                Level::Forbid => counts.errors += 1,
            }
        }
        counts
    }
}

/// Counts of diagnostics by level.
#[derive(Clone, Copy, Debug, Default)]
pub struct DiagnosticCounts {
    pub warnings: usize,
    pub errors: usize,
}

impl DiagnosticCounts {
    pub fn total(&self) -> usize {
        self.warnings + self.errors
    }
}

/// Options for running lints.
#[derive(Clone, Debug, Default)]
pub struct LintRunOptions {
    /// Minimum level to report (diagnostics below this are filtered out).
    pub min_level: Option<Level>,
    /// Whether to apply fixes.
    pub fix_mode: FixMode,
    /// Whether to include timing stats.
    pub include_stats: bool,
}

/// Fix mode for lint runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FixMode {
    /// Don't apply any fixes.
    #[default]
    None,
    /// Apply machine-applicable fixes.
    Apply,
    /// Check if fixes are available but don't apply them.
    Check,
}

/// Result of a lint run.
#[derive(Clone, Debug, Default)]
pub struct LintRunResult {
    /// Diagnostics produced by the lint run.
    pub diagnostics: Vec<LintDiagnostic>,
    /// Edits applied (if fix mode was Apply).
    pub applied_edits: Vec<AppliedEdit>,
    /// Stats about the lint run.
    pub stats: Option<LintStats>,
}

/// An edit that was applied.
#[derive(Clone, Debug)]
pub struct AppliedEdit {
    pub lint_id: String,
    pub file_path: String,
    pub span: Span,
    pub replacement: String,
}

/// Statistics about a lint run.
#[derive(Clone, Debug, Default)]
pub struct LintStats {
    pub duration_ms: u64,
    pub files_checked: usize,
    pub lints_triggered: usize,
    pub fixes_applied: usize,
}

/// Public API function for linting source code.
/// This is the main entry point for the LSP and other tools.
pub fn lint_source(
    file_path: &str,
    source: &str,
    options: &LintRunOptions,
    registry: &LintRegistry,
) -> LintRunResult {
    let mut ctx = LintContext::with_registry(file_path, source, registry);

    // Run lint passes here (placeholder - actual passes would be run)
    // This would be filled in when lint passes are integrated

    let mut result = LintRunResult {
        diagnostics: ctx.take_diagnostics(),
        applied_edits: Vec::new(),
        stats: None,
    };

    // Filter by minimum level if specified
    if let Some(min_level) = options.min_level {
        result.diagnostics.retain(|d| d.level >= min_level);
    }

    // Apply fixes if requested
    if options.fix_mode == FixMode::Apply {
        // Placeholder for fix application logic
        // Would sort edits, check for conflicts, and apply
    }

    result
}
