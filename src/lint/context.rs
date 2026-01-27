//! Lint context providing access to source, types, and diagnostics emission.

use std::collections::{HashMap, HashSet};
use heraclitus_compiler::prelude::PositionInfo;
use crate::modules::types::Type;
use crate::utils::ParserMetadata;
use super::diag::{LintDiagnostic, Suggestion};
use super::ids::{LintId, LintGroup};
use super::levels::{Level, LevelSource, ResolvedLevel};
use super::registry::{global_registry, LintRegistry};

/// Configuration for a lint run.
#[derive(Debug, Clone)]
pub struct LintConfig {
    /// Per-lint level overrides.
    lint_levels: HashMap<String, ResolvedLevel>,
    /// Per-group level overrides.
    group_levels: HashMap<LintGroup, ResolvedLevel>,
    /// Global default level (if set).
    default_level: Option<Level>,
    /// Whether to enable fix mode.
    pub fix_mode: bool,
    /// Lints that are explicitly enabled.
    enabled_lints: HashSet<String>,
    /// Lints that are explicitly disabled.
    disabled_lints: HashSet<String>,
}

impl LintConfig {
    pub fn new() -> Self {
        Self {
            lint_levels: HashMap::new(),
            group_levels: HashMap::new(),
            default_level: None,
            fix_mode: false,
            enabled_lints: HashSet::new(),
            disabled_lints: HashSet::new(),
        }
    }

    /// Sets the level for a specific lint.
    ///
    /// Respects forbid semantics: if the lint is already forbidden at a higher or equal
    /// precedence level, the forbid is preserved.
    pub fn set_lint_level(&mut self, lint_id: &str, level: Level, source: LevelSource) {
        let key = lint_id.to_string();
        if let Some(existing) = self.lint_levels.get(&key) {
            // Use try_override to respect forbid semantics
            let new_resolved = existing.try_override(level, source);
            self.lint_levels.insert(key, new_resolved);
        } else {
            self.lint_levels.insert(key, ResolvedLevel::new(level, source));
        }
    }

    /// Gets the resolved level with source for a specific lint, if explicitly set.
    pub fn get_lint_level_with_source(&self, lint_id: &str) -> Option<&ResolvedLevel> {
        self.lint_levels.get(lint_id)
    }

    /// Gets the resolved level with source for a group, if explicitly set.
    pub fn get_group_level_with_source(&self, group_name: &str) -> Option<&ResolvedLevel> {
        LintGroup::from_str(group_name)
            .and_then(|group| self.group_levels.get(&group))
    }

    /// Sets the level for an entire group.
    ///
    /// Respects forbid semantics: if the group is already forbidden at a higher or equal
    /// precedence level, the forbid is preserved.
    pub fn set_group_level(&mut self, group: LintGroup, level: Level, source: LevelSource) {
        if let Some(existing) = self.group_levels.get(&group) {
            // Use try_override to respect forbid semantics
            let new_resolved = existing.try_override(level, source);
            self.group_levels.insert(group, new_resolved);
        } else {
            self.group_levels.insert(group, ResolvedLevel::new(level, source));
        }
    }

    /// Sets the global default level.
    pub fn set_default_level(&mut self, level: Level) {
        self.default_level = Some(level);
    }

    /// Resolves the effective level for a lint.
    pub fn resolve_level(&self, lint_id: &str, registry: &LintRegistry) -> Level {
        // Check for explicit lint-level override
        if let Some(resolved) = self.lint_levels.get(lint_id) {
            return resolved.level;
        }

        // Check for group-level override
        if let Some(def) = registry.get(lint_id) {
            if let Some(resolved) = self.group_levels.get(&def.group) {
                return resolved.level;
            }
        }

        // Check for global default
        if let Some(level) = self.default_level {
            return level;
        }

        // Fall back to lint's default level
        registry.default_level(lint_id)
    }

    /// Checks if a lint should be run.
    pub fn is_lint_enabled(&self, lint_id: &str, registry: &LintRegistry) -> bool {
        let level = self.resolve_level(lint_id, registry);
        level.is_active()
    }
}

impl Default for LintConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Context for running lint passes.
pub struct LintContext<'a> {
    /// Reference to parser metadata for source access.
    meta: &'a ParserMetadata,
    /// The lint configuration.
    config: &'a LintConfig,
    /// The lint registry.
    registry: &'a LintRegistry,
    /// Accumulated diagnostics.
    diagnostics: Vec<LintDiagnostic>,
    /// Current scope's lint level overrides (from attributes).
    scope_levels: Vec<HashMap<String, Level>>,
    /// Warnings about unknown lint IDs in source directives.
    unknown_lint_warnings: Vec<String>,
}

impl<'a> LintContext<'a> {
    pub fn new(meta: &'a ParserMetadata, config: &'a LintConfig, registry: &'a LintRegistry) -> Self {
        Self {
            meta,
            config,
            registry,
            diagnostics: Vec::new(),
            scope_levels: Vec::new(),
            unknown_lint_warnings: Vec::new(),
        }
    }

    /// Returns a reference to the parser metadata.
    pub fn meta(&self) -> &ParserMetadata {
        self.meta
    }

    /// Returns the lint registry.
    pub fn registry(&self) -> &LintRegistry {
        self.registry
    }

    /// Validates a lint ID and returns true if it's known.
    /// If unknown, returns false (caller can decide whether to warn).
    pub fn is_valid_lint_id(&self, lint_id: &str) -> bool {
        // Check if it's a valid lint ID
        if self.registry.get(lint_id).is_some() {
            return true;
        }
        // Check if it's a valid group name
        if LintGroup::from_str(lint_id).is_some() {
            return true;
        }
        false
    }

    /// Records a warning about an unknown lint ID in a source directive.
    pub fn warn_unknown_lint(&mut self, lint_id: &str) {
        self.unknown_lint_warnings.push(format!(
            "unknown lint: `{}`. Did you spell it correctly?",
            lint_id
        ));
    }

    /// Returns warnings about unknown lint IDs found in source directives.
    pub fn unknown_lint_warnings(&self) -> &[String] {
        &self.unknown_lint_warnings
    }

    /// Takes the unknown lint warnings, leaving an empty vector.
    pub fn take_unknown_lint_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.unknown_lint_warnings)
    }

    /// Pushes a new scope with optional lint level overrides.
    pub fn push_scope(&mut self, overrides: HashMap<String, Level>) {
        self.scope_levels.push(overrides);
    }

    /// Pops the current scope.
    pub fn pop_scope(&mut self) {
        self.scope_levels.pop();
    }

    /// Checks if a lint is suppressed in the current scope.
    ///
    /// A lint is NOT suppressed if:
    /// - CLI explicitly enabled it (--warn, --deny, --forbid)
    /// - Config has Forbid for this lint (only CLI can override)
    /// - Any scope has Forbid for this lint (forbid cannot be weakened)
    ///
    /// CLI overrides take precedence over source directives and config.
    pub fn is_suppressed(&self, lint_id: &str) -> bool {
        // Extract the group/category from the lint ID (e.g., "style" from "style::nested_if_else")
        let group = lint_id.split("::").next().unwrap_or(lint_id);

        // CLI overrides take precedence - if CLI set warn/deny/forbid, not suppressed
        // Check CLI lint-level first
        if let Some(resolved) = self.config.get_lint_level_with_source(lint_id) {
            if matches!(resolved.source, LevelSource::CommandLine) {
                // CLI explicitly set this lint - only suppressed if CLI set to Allow
                return matches!(resolved.level, Level::Allow);
            }
        }

        // Check CLI group-level (e.g., --deny style should prevent suppressing style::* lints)
        if let Some(resolved) = self.config.get_group_level_with_source(group) {
            if matches!(resolved.source, LevelSource::CommandLine) {
                // CLI explicitly set the group - only suppressed if CLI set to Allow
                return matches!(resolved.level, Level::Allow);
            }
        }

        // FORBID SEMANTICS: Check if CONFIG has Forbid for this lint
        // Config forbid cannot be weakened by source directives (only CLI can override)
        if let Some(resolved) = self.config.get_lint_level_with_source(lint_id) {
            if resolved.level == Level::Forbid {
                return false; // Cannot suppress a config-forbidden lint
            }
        }
        if let Some(resolved) = self.config.get_group_level_with_source(group) {
            if resolved.level == Level::Forbid {
                return false; // Cannot suppress a config-forbidden group
            }
        }

        // FORBID SEMANTICS: If ANY scope has Forbid, the lint cannot be suppressed
        for scope in &self.scope_levels {
            if let Some(Level::Forbid) = scope.get(lint_id) {
                return false; // Cannot suppress a forbidden lint
            }
            if let Some(Level::Forbid) = scope.get(group) {
                return false; // Cannot suppress a forbidden group
            }
        }

        // Check scope overrides (source directives)
        for scope in self.scope_levels.iter().rev() {
            // Check for exact lint match
            if let Some(Level::Allow) = scope.get(lint_id) {
                return true;
            }
            // Check for group-level override (e.g., #[allow(style)] suppresses style::*)
            if let Some(Level::Allow) = scope.get(group) {
                return true;
            }
        }

        false
    }

    /// Resolves the effective level for a lint in the current context.
    ///
    /// Precedence order (highest to lowest):
    /// 1. CLI flags (--allow, --warn, --deny, --forbid)
    /// 2. Source directives (#[allow(...)], #[warn(...)], etc.)
    /// 3. Config file settings
    /// 4. Lint defaults
    ///
    /// IMPORTANT: Forbid semantics - forbid from ANY source (CLI, config, or attributes)
    /// cannot be weakened by lower-precedence sources. Only CLI can override config forbid.
    pub fn effective_level(&self, lint_id: &str) -> Level {
        // Extract the group/category from the lint ID (e.g., "style" from "style::nested_if_else")
        let group = lint_id.split("::").next().unwrap_or(lint_id);

        // Check if CLI has explicitly set a level for this lint (lint-level takes precedence)
        if let Some(resolved) = self.config.get_lint_level_with_source(lint_id) {
            if matches!(resolved.source, LevelSource::CommandLine) {
                // CLI overrides everything, including source directives and config forbid
                return resolved.level;
            }
        }

        // Check if CLI has explicitly set a level for the group (e.g., --deny style)
        if let Some(resolved) = self.config.get_group_level_with_source(group) {
            if matches!(resolved.source, LevelSource::CommandLine) {
                // CLI group-level overrides source directives and config
                return resolved.level;
            }
        }

        // FORBID SEMANTICS: Check if CONFIG has Forbid for this lint.
        // Config forbid cannot be weakened by source directives (only CLI can override).
        if let Some(resolved) = self.config.get_lint_level_with_source(lint_id) {
            if resolved.level == Level::Forbid {
                return Level::Forbid;
            }
        }
        // Also check config group-level forbid
        if let Some(resolved) = self.config.get_group_level_with_source(group) {
            if resolved.level == Level::Forbid {
                return Level::Forbid;
            }
        }

        // FORBID SEMANTICS: Check if ANY scope (source directive) has Forbid for this lint.
        // If so, inner scopes cannot weaken it.
        for scope in &self.scope_levels {
            if let Some(Level::Forbid) = scope.get(lint_id) {
                return Level::Forbid;
            }
            if let Some(Level::Forbid) = scope.get(group) {
                return Level::Forbid;
            }
        }

        // Now check scope-level overrides (source directives like #[allow(...)])
        // Since no Forbid was found above, we can safely use the nearest scope's level
        for scope in self.scope_levels.iter().rev() {
            // Check for exact lint match first
            if let Some(level) = scope.get(lint_id) {
                return *level;
            }
            // Check for group-level override (e.g., #[allow(style)] affects style::*)
            if let Some(level) = scope.get(group) {
                return *level;
            }
        }

        // Fall back to config (includes config file and defaults)
        self.config.resolve_level(lint_id, self.registry)
    }

    /// Checks if a lint should be emitted.
    pub fn should_emit(&self, lint_id: &str) -> bool {
        if self.is_suppressed(lint_id) {
            return false;
        }
        self.effective_level(lint_id).is_active()
    }

    /// Emits a lint diagnostic.
    pub fn emit(&mut self, diagnostic: LintDiagnostic) {
        let lint_id = diagnostic.id.as_str();

        if !self.should_emit(lint_id) {
            return;
        }

        self.diagnostics.push(diagnostic);
    }

    /// Emits a lint with the given parameters.
    pub fn emit_lint(
        &mut self,
        id: LintId,
        span: PositionInfo,
        message: impl Into<String>,
    ) {
        let level = self.effective_level(id.as_str());
        if !level.is_active() || self.is_suppressed(id.as_str()) {
            return;
        }

        let diagnostic = LintDiagnostic::new(id, level, span, message);
        self.diagnostics.push(diagnostic);
    }

    /// Emits a lint with help text.
    pub fn emit_lint_with_help(
        &mut self,
        id: LintId,
        span: PositionInfo,
        message: impl Into<String>,
        help: impl Into<String>,
    ) {
        let level = self.effective_level(id.as_str());
        if !level.is_active() || self.is_suppressed(id.as_str()) {
            return;
        }

        let diagnostic = LintDiagnostic::new(id, level, span, message).with_help(help);
        self.diagnostics.push(diagnostic);
    }

    /// Emits a lint with a suggestion.
    pub fn emit_lint_with_suggestion(
        &mut self,
        id: LintId,
        span: PositionInfo,
        message: impl Into<String>,
        suggestion: Suggestion,
    ) {
        let level = self.effective_level(id.as_str());
        if !level.is_active() || self.is_suppressed(id.as_str()) {
            return;
        }

        let diagnostic = LintDiagnostic::new(id, level, span, message).with_suggestion(suggestion);
        self.diagnostics.push(diagnostic);
    }

    /// Consumes the context and returns all collected diagnostics.
    pub fn into_diagnostics(self) -> Vec<LintDiagnostic> {
        self.diagnostics
    }

    /// Returns a reference to collected diagnostics.
    pub fn diagnostics(&self) -> &[LintDiagnostic] {
        &self.diagnostics
    }

    /// Returns true if any errors were emitted.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.level.is_error())
    }

    /// Returns true if any diagnostics were emitted.
    pub fn has_diagnostics(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    // ========================================================================
    // Type Information Access
    // ========================================================================

    /// Gets the type of a variable by name.
    pub fn get_var_type(&self, name: &str) -> Option<Type> {
        self.meta.get_var(name).map(|v| v.kind.clone())
    }

    /// Checks if a variable exists in the current scope.
    pub fn var_exists(&self, name: &str) -> bool {
        self.meta.get_var(name).is_some()
    }
}

/// Options for running lints.
#[derive(Debug, Clone, Default)]
pub struct LintRunOptions {
    /// The lint configuration.
    pub config: LintConfig,
    /// Whether to run early (AST) lints.
    pub run_early_lints: bool,
    /// Whether to run late (typed) lints.
    pub run_late_lints: bool,
    /// Whether to run bash/IR lints.
    pub run_bash_lints: bool,
}

impl LintRunOptions {
    pub fn new() -> Self {
        Self {
            config: LintConfig::new(),
            run_early_lints: true,
            run_late_lints: true,
            run_bash_lints: false,
        }
    }

    /// Creates options for running only late lints (default for `check`).
    pub fn late_only() -> Self {
        Self {
            run_early_lints: false,
            run_late_lints: true,
            run_bash_lints: false,
            ..Default::default()
        }
    }

    /// Creates options for running all lints.
    pub fn all() -> Self {
        Self {
            run_early_lints: true,
            run_late_lints: true,
            run_bash_lints: true,
            ..Default::default()
        }
    }
}

/// Result of a lint run.
#[derive(Debug)]
pub struct LintRunResult {
    /// All collected diagnostics.
    pub diagnostics: Vec<LintDiagnostic>,
    /// Whether any errors were found.
    pub has_errors: bool,
    /// Statistics about the run.
    pub stats: LintRunStats,
    /// Warnings about unknown lint IDs in source directives.
    pub unknown_lint_warnings: Vec<String>,
}

impl LintRunResult {
    pub fn new(diagnostics: Vec<LintDiagnostic>) -> Self {
        let has_errors = diagnostics.iter().any(|d| d.level.is_error());
        Self {
            diagnostics,
            has_errors,
            stats: LintRunStats::default(),
            unknown_lint_warnings: Vec::new(),
        }
    }

    pub fn with_unknown_lint_warnings(mut self, warnings: Vec<String>) -> Self {
        self.unknown_lint_warnings = warnings;
        self
    }
}

/// Statistics from a lint run.
#[derive(Debug, Default)]
pub struct LintRunStats {
    /// Number of lints checked.
    pub lints_checked: usize,
    /// Number of files checked.
    pub files_checked: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lint_config_level_resolution() {
        let mut config = LintConfig::new();
        let registry = global_registry();

        // Default level should come from registry
        let level = config.resolve_level("style::nested_if_else", registry);
        assert_eq!(level, Level::Warn);

        // Explicit override should take precedence
        config.set_lint_level("style::nested_if_else", Level::Deny, LevelSource::CommandLine);
        let level = config.resolve_level("style::nested_if_else", registry);
        assert_eq!(level, Level::Deny);
    }

    #[test]
    fn test_lint_config_group_override() {
        let mut config = LintConfig::new();
        let registry = global_registry();

        // Set group-level override
        config.set_group_level(LintGroup::Style, Level::Allow, LevelSource::Config);

        // All style lints should now be allowed
        let level = config.resolve_level("style::nested_if_else", registry);
        assert_eq!(level, Level::Allow);
    }

    // NOTE: Forbid, allow, deny, and warn directive interactions are tested via UI tests:
    // - tests/lints/ui/forbid_nested_scopes.ab (forbid, allow, warn interactions)
    // - tests/lints/ui/forbid_semantics.ab (forbid+allow on same function)
    //
    // CLI group-level override tests are in src/tests/cli.rs:
    // - test_cli_deny_group_overrides_source_allow
    // - test_cli_group_lint_precedence
}
