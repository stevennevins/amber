//! Configuration file parsing for lint settings.
//!
//! Supports `.amber-lint.toml` configuration files.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use super::context::LintConfig;
use super::ids::LintGroup;
use super::levels::{Level, LevelSource};

/// Errors that can occur during config parsing.
#[derive(Debug)]
pub enum ConfigError {
    IoError(std::io::Error),
    ParseError(String),
    UnknownLint(String),
    UnknownGroup(String),
    InvalidLevel(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IoError(e) => write!(f, "IO error: {}", e),
            Self::ParseError(s) => write!(f, "Parse error: {}", s),
            Self::UnknownLint(s) => write!(f, "Unknown lint: {}", s),
            Self::UnknownGroup(s) => write!(f, "Unknown group: {}", s),
            Self::InvalidLevel(s) => write!(f, "Invalid level: {}", s),
        }
    }
}

/// Represents a parsed lint configuration file.
#[derive(Debug, Default)]
pub struct ParsedConfig {
    /// Global default level.
    pub default: Option<Level>,
    /// Per-group levels.
    pub groups: HashMap<LintGroup, Level>,
    /// Per-lint levels.
    pub rules: HashMap<String, Level>,
}

impl ParsedConfig {
    /// Applies this configuration to a LintConfig.
    pub fn apply_to(&self, config: &mut LintConfig) {
        if let Some(level) = self.default {
            config.set_default_level(level);
        }

        for (group, level) in &self.groups {
            config.set_group_level(*group, *level, LevelSource::Config);
        }

        for (lint_id, level) in &self.rules {
            config.set_lint_level(lint_id, *level, LevelSource::Config);
        }
    }
}

/// Loads and parses a lint configuration file.
pub fn load_config_file(path: &Path) -> Result<ParsedConfig, ConfigError> {
    let content = fs::read_to_string(path).map_err(ConfigError::IoError)?;
    parse_config(&content)
}

/// Searches for and loads a lint configuration file.
///
/// Searches for `.amber-lint.toml` in the current directory and parent directories.
pub fn find_and_load_config(start_dir: &Path) -> Option<ParsedConfig> {
    let mut dir = start_dir.to_path_buf();

    loop {
        let config_path = dir.join(".amber-lint.toml");
        if config_path.exists() {
            match load_config_file(&config_path) {
                Ok(config) => return Some(config),
                Err(e) => {
                    eprintln!("Warning: Failed to load {}: {}", config_path.display(), e);
                }
            }
        }

        if !dir.pop() {
            break;
        }
    }

    None
}

/// Parses a TOML-like configuration string.
///
/// Supports a simplified TOML subset:
/// ```toml
/// [lints]
/// default = "warn"
///
/// [lints.groups]
/// pedantic = "allow"
/// correctness = "deny"
///
/// [lints.rules]
/// "style::nested_if_else" = "allow"
/// ```
pub fn parse_config(content: &str) -> Result<ParsedConfig, ConfigError> {
    let mut config = ParsedConfig::default();
    let mut current_section = "";

    for line in content.lines() {
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // Section headers
        if line.starts_with('[') && line.ends_with(']') {
            current_section = &line[1..line.len() - 1];
            continue;
        }

        // Key-value pairs
        if let Some((key, value)) = parse_key_value(line) {
            match current_section {
                "lints" => {
                    if key == "default" {
                        config.default = Some(parse_level(&value)?);
                    }
                }
                "lints.groups" => {
                    let group = LintGroup::from_str(&key)
                        .ok_or_else(|| ConfigError::UnknownGroup(key.clone()))?;
                    let level = parse_level(&value)?;
                    config.groups.insert(group, level);
                }
                "lints.rules" => {
                    let level = parse_level(&value)?;
                    config.rules.insert(key, level);
                }
                _ => {
                    // Ignore unknown sections
                }
            }
        }
    }

    Ok(config)
}

fn parse_key_value(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.splitn(2, '=').collect();
    if parts.len() != 2 {
        return None;
    }

    let key = parts[0].trim().trim_matches('"').to_string();
    let value = parts[1].trim().trim_matches('"').to_string();
    Some((key, value))
}

fn parse_level(s: &str) -> Result<Level, ConfigError> {
    Level::from_str(s).ok_or_else(|| ConfigError::InvalidLevel(s.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_config() {
        let content = r#"
[lints]
default = "warn"

[lints.groups]
pedantic = "allow"
correctness = "deny"

[lints.rules]
"style::nested_if_else" = "allow"
"#;

        let config = parse_config(content).unwrap();
        assert_eq!(config.default, Some(Level::Warn));
        assert_eq!(config.groups.get(&LintGroup::Pedantic), Some(&Level::Allow));
        assert_eq!(config.groups.get(&LintGroup::Correctness), Some(&Level::Deny));
        assert_eq!(config.rules.get("style::nested_if_else"), Some(&Level::Allow));
    }

    #[test]
    fn test_parse_empty_config() {
        let config = parse_config("").unwrap();
        assert!(config.default.is_none());
        assert!(config.groups.is_empty());
        assert!(config.rules.is_empty());
    }

    #[test]
    fn test_parse_comments() {
        let content = r#"
# This is a comment
[lints]
# Another comment
default = "deny"
"#;

        let config = parse_config(content).unwrap();
        assert_eq!(config.default, Some(Level::Deny));
    }

    #[test]
    fn test_invalid_level() {
        let content = r#"
[lints]
default = "invalid"
"#;

        let result = parse_config(content);
        assert!(matches!(result, Err(ConfigError::InvalidLevel(_))));
    }

    #[test]
    fn test_unknown_group() {
        let content = r#"
[lints.groups]
nonexistent = "allow"
"#;

        let result = parse_config(content);
        assert!(matches!(result, Err(ConfigError::UnknownGroup(_))));
    }
}
