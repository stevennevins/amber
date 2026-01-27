//! Lint severity levels and resolution logic.
//!
//! Supports allow/warn/deny/forbid with proper precedence rules.

use std::fmt;

/// The severity level for a lint.
///
/// Levels are ordered by severity: Allow < Warn < Deny < Forbid
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// The lint is completely ignored.
    Allow,
    /// The lint produces a warning but doesn't affect exit status.
    Warn,
    /// The lint produces an error and causes non-zero exit status.
    Deny,
    /// Like Deny, but cannot be overridden by lower-precedence directives.
    Forbid,
}

impl Level {
    /// Returns the level as a string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Warn => "warn",
            Self::Deny => "deny",
            Self::Forbid => "forbid",
        }
    }

    /// Parses a level from a string.
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "allow" => Some(Self::Allow),
            "warn" => Some(Self::Warn),
            "deny" => Some(Self::Deny),
            "forbid" => Some(Self::Forbid),
            _ => None,
        }
    }

    /// Returns true if this level should produce output.
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::Allow)
    }

    /// Returns true if this level should cause a non-zero exit code.
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Deny | Self::Forbid)
    }

    /// Returns true if this level cannot be weakened by inner scopes.
    pub fn is_forbid(&self) -> bool {
        matches!(self, Self::Forbid)
    }
}

impl Default for Level {
    fn default() -> Self {
        Self::Warn
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// The source of a lint level directive.
///
/// Used for diagnostic messages and to resolve precedence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelSource {
    /// Default level from the lint definition
    Default,
    /// From a project configuration file
    Config,
    /// From an in-source attribute (e.g., #[allow(...)])
    Attribute,
    /// From a CLI flag (e.g., --deny)
    CommandLine,
}

impl LevelSource {
    /// Returns the precedence of this source (higher = takes priority).
    pub fn precedence(&self) -> u8 {
        match self {
            Self::Default => 0,
            Self::Config => 1,
            Self::Attribute => 2,
            Self::CommandLine => 3,
        }
    }
}

/// A resolved lint level with its source.
#[derive(Debug, Clone)]
pub struct ResolvedLevel {
    pub level: Level,
    pub source: LevelSource,
}

impl ResolvedLevel {
    pub fn new(level: Level, source: LevelSource) -> Self {
        Self { level, source }
    }

    /// Attempts to override this level with another.
    ///
    /// Returns the new level if the override is valid, or keeps the current
    /// level if it's forbidden and the new source has lower precedence.
    pub fn try_override(&self, new_level: Level, new_source: LevelSource) -> Self {
        // Forbid cannot be weakened by lower-precedence sources
        if self.level.is_forbid() && new_source.precedence() <= self.source.precedence() {
            return self.clone();
        }

        // Higher precedence sources always win
        if new_source.precedence() >= self.source.precedence() {
            Self::new(new_level, new_source)
        } else {
            self.clone()
        }
    }
}

impl Default for ResolvedLevel {
    fn default() -> Self {
        Self {
            level: Level::Warn,
            source: LevelSource::Default,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level_ordering() {
        assert!(Level::Allow < Level::Warn);
        assert!(Level::Warn < Level::Deny);
        assert!(Level::Deny < Level::Forbid);
    }

    #[test]
    fn test_forbid_overridden_by_higher_precedence() {
        // Forbid can only be weakened by HIGHER precedence sources.
        // Config (precedence 1) < Attribute (precedence 2), so Attribute can override.
        let resolved = ResolvedLevel::new(Level::Forbid, LevelSource::Config);
        let new_resolved = resolved.try_override(Level::Allow, LevelSource::Attribute);

        // Attribute has higher precedence than Config, so it overrides even forbid
        assert_eq!(new_resolved.level, Level::Allow);
    }

    #[test]
    fn test_forbid_not_weakened_by_lower_precedence() {
        // Forbid cannot be weakened by LOWER precedence sources.
        let resolved = ResolvedLevel::new(Level::Forbid, LevelSource::Attribute);
        let new_resolved = resolved.try_override(Level::Allow, LevelSource::Config);

        // Config has lower precedence than Attribute, so forbid is preserved
        assert_eq!(new_resolved.level, Level::Forbid);
    }

    #[test]
    fn test_forbid_preserved_from_cli() {
        let resolved = ResolvedLevel::new(Level::Forbid, LevelSource::CommandLine);
        let new_resolved = resolved.try_override(Level::Allow, LevelSource::Attribute);

        // CLI forbid cannot be overridden by attributes
        assert_eq!(new_resolved.level, Level::Forbid);
    }

    #[test]
    fn test_level_from_str() {
        assert_eq!(Level::from_str("allow"), Some(Level::Allow));
        assert_eq!(Level::from_str("WARN"), Some(Level::Warn));
        assert_eq!(Level::from_str("invalid"), None);
    }
}
