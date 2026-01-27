//! Lint pass implementations.
//!
//! This module contains all concrete lint pass implementations.

pub mod style;

use super::pass::BoxedLateLintPass;

/// Returns all registered late lint passes.
pub fn late_passes() -> Vec<BoxedLateLintPass> {
    vec![
        Box::new(style::NestedIfElsePass::new()),
    ]
}
