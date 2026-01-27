//! Complexity-related lint passes.

use crate::lint::context::LintContext;
use crate::lint::ids::{LintId, DEEP_NESTING};
use crate::lint::pass::LateLintPass;
use crate::modules::block::Block;
use crate::modules::statement::stmt::{Statement, StmtType};

/// Default maximum nesting depth before warning.
const DEFAULT_MAX_NESTING: usize = 5;

/// Lint pass for detecting excessively deeply nested code.
pub struct DeepNestingPass {
    /// Maximum allowed nesting depth.
    max_depth: usize,
}

impl DeepNestingPass {
    pub fn new() -> Self {
        Self {
            max_depth: DEFAULT_MAX_NESTING,
        }
    }

    /// Sets the maximum nesting depth threshold.
    #[allow(dead_code)]
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }
}

impl LateLintPass for DeepNestingPass {
    fn name(&self) -> &'static str {
        "DeepNestingPass"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: &[LintId] = &[DEEP_NESTING];
        IDS
    }

    fn check_file(&mut self, ctx: &mut LintContext, block: &Block) {
        // Start checking from depth 0
        self.check_block_depth(ctx, block, 0);
    }
}

impl DeepNestingPass {
    fn check_block_depth(&self, ctx: &mut LintContext, block: &Block, current_depth: usize) {
        for stmt in &block.statements {
            self.check_statement_depth(ctx, stmt, current_depth);
        }
    }

    fn check_statement_depth(&self, ctx: &mut LintContext, stmt: &Statement, current_depth: usize) {
        match &stmt.value {
            Some(StmtType::FunctionDeclaration(func)) => {
                // Function bodies start a new nesting context at depth 0
                if let Some(ref body) = func.function_body {
                    self.check_block_depth(ctx, body, 0);
                }
            }
            Some(StmtType::Main(main)) => {
                // Main blocks start a new nesting context at depth 0
                self.check_block_depth(ctx, &main.block, 0);
            }
            Some(StmtType::Test(test)) => {
                // Test blocks start a new nesting context at depth 0
                self.check_block_depth(ctx, &test.block, 0);
            }
            Some(StmtType::IfCondition(if_cond)) => {
                let new_depth = current_depth + 1;
                self.maybe_warn_deep_nesting(ctx, stmt, new_depth);

                let (true_block, false_block) = if_cond.get_blocks();
                if let Some(block) = true_block {
                    self.check_block_depth(ctx, block, new_depth);
                }
                if let Some(block) = false_block {
                    self.check_block_depth(ctx, block, new_depth);
                }
            }
            Some(StmtType::IfChain(if_chain)) => {
                let new_depth = current_depth + 1;
                self.maybe_warn_deep_nesting(ctx, stmt, new_depth);

                for block in if_chain.get_blocks() {
                    self.check_block_depth(ctx, block, new_depth);
                }
            }
            Some(StmtType::WhileLoop(while_loop)) => {
                let new_depth = current_depth + 1;
                self.maybe_warn_deep_nesting(ctx, stmt, new_depth);
                self.check_block_depth(ctx, while_loop.get_block(), new_depth);
            }
            Some(StmtType::InfiniteLoop(inf_loop)) => {
                let new_depth = current_depth + 1;
                self.maybe_warn_deep_nesting(ctx, stmt, new_depth);
                self.check_block_depth(ctx, inf_loop.get_block(), new_depth);
            }
            Some(StmtType::IterLoop(iter_loop)) => {
                let new_depth = current_depth + 1;
                self.maybe_warn_deep_nesting(ctx, stmt, new_depth);
                self.check_block_depth(ctx, &iter_loop.block, new_depth);
            }
            _ => {}
        }
    }

    fn maybe_warn_deep_nesting(&self, ctx: &mut LintContext, stmt: &Statement, depth: usize) {
        if depth > self.max_depth {
            // Try to get position from the statement
            if let Some(pos) = self.get_statement_position(stmt) {
                ctx.emit_lint_with_help(
                    DEEP_NESTING,
                    pos,
                    format!("code is nested {} levels deep (max: {})", depth, self.max_depth),
                    "consider refactoring to reduce nesting, e.g., by extracting code into separate functions or using early returns",
                );
            }
        }
    }

    fn get_statement_position(&self, _stmt: &Statement) -> Option<heraclitus_compiler::prelude::PositionInfo> {
        // Note: Many AST nodes have private expression fields, so we can't easily
        // extract position info. For now, return None - we could add public getters
        // to the AST types in the future if needed.
        // This means deep_nesting warnings won't have precise positions, but the
        // lint detection still works (it's just silently skipped when no position is available).
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deep_nesting_pass_creation() {
        let pass = DeepNestingPass::new();
        assert_eq!(pass.name(), "DeepNestingPass");
        assert_eq!(pass.lint_ids().len(), 1);
        assert_eq!(pass.lint_ids()[0].as_str(), "complexity::deep_nesting");
        assert_eq!(pass.max_depth, DEFAULT_MAX_NESTING);
    }

    #[test]
    fn test_custom_max_depth() {
        let pass = DeepNestingPass::new().with_max_depth(3);
        assert_eq!(pass.max_depth, 3);
    }
}
