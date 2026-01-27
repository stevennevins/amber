// Amber Linter Framework
// This module implements a Clippy-like linter for the Amber programming language.
//
// The framework provides:
// - Stable lint IDs with category::name format
// - Lint groups (correctness, style, complexity, perf, bash, security, pedantic, nursery)
// - Lint levels (Allow, Warn, Deny, Forbid) with clear precedence rules
// - Integration with existing compiler diagnostics
// - Backward compatibility with existing #[allow_*] attributes

pub mod ids;
pub mod levels;
pub mod registry;
pub mod diag;
pub mod context;
pub mod suppression;
pub mod passes;

#[cfg(test)]
pub mod tests;

// Re-exports for convenient access
pub use ids::{LintId, LintGroupId};
pub use levels::Level;
pub use registry::{LintDefinition, LintRegistry};
pub use diag::LintDiagnostic;
pub use context::LintContext;
