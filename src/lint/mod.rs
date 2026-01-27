//! Amber Linter Framework
//!
//! A Clippy-like linting system for Amber, providing:
//! - Compiler-integrated linting with typed/semantic analysis
//! - Stable lint IDs with lint groups
//! - Configurable lint levels (allow/warn/deny/forbid)
//! - Machine-applicable fixes
//! - CLI and LSP integration
//!
//! # Architecture
//!
//! The linter hooks into the compiler pipeline at multiple stages:
//!
//! 1. **Early Lints** (after parse, before typecheck): Syntax-driven lints
//! 2. **Late Lints** (after typecheck, before translate): Semantic lints (primary)
//! 3. **Bash Lints** (after render): Portability and shell analysis
//!
//! # Lint Implementation Status
//!
//! Lints are implemented in two ways:
//!
//! ## Via Lint Passes (Late Lints)
//! - `style::generic_return` - Fully implemented in GenericReturnPass
//! - `correctness::unreachable_code` - Fully implemented in UnreachableCodePass
//! - `correctness::always_true_condition` - Integrated with compiler detection
//! - `complexity::deep_nesting` - Pass exists but cannot emit (position info limitation)
//!
//! ## Via Parser/Compiler Warnings (cc_flags system)
//! These lints emit warnings during parsing via the legacy warning system:
//! - `style::nested_if_else` - Emitted by IfCondition::prevent_not_using_if_chain
//! - `style::camel_case` - Emitted by variable modules
//! - `correctness::absurd_cast` - Emitted by Cast::check_type
//! - `correctness::dead_code` - Emitted by IfCondition/IfChain dead code detection
//!
//! ## Reserved (Not Yet Implemented)
//! - `perf::needless_subshell` - Planned for future implementation
//! - `bash::requires_bash_5` - Planned for future implementation
//!
//! # Lint IDs
//!
//! Lint IDs follow the format `<category>::<name>`, e.g., `style::nested_if_else`.
//!
//! Categories:
//! - `correctness`: Lints that detect likely bugs
//! - `style`: Code style and formatting
//! - `complexity`: Unnecessarily complex code
//! - `perf`: Performance issues
//! - `bash`: Bash portability and compatibility
//! - `security`: Security issues
//! - `pedantic`: Extra-strict rules (off by default)
//! - `nursery`: Experimental rules
//!
//! # Usage
//!
//! ```rust,ignore
//! use amber::lint::{lint_source, LintRunOptions};
//!
//! let options = LintRunOptions::default();
//! let result = lint_source(&block, &meta, &options);
//!
//! for diag in &result.diagnostics {
//!     println!("{}: {}", diag.id, diag.message);
//! }
//! ```
//!
//! # Configuration
//!
//! Lints can be configured via:
//! - CLI flags: `--allow`, `--warn`, `--deny`, `--forbid`
//! - Source attributes: `#[allow(style::nested_if_else)]`
//! - Config file: `.amber-lint.toml`
//!
//! Precedence (highest to lowest):
//! 1. CLI flags
//! 2. Source attributes
//! 3. Config file
//! 4. Lint defaults

pub mod ids;
pub mod levels;
pub mod diag;
pub mod registry;
pub mod context;
pub mod pass;
pub mod visitor;
pub mod runner;
pub mod output;
pub mod fix;
pub mod config;
pub mod passes;

// Re-export commonly used types for external use
pub use context::{LintConfig, LintRunOptions};
pub use registry::global_registry;
pub use runner::lint_source;

/// Runs lints and returns diagnostics as compiler messages.
pub fn run_lints(
    block: &crate::modules::block::Block,
    meta: &crate::utils::ParserMetadata,
    options: &LintRunOptions,
) -> Vec<heraclitus_compiler::prelude::Message> {
    let result = lint_source(block, meta, options);
    runner::diagnostics_to_messages(&result.diagnostics, meta)
}

/// Creates default lint options suitable for `amber check`.
pub fn default_check_options() -> LintRunOptions {
    LintRunOptions {
        config: LintConfig::new(),
        run_early_lints: false,
        run_late_lints: true,
        run_bash_lints: false,
    }
}

/// Lists all available lints.
pub fn list_lints() -> String {
    output::format_lint_list(global_registry())
}

/// Gets the explanation for a specific lint.
pub fn explain_lint(lint_id: &str) -> Option<String> {
    output::format_lint_explanation(lint_id, global_registry())
}
