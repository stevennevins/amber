//! Style-related lint passes.
//!
//! Note: The nested_if_else lint is already implemented in IfCondition's parser
//! via the existing warning system. The lint framework is used for new style lints.

use heraclitus_compiler::prelude::PositionInfo;
use crate::lint::context::LintContext;
use crate::lint::ids::{LintId, GENERIC_RETURN};
use crate::lint::pass::LateLintPass;
use crate::modules::block::Block;
use crate::modules::function::declaration::FunctionDeclaration;
use crate::modules::types::Type;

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

/// Lint pass for detecting functions that return the Generic type.
///
/// Functions returning Generic lose type safety and make code harder to
/// understand. This lint suggests using a more specific return type.
pub struct GenericReturnPass;

impl GenericReturnPass {
    pub fn new() -> Self {
        Self
    }
}

impl LateLintPass for GenericReturnPass {
    fn name(&self) -> &'static str {
        "GenericReturnPass"
    }

    fn lint_ids(&self) -> &'static [LintId] {
        static IDS: &[LintId] = &[GENERIC_RETURN];
        IDS
    }

    fn check_fn(&mut self, ctx: &mut LintContext, func: &FunctionDeclaration) {
        // Check if the function returns a Generic type
        if func.returns == Type::Generic {
            // Get position from name token if available
            if let Some(ref tok) = func.name_token {
                let pos = PositionInfo::from_token(ctx.meta(), Some(tok.clone()));
                ctx.emit_lint_with_help(
                    GENERIC_RETURN,
                    pos,
                    format!("function `{}` returns a generic type", func.name),
                    "consider specifying a concrete return type for better type safety",
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generic_return_pass_creation() {
        let pass = GenericReturnPass::new();
        assert_eq!(pass.name(), "GenericReturnPass");
        assert_eq!(pass.lint_ids().len(), 1);
        assert_eq!(pass.lint_ids()[0].as_str(), "style::generic_return");
    }
}
