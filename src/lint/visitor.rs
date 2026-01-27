//! AST visitor utilities for lint passes.
//!
//! Provides AST traversal for running lint passes. Due to many AST fields being
//! private, this visitor focuses on what's publicly accessible and lets passes
//! handle type-specific logic.

use std::collections::HashMap;
use std::collections::HashSet;
use crate::modules::block::Block;
use crate::modules::statement::stmt::{Statement, StmtType};
use crate::modules::expression::expr::Expr;
use crate::utils::cc_flags::{CCFlags, DirectiveLevel, LintDirective};
use super::context::LintContext;
use super::pass::LateLintPass;
use super::levels::Level;

/// Walks the AST and invokes late lint pass callbacks.
///
/// This is the primary visitor used for typed lints that run after type checking.
pub fn walk_late<P: LateLintPass + ?Sized>(pass: &mut P, ctx: &mut LintContext, block: &Block) {
    pass.check_file(ctx, block);
    walk_block_late(pass, ctx, block);
}

fn walk_block_late<P: LateLintPass + ?Sized>(pass: &mut P, ctx: &mut LintContext, block: &Block) {
    for stmt in &block.statements {
        walk_stmt_late(pass, ctx, stmt);
    }
}

fn walk_stmt_late<P: LateLintPass + ?Sized>(pass: &mut P, ctx: &mut LintContext, stmt: &Statement) {
    pass.check_stmt(ctx, stmt);

    if let Some(ref value) = stmt.value {
        match value {
            StmtType::Expr(expr) => walk_expr_late(pass, ctx, expr),
            StmtType::FunctionDeclaration(func) => {
                // Apply function-level lint suppression from CC flags (legacy)
                let mut overrides = cc_flags_to_lint_overrides(&func.flags);
                // Apply lint directives (canonical format including warn/deny/forbid)
                // Validate and collect unknown lint IDs
                // IMPORTANT: Respect forbid semantics - forbid cannot be overridden by allow/warn
                let mut unknown_lints: Vec<String> = Vec::new();
                for directive in &func.lint_directives {
                    let level = directive_level_to_lint_level(directive.level);
                    if ctx.is_valid_lint_id(&directive.lint_id) {
                        // Respect forbid semantics: if existing level is Forbid, don't weaken it
                        if let Some(existing_level) = overrides.get(&directive.lint_id) {
                            if *existing_level == Level::Forbid && level != Level::Forbid {
                                // Cannot weaken Forbid - skip this directive
                                continue;
                            }
                        }
                        // Only add valid lint IDs to scope overrides
                        overrides.insert(directive.lint_id.clone(), level);
                    } else {
                        unknown_lints.push(directive.lint_id.clone());
                    }
                }
                // Warn about unknown lints (after collecting to avoid multiple warnings)
                for lint_id in unknown_lints {
                    ctx.warn_unknown_lint(&lint_id);
                }
                ctx.push_scope(overrides);

                pass.check_fn(ctx, func);

                // Walk the function body if available
                if let Some(ref body) = func.function_body {
                    walk_block_late(pass, ctx, body);
                }

                ctx.pop_scope();
            }
            StmtType::IfCondition(if_cond) => {
                pass.check_if(ctx, if_cond);
                // Walk into the if/else blocks
                let (true_block, false_block) = if_cond.get_blocks();
                if let Some(block) = true_block {
                    walk_block_late(pass, ctx, block);
                }
                if let Some(block) = false_block {
                    walk_block_late(pass, ctx, block);
                }
            }
            StmtType::IfChain(if_chain) => {
                pass.check_if_chain(ctx, if_chain);
                // Walk into all condition blocks and the else block
                for block in if_chain.get_blocks() {
                    walk_block_late(pass, ctx, block);
                }
            }
            StmtType::Main(main) => {
                walk_block_late(pass, ctx, &main.block);
            }
            StmtType::Test(test) => {
                walk_block_late(pass, ctx, &test.block);
            }
            StmtType::Return(ret) => {
                walk_expr_late(pass, ctx, &ret.expr);
            }
            StmtType::WhileLoop(while_loop) => {
                walk_block_late(pass, ctx, while_loop.get_block());
            }
            StmtType::InfiniteLoop(infinite_loop) => {
                walk_block_late(pass, ctx, infinite_loop.get_block());
            }
            StmtType::IterLoop(iter_loop) => {
                walk_block_late(pass, ctx, &iter_loop.block);
            }
            // For other statement types, no nested blocks to walk
            _ => {}
        }
    }
}

fn walk_expr_late<P: LateLintPass + ?Sized>(pass: &mut P, ctx: &mut LintContext, expr: &Expr) {
    pass.check_expr(ctx, expr);
    // Note: Most expression fields are private, so the pass handles
    // any deeper inspection via check_expr
}

/// Converts legacy CCFlags to lint level overrides.
pub fn cc_flags_to_lint_overrides(flags: &HashSet<CCFlags>) -> HashMap<String, Level> {
    let mut overrides = HashMap::new();

    for flag in flags {
        match flag {
            CCFlags::AllowNestedIfElse => {
                overrides.insert("style::nested_if_else".to_string(), Level::Allow);
            }
            CCFlags::AllowCamelCase => {
                overrides.insert("style::camel_case".to_string(), Level::Allow);
            }
            CCFlags::AllowAbsurdCast => {
                overrides.insert("correctness::absurd_cast".to_string(), Level::Allow);
            }
            CCFlags::AllowDeadCode => {
                overrides.insert("correctness::dead_code".to_string(), Level::Allow);
            }
            CCFlags::AllowGenericReturn => {
                overrides.insert("style::generic_return".to_string(), Level::Allow);
            }
            CCFlags::AllowUnreachableCode => {
                overrides.insert("correctness::unreachable_code".to_string(), Level::Allow);
            }
            CCFlags::AllowDeepNesting => {
                overrides.insert("complexity::deep_nesting".to_string(), Level::Allow);
            }
            CCFlags::AllowNeedlessSubshell => {
                overrides.insert("perf::needless_subshell".to_string(), Level::Allow);
            }
            CCFlags::AllowRequiresBash5 => {
                overrides.insert("bash::requires_bash_5".to_string(), Level::Allow);
            }
            CCFlags::UndefinedFlag => {}
        }
    }

    overrides
}

/// Converts a DirectiveLevel to a lint Level.
pub fn directive_level_to_lint_level(level: DirectiveLevel) -> Level {
    match level {
        DirectiveLevel::Allow => Level::Allow,
        DirectiveLevel::Warn => Level::Warn,
        DirectiveLevel::Deny => Level::Deny,
        DirectiveLevel::Forbid => Level::Forbid,
    }
}

/// Converts LintDirectives to level overrides.
pub fn lint_directives_to_overrides(directives: &[LintDirective]) -> HashMap<String, Level> {
    let mut overrides = HashMap::new();
    for directive in directives {
        let level = directive_level_to_lint_level(directive.level);
        overrides.insert(directive.lint_id.clone(), level);
    }
    overrides
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cc_flags_to_lint_overrides_empty() {
        let flags = HashSet::new();
        let overrides = cc_flags_to_lint_overrides(&flags);
        assert!(overrides.is_empty());
    }

    #[test]
    fn test_cc_flags_to_lint_overrides_single() {
        let mut flags = HashSet::new();
        flags.insert(CCFlags::AllowNestedIfElse);
        let overrides = cc_flags_to_lint_overrides(&flags);
        assert_eq!(overrides.len(), 1);
        assert_eq!(overrides.get("style::nested_if_else"), Some(&Level::Allow));
    }

    #[test]
    fn test_cc_flags_to_lint_overrides_multiple() {
        let mut flags = HashSet::new();
        flags.insert(CCFlags::AllowNestedIfElse);
        flags.insert(CCFlags::AllowCamelCase);
        flags.insert(CCFlags::AllowDeadCode);
        let overrides = cc_flags_to_lint_overrides(&flags);
        assert_eq!(overrides.len(), 3);
        assert_eq!(overrides.get("style::nested_if_else"), Some(&Level::Allow));
        assert_eq!(overrides.get("style::camel_case"), Some(&Level::Allow));
        assert_eq!(overrides.get("correctness::dead_code"), Some(&Level::Allow));
    }

    #[test]
    fn test_cc_flags_to_lint_overrides_new_lints() {
        let mut flags = HashSet::new();
        flags.insert(CCFlags::AllowGenericReturn);
        flags.insert(CCFlags::AllowUnreachableCode);
        flags.insert(CCFlags::AllowDeepNesting);
        flags.insert(CCFlags::AllowNeedlessSubshell);
        flags.insert(CCFlags::AllowRequiresBash5);
        let overrides = cc_flags_to_lint_overrides(&flags);
        assert_eq!(overrides.len(), 5);
        assert_eq!(overrides.get("style::generic_return"), Some(&Level::Allow));
        assert_eq!(overrides.get("correctness::unreachable_code"), Some(&Level::Allow));
        assert_eq!(overrides.get("complexity::deep_nesting"), Some(&Level::Allow));
        assert_eq!(overrides.get("perf::needless_subshell"), Some(&Level::Allow));
        assert_eq!(overrides.get("bash::requires_bash_5"), Some(&Level::Allow));
    }

    #[test]
    fn test_cc_flags_undefined_flag_ignored() {
        let mut flags = HashSet::new();
        flags.insert(CCFlags::UndefinedFlag);
        let overrides = cc_flags_to_lint_overrides(&flags);
        assert!(overrides.is_empty());
    }

    #[test]
    fn test_directive_level_to_lint_level() {
        assert_eq!(directive_level_to_lint_level(DirectiveLevel::Allow), Level::Allow);
        assert_eq!(directive_level_to_lint_level(DirectiveLevel::Warn), Level::Warn);
        assert_eq!(directive_level_to_lint_level(DirectiveLevel::Deny), Level::Deny);
        assert_eq!(directive_level_to_lint_level(DirectiveLevel::Forbid), Level::Forbid);
    }

    #[test]
    fn test_lint_directives_to_overrides() {
        let directives = vec![
            LintDirective::new(DirectiveLevel::Allow, "style::camel_case".to_string()),
            LintDirective::new(DirectiveLevel::Warn, "correctness::dead_code".to_string()),
            LintDirective::new(DirectiveLevel::Deny, "style::nested_if_else".to_string()),
        ];
        let overrides = lint_directives_to_overrides(&directives);
        assert_eq!(overrides.len(), 3);
        assert_eq!(overrides.get("style::camel_case"), Some(&Level::Allow));
        assert_eq!(overrides.get("correctness::dead_code"), Some(&Level::Warn));
        assert_eq!(overrides.get("style::nested_if_else"), Some(&Level::Deny));
    }

    #[test]
    fn test_lint_directives_to_overrides_empty() {
        let directives: Vec<LintDirective> = vec![];
        let overrides = lint_directives_to_overrides(&directives);
        assert!(overrides.is_empty());
    }

    #[test]
    fn test_all_ccflags_have_overrides() {
        // Test that all CCFlags except UndefinedFlag produce overrides
        let all_flags = vec![
            CCFlags::AllowNestedIfElse,
            CCFlags::AllowAbsurdCast,
            CCFlags::AllowCamelCase,
            CCFlags::AllowDeadCode,
            CCFlags::AllowGenericReturn,
            CCFlags::AllowUnreachableCode,
            CCFlags::AllowDeepNesting,
            CCFlags::AllowNeedlessSubshell,
            CCFlags::AllowRequiresBash5,
        ];

        for flag in all_flags {
            let mut flags = HashSet::new();
            flags.insert(flag);
            let overrides = cc_flags_to_lint_overrides(&flags);
            assert_eq!(overrides.len(), 1, "CCFlag {:?} should produce exactly one override", flag);
            // All overrides should be Allow level
            for (_, level) in overrides.iter() {
                assert_eq!(*level, Level::Allow, "CCFlag overrides should all be Allow");
            }
        }
    }
}
