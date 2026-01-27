//! Style-related lint passes.
//!
//! Note: The nested_if_else lint is already implemented in IfCondition's parser
//! via the existing warning system. The lint framework is used for new style lints.

use crate::lint::context::LintContext;
use crate::lint::ids::LintId;
use crate::lint::pass::LateLintPass;
use crate::modules::block::Block;

/// Example style lint pass (placeholder for future style lints).
///
/// The nested_if_else warning is already emitted by IfCondition during parsing,
/// so we don't duplicate it here. This pass exists to demonstrate the framework.
pub struct NestedIfElsePass;

impl NestedIfElsePass {
    pub fn new() -> Self {
        Self
    }
}

impl LateLintPass for NestedIfElsePass {
    fn name(&self) -> &'static str {
        "NestedIfElsePass"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        // This pass doesn't emit any lints directly - the warning is handled
        // by IfCondition during parsing. This is a no-op pass.
        &[]
    }

    fn check_file(&mut self, _ctx: &mut LintContext, _block: &Block) {
        // No-op: nested_if_else is already warned by IfCondition's parser
    }
}
