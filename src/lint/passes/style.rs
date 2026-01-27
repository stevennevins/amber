// Style Lint Passes
// Lints related to code style and readability.

use crate::lint::context::LintContext;
use crate::lint::diag::{LintDiagnostic, Span, Suggestion, Applicability};
use crate::lint::ids::LintId;
use crate::lint::levels::Level;
use crate::lint::passes::LateLintPass;

/// Lint pass for detecting nested if-else that could be if-chains.
pub struct NestedIfElseLint;

impl NestedIfElseLint {
    pub fn new() -> Self {
        NestedIfElseLint
    }
}

impl Default for NestedIfElseLint {
    fn default() -> Self {
        Self::new()
    }
}

impl LateLintPass for NestedIfElseLint {
    fn name(&self) -> &'static str {
        "nested_if_else"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: [LintId; 1] = [LintId::new_const("style::nested_if_else")];
        &IDS
    }

    // Note: The actual implementation will integrate with the AST
    // This is a placeholder that shows the structure
    fn check_source(&mut self, _ctx: &mut LintContext) {
        // The actual check will be done when we have access to the AST
        // This will be called from the compiler pipeline
    }
}

/// Helper function to emit a nested if-else warning.
/// This is called from the existing compiler code to emit the lint.
pub fn emit_nested_if_else_lint(
    ctx: &mut LintContext,
    span: Span,
) {
    let lint_id = LintId::new("style::nested_if_else");

    if ctx.is_lint_allowed(&lint_id) {
        return;
    }

    let diag = LintDiagnostic::new(
        lint_id,
        Level::Warn,
        span,
        "Nested if-else can be simplified using if-chain".to_string(),
    )
    .with_help("Use 'else if' instead of nested if inside else block".to_string());

    ctx.emit(diag);
}

/// Lint pass for detecting variables that could be const.
pub struct PreferConstLint;

impl PreferConstLint {
    pub fn new() -> Self {
        PreferConstLint
    }
}

impl Default for PreferConstLint {
    fn default() -> Self {
        Self::new()
    }
}

impl LateLintPass for PreferConstLint {
    fn name(&self) -> &'static str {
        "prefer_const"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: [LintId; 1] = [LintId::new_const("style::prefer_const")];
        &IDS
    }

    fn check_source(&mut self, _ctx: &mut LintContext) {
        // Will integrate with the scope tracking to detect unmodified variables
    }
}

/// Helper function to emit a prefer-const warning.
pub fn emit_prefer_const_lint(
    ctx: &mut LintContext,
    span: Span,
    var_name: &str,
) {
    let lint_id = LintId::new("style::prefer_const");

    if ctx.is_lint_allowed(&lint_id) {
        return;
    }

    let diag = LintDiagnostic::new(
        lint_id,
        Level::Warn,
        span,
        format!("Variable '{}' is never modified, consider using 'const'", var_name),
    )
    .with_suggestion(Suggestion::new(
        "Replace 'let' with 'const'".to_string(),
        span,
        format!("const {}", var_name),
        Applicability::MaybeIncorrect, // Not machine-applicable because we don't have full context
    ));

    ctx.emit(diag);
}

/// Lint pass for detecting unused variables.
pub struct UnusedVariableLint;

impl UnusedVariableLint {
    pub fn new() -> Self {
        UnusedVariableLint
    }
}

impl Default for UnusedVariableLint {
    fn default() -> Self {
        Self::new()
    }
}

impl LateLintPass for UnusedVariableLint {
    fn name(&self) -> &'static str {
        "unused_variable"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: [LintId; 1] = [LintId::new_const("style::unused_variable")];
        &IDS
    }

    fn check_source(&mut self, _ctx: &mut LintContext) {
        // Will integrate with scope tracking
    }
}

/// Helper function to emit an unused variable warning.
pub fn emit_unused_variable_lint(
    ctx: &mut LintContext,
    span: Span,
    var_name: &str,
) {
    let lint_id = LintId::new("style::unused_variable");

    if ctx.is_lint_allowed(&lint_id) {
        return;
    }

    let diag = LintDiagnostic::new(
        lint_id,
        Level::Warn,
        span,
        format!("Unused variable '{}'", var_name),
    )
    .with_help(format!("If this is intentional, prefix the name with underscore: '_{}'", var_name));

    ctx.emit(diag);
}
