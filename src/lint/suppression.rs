// Lint Suppression Module
// Handles lint directives (allow/warn/deny/forbid) and suppression logic.

use std::collections::{HashMap, HashSet};

use super::ids::{LintGroupId, LintId};
use super::levels::Level;
use super::registry::legacy_flag_to_lint_id;

/// The kind of directive (what level to set).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectiveKind {
    Allow,
    Warn,
    Deny,
    Forbid,
}

impl DirectiveKind {
    /// Converts the directive kind to a Level.
    pub fn to_level(&self) -> Level {
        match self {
            DirectiveKind::Allow => Level::Allow,
            DirectiveKind::Warn => Level::Warn,
            DirectiveKind::Deny => Level::Deny,
            DirectiveKind::Forbid => Level::Forbid,
        }
    }

    /// Parses a directive kind from a string.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "allow" => Some(DirectiveKind::Allow),
            "warn" => Some(DirectiveKind::Warn),
            "deny" => Some(DirectiveKind::Deny),
            "forbid" => Some(DirectiveKind::Forbid),
            _ => None,
        }
    }
}

/// What a directive targets (a specific lint or a group).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LintTarget {
    /// A specific lint by ID.
    Lint(LintId),
    /// A group of lints.
    Group(LintGroupId),
    /// All lints.
    All,
}

impl LintTarget {
    /// Parses a target from a string.
    /// Returns Some(Lint) if the string contains "::", otherwise tries Group, then All.
    pub fn parse(s: &str) -> Option<Self> {
        if s == "all" {
            return Some(LintTarget::All);
        }

        if s.contains("::") {
            Some(LintTarget::Lint(LintId::new(Box::leak(s.to_string().into_boxed_str()))))
        } else {
            LintGroupId::from_str(s).map(LintTarget::Group)
        }
    }

    /// Checks if this target matches a specific lint.
    pub fn matches(&self, lint_id: &LintId) -> bool {
        match self {
            LintTarget::Lint(id) => id == lint_id,
            LintTarget::Group(group) => lint_id.belongs_to_group(*group),
            LintTarget::All => true,
        }
    }
}

/// A parsed lint directive (e.g., #[allow(style::nested_if_else)]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directive {
    /// What to do (allow/warn/deny/forbid).
    pub kind: DirectiveKind,
    /// What to apply it to (lint/group/all).
    pub target: LintTarget,
}

impl Directive {
    /// Creates a new directive.
    pub fn new(kind: DirectiveKind, target: LintTarget) -> Self {
        Directive { kind, target }
    }

    /// Parses a directive from a string like "allow(style::nested_if_else)".
    pub fn parse(s: &str) -> Option<Self> {
        // Try to match pattern: kind(target)
        let s = s.trim();

        // Find the opening parenthesis
        let open_paren = s.find('(')?;
        if !s.ends_with(')') {
            return None;
        }

        let kind_str = &s[..open_paren];
        let target_str = &s[open_paren + 1..s.len() - 1];

        let kind = DirectiveKind::from_str(kind_str)?;
        let target = LintTarget::parse(target_str)?;

        Some(Directive { kind, target })
    }

    /// Converts a legacy flag like "allow_nested_if_else" to a directive.
    pub fn from_legacy_flag(flag: &str) -> Option<Self> {
        // Legacy flags are always "allow_*" style
        if !flag.starts_with("allow_") {
            return None;
        }

        // Try to map to a lint ID
        if let Some(lint_id) = legacy_flag_to_lint_id(flag) {
            return Some(Directive {
                kind: DirectiveKind::Allow,
                target: LintTarget::Lint(lint_id),
            });
        }

        None
    }

    /// Returns the level this directive sets.
    pub fn level(&self) -> Level {
        self.kind.to_level()
    }
}

/// A map tracking lint suppressions and level overrides.
#[derive(Clone, Debug, Default)]
pub struct SuppressionMap {
    /// Per-lint level overrides.
    lint_levels: HashMap<String, Level>,
    /// Per-group level overrides.
    group_levels: HashMap<LintGroupId, Level>,
    /// Lints/groups that have been forbidden (cannot be overridden).
    forbidden: HashSet<String>,
    /// Global level override.
    all_level: Option<Level>,
}

impl SuppressionMap {
    /// Creates a new empty suppression map.
    pub fn new() -> Self {
        SuppressionMap::default()
    }

    /// Adds a directive to the suppression map.
    pub fn add_directive(&mut self, directive: Directive) {
        let level = directive.level();
        let is_forbid = level == Level::Forbid;

        match &directive.target {
            LintTarget::Lint(id) => {
                let key = id.as_str().to_string();

                // Check if this lint was already forbidden
                if self.forbidden.contains(&key) && level != Level::Forbid {
                    // Cannot override a forbidden lint
                    return;
                }

                if is_forbid {
                    self.forbidden.insert(key.clone());
                }
                self.lint_levels.insert(key, level);
            }
            LintTarget::Group(group) => {
                // Check if this group was already forbidden
                let key = group.as_str().to_string();
                if self.forbidden.contains(&key) && level != Level::Forbid {
                    return;
                }

                if is_forbid {
                    self.forbidden.insert(key);
                }
                self.group_levels.insert(*group, level);
            }
            LintTarget::All => {
                if is_forbid {
                    self.forbidden.insert("all".to_string());
                }
                self.all_level = Some(level);
            }
        }
    }

    /// Resolves the effective level for a lint.
    /// Priority: specific lint > group > all > default
    pub fn resolve_level(&self, lint_id: &LintId, default_level: Level) -> Level {
        // Check if lint was specifically forbidden
        if self.forbidden.contains(lint_id.as_str()) {
            return Level::Forbid;
        }

        // Check for lint-specific override
        if let Some(&level) = self.lint_levels.get(lint_id.as_str()) {
            return level;
        }

        // Check for group-level override
        if let Some(group) = LintGroupId::from_str(lint_id.category()) {
            // Check if group was forbidden
            if self.forbidden.contains(group.as_str()) {
                return Level::Forbid;
            }

            if let Some(&level) = self.group_levels.get(&group) {
                return level;
            }
        }

        // Check for all-level override
        if self.forbidden.contains("all") {
            return Level::Forbid;
        }

        if let Some(level) = self.all_level {
            return level;
        }

        // Return default
        default_level
    }

    /// Checks if a lint is currently allowed (suppressed).
    pub fn is_allowed(&self, lint_id: &LintId, default_level: Level) -> bool {
        self.resolve_level(lint_id, default_level) == Level::Allow
    }

    /// Clears all directives.
    pub fn clear(&mut self) {
        self.lint_levels.clear();
        self.group_levels.clear();
        self.forbidden.clear();
        self.all_level = None;
    }
}

/// Scope-aware suppression tracker for nested scopes.
#[derive(Clone, Debug, Default)]
pub struct ScopedSuppressions {
    /// Stack of suppression maps for nested scopes.
    scopes: Vec<SuppressionMap>,
}

impl ScopedSuppressions {
    /// Creates a new scoped suppression tracker.
    pub fn new() -> Self {
        ScopedSuppressions {
            scopes: vec![SuppressionMap::new()],
        }
    }

    /// Pushes a new scope.
    pub fn push_scope(&mut self) {
        self.scopes.push(SuppressionMap::new());
    }

    /// Pops the current scope.
    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    /// Adds a directive to the current scope.
    pub fn add_directive(&mut self, directive: Directive) {
        if let Some(current) = self.scopes.last_mut() {
            current.add_directive(directive);
        }
    }

    /// Resolves the effective level for a lint, checking all scopes.
    /// Inner scopes take precedence over outer scopes.
    pub fn resolve_level(&self, lint_id: &LintId, default_level: Level) -> Level {
        // Check scopes from innermost to outermost
        for scope in self.scopes.iter().rev() {
            let level = scope.resolve_level(lint_id, default_level);
            // If this scope has an override (not just the default), use it
            if level != default_level || scope.lint_levels.contains_key(lint_id.as_str()) {
                return level;
            }
        }
        default_level
    }

    /// Checks if a lint is currently allowed.
    pub fn is_allowed(&self, lint_id: &LintId, default_level: Level) -> bool {
        self.resolve_level(lint_id, default_level) == Level::Allow
    }
}

/// Parses multiple targets from a comma-separated string.
/// E.g., "style::nested_if_else, correctness" -> [Lint, Group]
pub fn parse_targets(s: &str) -> Vec<LintTarget> {
    s.split(',')
        .filter_map(|part| LintTarget::parse(part.trim()))
        .collect()
}

/// Parses a directive with multiple targets.
/// E.g., "allow(style::nested_if_else, correctness)"
pub fn parse_directive_multi(s: &str) -> Vec<Directive> {
    let s = s.trim();

    let open_paren = match s.find('(') {
        Some(idx) => idx,
        None => return vec![],
    };
    if !s.ends_with(')') {
        return vec![];
    }

    let kind_str = &s[..open_paren];
    let targets_str = &s[open_paren + 1..s.len() - 1];

    let kind = match DirectiveKind::from_str(kind_str) {
        Some(k) => k,
        None => return vec![],
    };

    parse_targets(targets_str)
        .into_iter()
        .map(|target| Directive::new(kind, target))
        .collect()
}
