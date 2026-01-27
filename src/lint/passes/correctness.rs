// Correctness Lint Passes
// Lints that detect code that is outright wrong or will cause bugs.

use crate::lint::context::LintContext;
use crate::lint::diag::{LintDiagnostic, Span};
use crate::lint::ids::LintId;
use crate::lint::levels::Level;
use crate::lint::passes::LateLintPass;

/// Lint pass for detecting absurd casts.
pub struct AbsurdCastLint;

impl AbsurdCastLint {
    pub fn new() -> Self {
        AbsurdCastLint
    }
}

impl Default for AbsurdCastLint {
    fn default() -> Self {
        Self::new()
    }
}

impl LateLintPass for AbsurdCastLint {
    fn name(&self) -> &'static str {
        "absurd_cast"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: [LintId; 1] = [LintId::new_const("correctness::absurd_cast")];
        &IDS
    }

    fn check_source(&mut self, _ctx: &mut LintContext) {
        // Will integrate with type checking to detect absurd casts
    }
}

/// Helper function to emit an absurd cast warning.
pub fn emit_absurd_cast_lint(
    ctx: &mut LintContext,
    span: Span,
    from_type: &str,
    to_type: &str,
    reason: &str,
) {
    let lint_id = LintId::new("correctness::absurd_cast");

    if ctx.is_lint_allowed(&lint_id) {
        return;
    }

    let diag = LintDiagnostic::new(
        lint_id,
        Level::Warn,
        span,
        format!("Cast from '{}' to '{}' is {}", from_type, to_type, reason),
    )
    .with_help("Consider removing this cast or using a different approach".to_string());

    ctx.emit(diag);
}

/// Lint pass for detecting dead code.
pub struct DeadCodeLint;

impl DeadCodeLint {
    pub fn new() -> Self {
        DeadCodeLint
    }
}

impl Default for DeadCodeLint {
    fn default() -> Self {
        Self::new()
    }
}

impl LateLintPass for DeadCodeLint {
    fn name(&self) -> &'static str {
        "dead_code"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: [LintId; 1] = [LintId::new_const("correctness::dead_code")];
        &IDS
    }

    fn check_source(&mut self, _ctx: &mut LintContext) {
        // Will integrate with control flow analysis
    }
}

/// Helper function to emit a dead code warning.
pub fn emit_dead_code_lint(
    ctx: &mut LintContext,
    span: Span,
    reason: &str,
) {
    let lint_id = LintId::new("correctness::dead_code");

    if ctx.is_lint_allowed(&lint_id) {
        return;
    }

    let diag = LintDiagnostic::new(
        lint_id,
        Level::Warn,
        span,
        format!("This code will never be executed: {}", reason),
    )
    .with_help("Consider removing this unreachable code".to_string());

    ctx.emit(diag);
}

/// Lint pass for detecting conditions that are always true or false.
pub struct AlwaysTrueConditionLint;

impl AlwaysTrueConditionLint {
    pub fn new() -> Self {
        AlwaysTrueConditionLint
    }
}

impl Default for AlwaysTrueConditionLint {
    fn default() -> Self {
        Self::new()
    }
}

impl LateLintPass for AlwaysTrueConditionLint {
    fn name(&self) -> &'static str {
        "always_true_condition"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: [LintId; 1] = [LintId::new_const("correctness::always_true_condition")];
        &IDS
    }

    fn check_source(&mut self, _ctx: &mut LintContext) {
        // Will integrate with constant folding
    }
}

/// Helper function to emit an always-true condition warning.
pub fn emit_always_true_condition_lint(
    ctx: &mut LintContext,
    span: Span,
    is_true: bool,
    branch: &str,
) {
    let lint_id = LintId::new("correctness::dead_code"); // Use dead_code for now

    if ctx.is_lint_allowed(&lint_id) {
        return;
    }

    let diag = LintDiagnostic::new(
        lint_id,
        Level::Warn,
        span,
        format!(
            "Condition is always {}, '{}' block will never execute",
            if is_true { "true" } else { "false" },
            branch
        ),
    )
    .with_help("This may indicate a logic error in your code".to_string());

    ctx.emit(diag);
}
