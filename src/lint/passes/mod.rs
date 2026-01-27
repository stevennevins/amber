//! Lint pass implementations.
//!
//! This module contains all concrete lint pass implementations.

pub mod style;
pub mod correctness;
pub mod complexity;

use super::pass::BoxedLateLintPass;

/// Returns all registered late lint passes.
pub fn late_passes() -> Vec<BoxedLateLintPass> {
    vec![
        Box::new(style::NestedIfElsePass::new()),
        Box::new(style::GenericReturnPass::new()),
        Box::new(correctness::UnreachableCodePass::new()),
        Box::new(correctness::AlwaysTrueConditionPass::new()),
        Box::new(complexity::DeepNestingPass::new()),
    ]
}
