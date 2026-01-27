// Lint Identity Module
// Provides stable lint IDs and group IDs for the linter framework.

use std::fmt;

/// A stable, unique identifier for a lint rule.
/// Format: "category::name" (e.g., "style::nested_if_else")
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct LintId(&'static str);

impl LintId {
    /// Creates a new LintId from a static string.
    /// The string should be in "category::name" format.
    pub const fn new(id: &'static str) -> Self {
        LintId(id)
    }

    /// Creates a new LintId at compile time (for static arrays).
    pub const fn new_const(id: &'static str) -> Self {
        LintId(id)
    }

    /// Returns the ID as a string slice.
    pub fn as_str(&self) -> &'static str {
        self.0
    }

    /// Returns the category portion of the lint ID.
    /// For "style::nested_if_else", returns "style".
    pub fn category(&self) -> &str {
        self.0.split("::").next().unwrap_or(self.0)
    }

    /// Returns the name portion of the lint ID.
    /// For "style::nested_if_else", returns "nested_if_else".
    pub fn name(&self) -> &str {
        self.0.split("::").nth(1).unwrap_or(self.0)
    }

    /// Checks if this lint belongs to the given group.
    pub fn belongs_to_group(&self, group: LintGroupId) -> bool {
        self.category() == group.as_str()
    }
}

impl fmt::Display for LintId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for LintId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LintId({})", self.0)
    }
}

/// Predefined lint groups that organize lints by category.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LintGroupId {
    /// Lints that detect code that is outright wrong or will cause bugs.
    /// Default level: Warn (often safe to "deny" in CI)
    Correctness,

    /// Lints about code style and readability.
    /// Default level: Warn
    Style,

    /// Lints that detect overly complex code.
    /// Default level: Allow or Warn depending on strictness
    Complexity,

    /// Lints that detect performance issues.
    /// Default level: Warn
    Perf,

    /// Lints specific to Bash/shell compatibility.
    /// Default level: Warn
    Bash,

    /// Lints that detect potential security issues.
    /// Default level: Warn (with careful messaging)
    Security,

    /// Extra-strict lints that may have false positives.
    /// Default level: Allow
    Pedantic,

    /// Experimental, unstable lints.
    /// Default level: Allow (may be changed/removed freely)
    Nursery,
}

impl LintGroupId {
    /// Parses a string into a LintGroupId.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "correctness" => Some(LintGroupId::Correctness),
            "style" => Some(LintGroupId::Style),
            "complexity" => Some(LintGroupId::Complexity),
            "perf" => Some(LintGroupId::Perf),
            "bash" => Some(LintGroupId::Bash),
            "security" => Some(LintGroupId::Security),
            "pedantic" => Some(LintGroupId::Pedantic),
            "nursery" => Some(LintGroupId::Nursery),
            _ => None,
        }
    }

    /// Returns the group ID as a string.
    pub fn as_str(&self) -> &'static str {
        match self {
            LintGroupId::Correctness => "correctness",
            LintGroupId::Style => "style",
            LintGroupId::Complexity => "complexity",
            LintGroupId::Perf => "perf",
            LintGroupId::Bash => "bash",
            LintGroupId::Security => "security",
            LintGroupId::Pedantic => "pedantic",
            LintGroupId::Nursery => "nursery",
        }
    }

    /// Returns the default lint level for this group.
    pub fn default_level(&self) -> super::levels::Level {
        use super::levels::Level;
        match self {
            LintGroupId::Correctness => Level::Warn,
            LintGroupId::Style => Level::Warn,
            LintGroupId::Complexity => Level::Allow,
            LintGroupId::Perf => Level::Warn,
            LintGroupId::Bash => Level::Warn,
            LintGroupId::Security => Level::Warn,
            LintGroupId::Pedantic => Level::Allow,
            LintGroupId::Nursery => Level::Allow,
        }
    }

    /// Returns all available group IDs.
    pub fn all() -> &'static [LintGroupId] {
        &[
            LintGroupId::Correctness,
            LintGroupId::Style,
            LintGroupId::Complexity,
            LintGroupId::Perf,
            LintGroupId::Bash,
            LintGroupId::Security,
            LintGroupId::Pedantic,
            LintGroupId::Nursery,
        ]
    }
}

impl fmt::Display for LintGroupId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
