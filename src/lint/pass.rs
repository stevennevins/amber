//! Lint pass traits for different compilation stages.

use crate::modules::block::Block;
use crate::modules::statement::stmt::{Statement, StmtType};
use crate::modules::expression::expr::{Expr, ExprType};
use crate::modules::function::declaration::FunctionDeclaration;
use crate::modules::condition::ifcond::IfCondition;
use crate::modules::condition::ifchain::IfChain;
use super::context::LintContext;
use super::ids::LintId;

/// A lint pass that runs on the AST before type checking.
///
/// Early passes have access to the AST structure but not type information.
/// Use this for syntax-driven lints that don't need type info.
pub trait EarlyLintPass {
    /// Returns the name of this pass for debugging.
    fn name(&self) -> &'static str;

    /// Returns the lint IDs that this pass checks.
    fn lint_ids(&self) -> &'static [LintId];

    /// Called once at the start of linting a file.
    fn check_file(&mut self, _ctx: &mut LintContext, _block: &Block) {}

    /// Called for each statement.
    fn check_stmt(&mut self, _ctx: &mut LintContext, _stmt: &Statement) {}

    /// Called for each expression.
    fn check_expr(&mut self, _ctx: &mut LintContext, _expr: &Expr) {}

    /// Called for each function declaration.
    fn check_fn(&mut self, _ctx: &mut LintContext, _func: &FunctionDeclaration) {}
}

/// A lint pass that runs after type checking.
///
/// Late passes have access to full type information and resolved symbols.
/// This is the primary stage for Clippy-like semantic lints.
pub trait LateLintPass {
    /// Returns the name of this pass for debugging.
    fn name(&self) -> &'static str;

    /// Returns the lint IDs that this pass checks.
    fn lint_ids(&self) -> &'static [LintId];

    /// Called once at the start of linting a file.
    fn check_file(&mut self, _ctx: &mut LintContext, _block: &Block) {}

    /// Called for each statement.
    fn check_stmt(&mut self, _ctx: &mut LintContext, _stmt: &Statement) {}

    /// Called for each expression.
    fn check_expr(&mut self, _ctx: &mut LintContext, _expr: &Expr) {}

    /// Called for each function declaration.
    fn check_fn(&mut self, _ctx: &mut LintContext, _func: &FunctionDeclaration) {}

    /// Called for each if condition.
    fn check_if(&mut self, _ctx: &mut LintContext, _if_cond: &IfCondition) {}

    /// Called for each if chain.
    fn check_if_chain(&mut self, _ctx: &mut LintContext, _if_chain: &IfChain) {}
}

/// A lint pass that runs on the generated Bash code or IR.
pub trait BashLintPass {
    /// Returns the name of this pass for debugging.
    fn name(&self) -> &'static str;

    /// Returns the lint IDs that this pass checks.
    fn lint_ids(&self) -> &'static [LintId];

    /// Called with the rendered Bash code and optional source mapping.
    fn check_rendered_bash(
        &mut self,
        _ctx: &mut LintContext,
        _bash: &str,
        _mapping: Option<&BashSourceMap>,
    ) {
    }
}

/// Mapping from Bash line numbers to Amber source spans.
#[derive(Debug, Default)]
pub struct BashSourceMap {
    /// Maps Bash line ranges to Amber position info.
    entries: Vec<BashSourceMapEntry>,
}

#[derive(Debug)]
pub struct BashSourceMapEntry {
    pub bash_start_line: usize,
    pub bash_end_line: usize,
    pub amber_file: String,
    pub amber_start_line: usize,
    pub amber_end_line: usize,
}

impl BashSourceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(&mut self, entry: BashSourceMapEntry) {
        self.entries.push(entry);
    }

    /// Looks up the Amber source location for a Bash line number.
    pub fn lookup(&self, bash_line: usize) -> Option<&BashSourceMapEntry> {
        self.entries
            .iter()
            .find(|e| bash_line >= e.bash_start_line && bash_line <= e.bash_end_line)
    }
}

/// A boxed early lint pass.
pub type BoxedEarlyLintPass = Box<dyn EarlyLintPass + Send + Sync>;

/// A boxed late lint pass.
pub type BoxedLateLintPass = Box<dyn LateLintPass + Send + Sync>;

/// A boxed bash lint pass.
pub type BoxedBashLintPass = Box<dyn BashLintPass + Send + Sync>;

/// Macro to implement common pass boilerplate.
#[macro_export]
macro_rules! declare_lint_pass {
    ($name:ident => [$($lint:expr),* $(,)?]) => {
        impl $name {
            pub fn lint_ids_static() -> &'static [$crate::lint::ids::LintId] {
                static IDS: &[$crate::lint::ids::LintId] = &[$($lint),*];
                IDS
            }
        }
    };
}
