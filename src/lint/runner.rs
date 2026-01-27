//! Lint runner that orchestrates lint execution.

use crate::modules::block::Block;
use crate::utils::ParserMetadata;
use heraclitus_compiler::prelude::Message;
use super::context::{LintConfig, LintContext, LintRunOptions, LintRunResult};
use super::diag::LintDiagnostic;
use super::registry::{global_registry, LintRegistry};
use super::pass::LateLintPass;
use super::visitor::walk_late;
use super::passes;

/// Runs all registered late (typed) lints on the given block.
pub fn run_late_lints(
    block: &Block,
    meta: &ParserMetadata,
    options: &LintRunOptions,
) -> LintRunResult {
    let registry = global_registry();
    let mut ctx = LintContext::new(meta, &options.config, registry);

    // Run all registered late lint passes
    let mut late_passes = passes::late_passes();
    for pass in &mut late_passes {
        walk_late(pass.as_mut(), &mut ctx, block);
    }

    // Extract unknown lint warnings before consuming context
    let unknown_lint_warnings = ctx.take_unknown_lint_warnings();
    let diagnostics = ctx.into_diagnostics();
    LintRunResult::new(diagnostics).with_unknown_lint_warnings(unknown_lint_warnings)
}

/// Runs a single late lint pass on the given block.
pub fn run_single_late_pass<P: LateLintPass>(
    pass: &mut P,
    block: &Block,
    meta: &ParserMetadata,
    config: &LintConfig,
) -> Vec<LintDiagnostic> {
    let registry = global_registry();
    let mut ctx = LintContext::new(meta, config, registry);
    walk_late(pass, &mut ctx, block);
    ctx.into_diagnostics()
}

/// Converts lint diagnostics to compiler messages.
pub fn diagnostics_to_messages(
    diagnostics: &[LintDiagnostic],
    meta: &ParserMetadata,
) -> Vec<Message> {
    diagnostics
        .iter()
        .map(|d| d.to_message(meta))
        .collect()
}

/// Entry point for linting a source file.
///
/// This is the public API for LSP integration.
pub fn lint_source(
    block: &Block,
    meta: &ParserMetadata,
    options: &LintRunOptions,
) -> LintRunResult {
    let mut result = LintRunResult::new(Vec::new());

    if options.run_late_lints {
        let late_result = run_late_lints(block, meta, options);
        result.diagnostics.extend(late_result.diagnostics);
        result.has_errors = result.has_errors || late_result.has_errors;
        result.unknown_lint_warnings.extend(late_result.unknown_lint_warnings);
    }

    result
}
