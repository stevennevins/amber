//! Lint identity system with stable IDs and canonical naming.
//!
//! Lint IDs follow the format `<category>::<name>`, e.g., `style::nested_if_else`.

use std::fmt;
use std::hash::{Hash, Hasher};

/// A unique identifier for a lint rule.
///
/// Lint IDs are stable once published and follow the format `<category>::<name>`.
/// Examples:
/// - `style::nested_if_else`
/// - `correctness::absurd_cast`
/// - `perf::needless_subshell`
#[derive(Debug, Clone, Copy, Eq)]
pub struct LintId {
    /// The full lint ID string (e.g., "style::nested_if_else")
    id: &'static str,
}

impl LintId {
    /// Creates a new LintId from a static string.
    pub const fn new(id: &'static str) -> Self {
        Self { id }
    }

    /// Returns the lint ID as a string slice.
    pub fn as_str(&self) -> &'static str {
        self.id
    }

    /// Returns the category portion of the lint ID.
    ///
    /// For `style::nested_if_else`, returns `style`.
    pub fn category(&self) -> &str {
        self.id.split("::").next().unwrap_or(self.id)
    }

    /// Returns the name portion of the lint ID.
    ///
    /// For `style::nested_if_else`, returns `nested_if_else`.
    pub fn name(&self) -> &str {
        self.id.split("::").nth(1).unwrap_or(self.id)
    }
}

impl PartialEq for LintId {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Hash for LintId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl fmt::Display for LintId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id)
    }
}

impl AsRef<str> for LintId {
    fn as_ref(&self) -> &str {
        self.id
    }
}

/// A group of related lints.
///
/// Groups allow users to enable/disable multiple related lints at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LintGroup {
    /// Lints that detect likely bugs or incorrect code
    Correctness,
    /// Lints related to code style and formatting
    Style,
    /// Lints that detect unnecessarily complex code
    Complexity,
    /// Lints related to performance
    Perf,
    /// Lints related to Bash portability and compatibility
    Bash,
    /// Lints related to security issues
    Security,
    /// Extra-strict lints that are off by default
    Pedantic,
    /// Experimental lints that may change or be removed
    Nursery,
}

impl LintGroup {
    /// Returns the group name as a string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Correctness => "correctness",
            Self::Style => "style",
            Self::Complexity => "complexity",
            Self::Perf => "perf",
            Self::Bash => "bash",
            Self::Security => "security",
            Self::Pedantic => "pedantic",
            Self::Nursery => "nursery",
        }
    }

    /// Parses a group name from a string.
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "correctness" => Some(Self::Correctness),
            "style" => Some(Self::Style),
            "complexity" => Some(Self::Complexity),
            "perf" => Some(Self::Perf),
            "bash" => Some(Self::Bash),
            "security" => Some(Self::Security),
            "pedantic" => Some(Self::Pedantic),
            "nursery" => Some(Self::Nursery),
            _ => None,
        }
    }

    /// Returns all available lint groups.
    pub fn all() -> &'static [Self] {
        &[
            Self::Correctness,
            Self::Style,
            Self::Complexity,
            Self::Perf,
            Self::Bash,
            Self::Security,
            Self::Pedantic,
            Self::Nursery,
        ]
    }
}

impl fmt::Display for LintGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Macro to declare lint IDs with compile-time string interning.
#[macro_export]
macro_rules! declare_lint {
    ($name:ident, $id:expr) => {
        pub static $name: $crate::lint::ids::LintId = $crate::lint::ids::LintId::new($id);
    };
}

// ============================================================================
// Built-in Lint IDs
// ============================================================================

// Style lints
declare_lint!(NESTED_IF_ELSE, "style::nested_if_else");
declare_lint!(CAMEL_CASE, "style::camel_case");
declare_lint!(GENERIC_RETURN, "style::generic_return");

// Correctness lints
declare_lint!(ABSURD_CAST, "correctness::absurd_cast");
declare_lint!(DEAD_CODE, "correctness::dead_code");
declare_lint!(UNREACHABLE_CODE, "correctness::unreachable_code");
declare_lint!(ALWAYS_TRUE_CONDITION, "correctness::always_true_condition");

// Complexity lints
declare_lint!(DEEP_NESTING, "complexity::deep_nesting");

// Performance lints
declare_lint!(NEEDLESS_SUBSHELL, "perf::needless_subshell");

// Bash compatibility lints
declare_lint!(REQUIRES_BASH_5, "bash::requires_bash_5");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lint_id_parsing() {
        let id = LintId::new("style::nested_if_else");
        assert_eq!(id.category(), "style");
        assert_eq!(id.name(), "nested_if_else");
        assert_eq!(id.as_str(), "style::nested_if_else");
    }

    #[test]
    fn test_lint_group_from_str() {
        assert_eq!(LintGroup::from_str("style"), Some(LintGroup::Style));
        assert_eq!(LintGroup::from_str("STYLE"), Some(LintGroup::Style));
        assert_eq!(LintGroup::from_str("unknown"), None);
    }
}
