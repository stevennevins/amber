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
                let mut unknown_lints: Vec<String> = Vec::new();
                for directive in &func.lint_directives {
                    let level = directive_level_to_lint_level(directive.level);
                    if !ctx.is_valid_lint_id(&directive.lint_id) {
                        unknown_lints.push(directive.lint_id.clone());
                    }
                    overrides.insert(directive.lint_id.clone(), level);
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
