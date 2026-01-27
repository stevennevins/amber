//! Correctness-related lint passes.

use crate::lint::context::LintContext;
use crate::lint::ids::{LintId, UNREACHABLE_CODE, ALWAYS_TRUE_CONDITION};
use crate::lint::pass::LateLintPass;
use crate::modules::block::Block;
use crate::modules::statement::stmt::{Statement, StmtType};
use crate::modules::condition::ifcond::IfCondition;

/// Lint pass for detecting unreachable code after return/fail/break/continue.
pub struct UnreachableCodePass;

impl UnreachableCodePass {
    pub fn new() -> Self {
        Self
    }
}

impl LateLintPass for UnreachableCodePass {
    fn name(&self) -> &'static str {
        "UnreachableCodePass"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: &[LintId] = &[UNREACHABLE_CODE];
        IDS
    }

    fn check_file(&mut self, ctx: &mut LintContext, block: &Block) {
        self.check_block_for_unreachable(ctx, block);
    }
}

impl UnreachableCodePass {
    fn check_block_for_unreachable(&self, ctx: &mut LintContext, block: &Block) {
        let statements = &block.statements;
        let mut terminator_info: Option<(&'static str, heraclitus_compiler::prelude::PositionInfo)> = None;

        for stmt in statements.iter() {
            if let Some((terminator_kind, ref pos)) = terminator_info {
                // This statement is unreachable - report at the terminator's position
                ctx.emit_lint_with_help(
                    UNREACHABLE_CODE,
                    pos.clone(),
                    format!("code after `{}` is unreachable", terminator_kind),
                    "any code following this statement will never be executed",
                );
                // Only warn about the first unreachable block
                break;
            }

            // Check if this statement is a terminator and get its position
            if let Some((kind, pos)) = Self::get_terminator_info(stmt) {
                terminator_info = Some((kind, pos));
            }

            // Recursively check nested blocks
            self.check_nested_blocks(ctx, stmt);
        }
    }

    /// Returns the terminator kind and position if this is a terminating statement.
    fn get_terminator_info(stmt: &Statement) -> Option<(&'static str, heraclitus_compiler::prelude::PositionInfo)> {
        match &stmt.value {
            Some(StmtType::Return(ret)) => {
                ret.expr.position.clone().map(|pos| ("return", pos))
            }
            Some(StmtType::Fail(fail)) => {
                fail.expr.position.clone().map(|pos| ("fail", pos))
            }
            Some(StmtType::Break(_)) => {
                // Break doesn't have public position, skip for now
                None
            }
            Some(StmtType::Continue(_)) => {
                // Continue doesn't have public position, skip for now
                None
            }
            _ => None,
        }
    }

    fn check_nested_blocks(&self, ctx: &mut LintContext, stmt: &Statement) {
        match &stmt.value {
            Some(StmtType::FunctionDeclaration(func)) => {
                if let Some(ref body) = func.function_body {
                    self.check_block_for_unreachable(ctx, body);
                }
            }
            Some(StmtType::IfCondition(if_cond)) => {
                let (true_block, false_block) = if_cond.get_blocks();
                if let Some(block) = true_block {
                    self.check_block_for_unreachable(ctx, block);
                }
                if let Some(block) = false_block {
                    self.check_block_for_unreachable(ctx, block);
                }
            }
            Some(StmtType::IfChain(if_chain)) => {
                for block in if_chain.get_blocks() {
                    self.check_block_for_unreachable(ctx, block);
                }
            }
            Some(StmtType::WhileLoop(while_loop)) => {
                self.check_block_for_unreachable(ctx, while_loop.get_block());
            }
            Some(StmtType::InfiniteLoop(inf_loop)) => {
                self.check_block_for_unreachable(ctx, inf_loop.get_block());
            }
            Some(StmtType::IterLoop(iter_loop)) => {
                self.check_block_for_unreachable(ctx, &iter_loop.block);
            }
            Some(StmtType::Main(main)) => {
                self.check_block_for_unreachable(ctx, &main.block);
            }
            Some(StmtType::Test(test)) => {
                self.check_block_for_unreachable(ctx, &test.block);
            }
            _ => {}
        }
    }

}

/// Lint pass for detecting conditions that are always true or false.
/// Note: Basic constant condition detection is already done in the compiler.
/// This pass provides additional coverage through the lint framework.
pub struct AlwaysTrueConditionPass;

impl AlwaysTrueConditionPass {
    pub fn new() -> Self {
        Self
    }
}

impl LateLintPass for AlwaysTrueConditionPass {
    fn name(&self) -> &'static str {
        "AlwaysTrueConditionPass"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: &[LintId] = &[ALWAYS_TRUE_CONDITION];
        IDS
    }

    fn check_if(&mut self, _ctx: &mut LintContext, _if_cond: &IfCondition) {
        // The compiler already detects constant conditions during type checking.
        // This pass exists to integrate with the lint framework for suppressibility.
        // The actual detection is done by IfCondition::warn_dead_code in ifcond.rs.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unreachable_code_pass_creation() {
        let pass = UnreachableCodePass::new();
        assert_eq!(pass.name(), "UnreachableCodePass");
        assert_eq!(pass.lint_ids().len(), 1);
        assert_eq!(pass.lint_ids()[0].as_str(), "correctness::unreachable_code");
    }

    #[test]
    fn test_always_true_condition_pass_creation() {
        let pass = AlwaysTrueConditionPass::new();
        assert_eq!(pass.name(), "AlwaysTrueConditionPass");
        assert_eq!(pass.lint_ids().len(), 1);
        assert_eq!(pass.lint_ids()[0].as_str(), "correctness::always_true_condition");
    }
}
