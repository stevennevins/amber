// Lint Levels Module
// Defines the severity levels for lint diagnostics.

use std::cmp::Ordering;
use std::fmt;

/// The severity level of a lint diagnostic.
/// Levels are ordered: Allow < Warn < Deny < Forbid
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Level {
    /// The lint is completely silenced.
    Allow,
    /// The lint produces a warning but does not affect compilation.
    Warn,
    /// The lint produces an error and causes compilation to fail.
    Deny,
    /// Like Deny, but cannot be overridden by lower-precedence directives.
    Forbid,
}

impl Level {
    /// Parses a string into a Level.
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "allow" => Some(Level::Allow),
            "warn" => Some(Level::Warn),
            "deny" => Some(Level::Deny),
            "forbid" => Some(Level::Forbid),
            _ => None,
        }
    }

    /// Returns the level as a string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Level::Allow => "allow",
            Level::Warn => "warn",
            Level::Deny => "deny",
            Level::Forbid => "forbid",
        }
    }

    /// Returns true if this level should be treated as an error.
    /// Deny and Forbid levels cause compilation failure.
    pub fn is_error(&self) -> bool {
        matches!(self, Level::Deny | Level::Forbid)
    }

    /// Returns true if this level should produce output.
    /// Only Allow is completely silent.
    pub fn is_visible(&self) -> bool {
        !matches!(self, Level::Allow)
    }

    /// Converts the level to its numeric priority for comparison.
    fn priority(&self) -> u8 {
        match self {
            Level::Allow => 0,
            Level::Warn => 1,
            Level::Deny => 2,
            Level::Forbid => 3,
        }
    }
}

impl PartialOrd for Level {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Level {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority().cmp(&other.priority())
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Level resolution rules:
///
/// 1. CLI overrides (highest priority)
/// 2. In-source directives (nearest scope wins)
/// 3. Project config file
/// 4. Lint default level (lowest priority)
///
/// Special rule: Forbid cannot be overridden by lower-precedence directives.
#[derive(Clone, Debug)]
pub struct LevelResolver {
    /// CLI-specified levels (highest priority)
    cli_levels: std::collections::HashMap<String, Level>,
    /// Whether a lint has been forbidden at any level
    forbidden: std::collections::HashSet<String>,
}

impl LevelResolver {
    pub fn new() -> Self {
        LevelResolver {
            cli_levels: std::collections::HashMap::new(),
            forbidden: std::collections::HashSet::new(),
        }
    }

    /// Adds a CLI-level override.
    pub fn set_cli_level(&mut self, lint_or_group: &str, level: Level) {
        self.cli_levels.insert(lint_or_group.to_string(), level);
        if level == Level::Forbid {
            self.forbidden.insert(lint_or_group.to_string());
        }
    }

    /// Marks a lint or group as forbidden.
    pub fn mark_forbidden(&mut self, lint_or_group: &str) {
        self.forbidden.insert(lint_or_group.to_string());
    }

    /// Checks if a lint or group has been forbidden.
    pub fn is_forbidden(&self, lint_id: &str) -> bool {
        self.forbidden.contains(lint_id)
    }

    /// Gets the CLI-level override for a lint or group.
    pub fn get_cli_level(&self, lint_or_group: &str) -> Option<Level> {
        self.cli_levels.get(lint_or_group).copied()
    }

    /// Resolves the final level for a lint, considering forbid rules.
    /// Returns the effective level after applying all rules.
    pub fn resolve(&self, lint_id: &str, proposed_level: Level, default_level: Level) -> Level {
        // If forbidden, always return Forbid
        if self.is_forbidden(lint_id) {
            return Level::Forbid;
        }

        // CLI overrides have highest priority
        if let Some(cli_level) = self.get_cli_level(lint_id) {
            return cli_level;
        }

        // Use proposed level if not Allow, otherwise fall back to default
        if proposed_level != Level::Allow {
            proposed_level
        } else {
            default_level
        }
    }
}

impl Default for LevelResolver {
    fn default() -> Self {
        Self::new()
    }
}
