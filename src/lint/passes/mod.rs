// Lint Passes Module
// Defines the traits for lint passes and the runner that executes them.

use super::context::LintContext;
use super::ids::LintId;

/// The stage at which a lint pass runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LintStage {
    /// Early stage: after parsing, before type checking.
    /// Lints at this stage only have access to syntax/structure.
    Early,
    /// Late stage: after type checking, before translation.
    /// Lints at this stage have access to type information.
    Late,
    /// Bash stage: after translation, on generated Bash or IR.
    /// Lints at this stage check for Bash-specific issues.
    Bash,
}

/// Trait for early lint passes (run after parsing, before type checking).
/// These lints only have access to the AST structure.
pub trait EarlyLintPass: Send + Sync {
    /// Returns the name of this pass.
    fn name(&self) -> &'static str;

    /// Returns the lint IDs this pass can emit.
    fn lint_ids(&self) -> &'static [LintId];

    /// Called once at the start of linting a file.
    fn check_source(&mut self, _ctx: &mut LintContext) {}

    /// Called for each statement (placeholder for AST-aware checking).
    fn check_stmt(&mut self, _ctx: &mut LintContext, _stmt: &()) {}

    /// Called for each expression (placeholder for AST-aware checking).
    fn check_expr(&mut self, _ctx: &mut LintContext, _expr: &()) {}

    /// Called at the end of linting a file.
    fn finish(&mut self, _ctx: &mut LintContext) {}
}

/// Trait for late lint passes (run after type checking, before translation).
/// These lints have access to type information.
pub trait LateLintPass: Send + Sync {
    /// Returns the name of this pass.
    fn name(&self) -> &'static str;

    /// Returns the lint IDs this pass can emit.
    fn lint_ids(&self) -> &'static [LintId];

    /// Called once at the start of linting a file.
    fn check_source(&mut self, _ctx: &mut LintContext) {}

    /// Called for each statement with type information.
    fn check_stmt(&mut self, _ctx: &mut LintContext, _stmt: &()) {}

    /// Called for each expression with type information.
    fn check_expr(&mut self, _ctx: &mut LintContext, _expr: &()) {}

    /// Called at the end of linting a file.
    fn finish(&mut self, _ctx: &mut LintContext) {}
}

/// Trait for Bash/IR lint passes (run after translation).
pub trait BashLintPass: Send + Sync {
    /// Returns the name of this pass.
    fn name(&self) -> &'static str;

    /// Returns the lint IDs this pass can emit.
    fn lint_ids(&self) -> &'static [LintId];

    /// Called with the generated Bash code.
    fn check_bash(&mut self, _ctx: &mut LintContext, _bash: &str) {}
}

/// Runner that executes lint passes.
pub struct LintPassRunner {
    /// Registered early passes.
    early_passes: Vec<Box<dyn EarlyLintPass>>,
    /// Registered late passes.
    late_passes: Vec<Box<dyn LateLintPass>>,
    /// Registered Bash passes.
    bash_passes: Vec<Box<dyn BashLintPass>>,
}

impl LintPassRunner {
    /// Creates a new lint pass runner.
    pub fn new() -> Self {
        LintPassRunner {
            early_passes: Vec::new(),
            late_passes: Vec::new(),
            bash_passes: Vec::new(),
        }
    }

    /// Creates a runner with all built-in passes registered.
    pub fn with_builtin_passes() -> Self {
        let mut runner = Self::new();
        register_builtin_passes(&mut runner);
        runner
    }

    /// Registers an early lint pass.
    pub fn register_early_pass(&mut self, pass: Box<dyn EarlyLintPass>) {
        self.early_passes.push(pass);
    }

    /// Registers a late lint pass.
    pub fn register_late_pass(&mut self, pass: Box<dyn LateLintPass>) {
        self.late_passes.push(pass);
    }

    /// Registers a Bash lint pass.
    pub fn register_bash_pass(&mut self, pass: Box<dyn BashLintPass>) {
        self.bash_passes.push(pass);
    }

    /// Runs all early passes on the given context.
    pub fn run_early_passes(&mut self, ctx: &mut LintContext) {
        for pass in &mut self.early_passes {
            // Check if any of the pass's lints are suppressed
            let all_suppressed = pass
                .lint_ids()
                .iter()
                .all(|id| ctx.is_lint_allowed(id));

            if !all_suppressed {
                pass.check_source(ctx);
                pass.finish(ctx);
            }
        }
    }

    /// Runs all late passes on the given context.
    pub fn run_late_passes(&mut self, ctx: &mut LintContext) {
        for pass in &mut self.late_passes {
            let all_suppressed = pass
                .lint_ids()
                .iter()
                .all(|id| ctx.is_lint_allowed(id));

            if !all_suppressed {
                pass.check_source(ctx);
                pass.finish(ctx);
            }
        }
    }

    /// Runs all Bash passes on the generated code.
    pub fn run_bash_passes(&mut self, ctx: &mut LintContext, bash: &str) {
        for pass in &mut self.bash_passes {
            let all_suppressed = pass
                .lint_ids()
                .iter()
                .all(|id| ctx.is_lint_allowed(id));

            if !all_suppressed {
                pass.check_bash(ctx, bash);
            }
        }
    }

    /// Returns the number of registered passes.
    pub fn pass_count(&self) -> usize {
        self.early_passes.len() + self.late_passes.len() + self.bash_passes.len()
    }
}

impl Default for LintPassRunner {
    fn default() -> Self {
        Self::new()
    }
}

/// Registers all built-in lint passes.
fn register_builtin_passes(runner: &mut LintPassRunner) {
    // Built-in passes will be added here as they are implemented
    // For now, we start with no passes - they will be added incrementally
    let _ = runner; // Suppress unused warning
}

// Submodules for specific pass categories
pub mod style;
pub mod correctness;
