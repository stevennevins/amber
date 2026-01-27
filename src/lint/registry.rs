//! Lint registry for managing lint definitions, groups, and passes.

use std::collections::HashMap;
use super::ids::{
    LintId, LintGroup,
    NESTED_IF_ELSE, CAMEL_CASE, GENERIC_RETURN,
    ABSURD_CAST, DEAD_CODE, UNREACHABLE_CODE, ALWAYS_TRUE_CONDITION,
    DEEP_NESTING, NEEDLESS_SUBSHELL, REQUIRES_BASH_5,
};
use super::levels::Level;

/// A complete definition of a lint rule.
#[derive(Debug, Clone)]
pub struct LintDefinition {
    /// The unique lint identifier.
    pub id: LintId,
    /// The group this lint belongs to.
    pub group: LintGroup,
    /// The default severity level.
    pub default_level: Level,
    /// A short summary of what the lint detects.
    pub summary: &'static str,
    /// A longer explanation for `--explain`.
    pub explanation: &'static str,
    /// Whether this lint has an automatic fix.
    pub has_fix: bool,
}

impl LintDefinition {
    pub const fn new(
        id: LintId,
        group: LintGroup,
        default_level: Level,
        summary: &'static str,
        explanation: &'static str,
        has_fix: bool,
    ) -> Self {
        Self {
            id,
            group,
            default_level,
            summary,
            explanation,
            has_fix,
        }
    }
}

/// The central registry of all lints.
pub struct LintRegistry {
    /// All lint definitions, keyed by their ID string.
    lints: HashMap<&'static str, LintDefinition>,
    /// Group memberships.
    groups: HashMap<LintGroup, Vec<&'static str>>,
    /// Legacy flag name mappings to lint IDs.
    legacy_aliases: HashMap<&'static str, &'static str>,
}

impl LintRegistry {
    /// Creates a new registry with all built-in lints.
    pub fn new() -> Self {
        let mut registry = Self {
            lints: HashMap::new(),
            groups: HashMap::new(),
            legacy_aliases: HashMap::new(),
        };

        // Register built-in lints
        registry.register_builtin_lints();

        // Register legacy aliases for backward compatibility
        registry.register_legacy_aliases();

        registry
    }

    fn register_builtin_lints(&mut self) {
        // Style lints
        self.register(LintDefinition::new(
            NESTED_IF_ELSE,
            LintGroup::Style,
            Level::Warn,
            "nested if-else should use if-chain instead",
            r#"This lint detects nested if-else statements that could be rewritten using
Amber's if-chain syntax for better readability.

Example of code that triggers this lint:
```
if cond1 {
    // ...
} else {
    if cond2 {
        // ...
    }
}
```

Prefer using if-chain:
```
if cond1 {
    // ...
} else if cond2 {
    // ...
}
```

To suppress this lint, add `#[allow(style::nested_if_else)]` to the function."#,
            false,
        ));

        self.register(LintDefinition::new(
            CAMEL_CASE,
            LintGroup::Style,
            Level::Warn,
            "variable names should use snake_case instead of camelCase",
            r#"This lint detects variable names that use camelCase instead of the
conventional snake_case naming style in Amber.

Example of code that triggers this lint:
```
let myVariable = 42
```

Prefer:
```
let my_variable = 42
```

To suppress this lint, add `#[allow(style::camel_case)]` to the function."#,
            false,
        ));

        // Correctness lints
        self.register(LintDefinition::new(
            ABSURD_CAST,
            LintGroup::Correctness,
            Level::Warn,
            "casting between incompatible types may cause unexpected behavior",
            r#"This lint warns about type casts that may not make sense or could lead
to unexpected runtime behavior.

Example of code that triggers this lint:
```
let x = "hello" as Num  // String to number cast
```

Consider whether the cast is actually needed, or if there's a better way
to handle the type conversion.

To suppress this lint, add `#[allow(correctness::absurd_cast)]` to the function."#,
            false,
        ));

        self.register(LintDefinition::new(
            DEAD_CODE,
            LintGroup::Correctness,
            Level::Warn,
            "code that will never be executed",
            r#"This lint detects code branches that will never execute due to
constant conditions.

Example of code that triggers this lint:
```
if false {
    echo "This will never run"
}
```

To suppress this lint, add `#[allow(correctness::dead_code)]` to the function."#,
            false,
        ));

        self.register(LintDefinition::new(
            GENERIC_RETURN,
            LintGroup::Style,
            Level::Allow,  // Off by default - opt-in lint
            "generic return type could be more specific",
            r#"This lint detects functions that return a generic type when a more
specific type could be used for better type safety and clarity.

To enable this lint, use `-W style::generic_return` or `--warn style::generic_return`.
To suppress this lint, add `#[allow(style::generic_return)]` to the function."#,
            false,
        ));

        self.register(LintDefinition::new(
            UNREACHABLE_CODE,
            LintGroup::Correctness,
            Level::Warn,  // Implemented - warn by default
            "code after a return statement will never execute",
            r#"This lint detects statements that appear after an unconditional
return, break, continue, or fail statement and will never be executed.

Example of code that triggers this lint:
```
fun example() {
    return 42
    echo "This will never run"  // unreachable
}
```

To suppress this lint, add `#[allow(correctness::unreachable_code)]` to the function."#,
            false,
        ));

        self.register(LintDefinition::new(
            ALWAYS_TRUE_CONDITION,
            LintGroup::Correctness,
            Level::Warn,
            "condition is always true or always false",
            r#"This lint detects conditions that can be evaluated at compile time
and will always have the same boolean result.

Example of code that triggers this lint:
```
if 1 > 0 {  // always true
    echo "This always runs"
}
```

To suppress this lint, add `#[allow(correctness::always_true_condition)]` to the function."#,
            false,
        ));

        // Complexity lints
        self.register(LintDefinition::new(
            DEEP_NESTING,
            LintGroup::Complexity,
            Level::Allow,
            "code has excessive nesting depth",
            r#"This lint detects code with deeply nested control structures that
may be difficult to read and maintain.

NOTE: This lint is currently non-functional because AST nodes don't expose
position information. It will be enabled once AST types provide public
position accessors.

Consider refactoring deeply nested code into separate functions or
using early returns to reduce nesting.

To suppress this lint, add `#[allow(complexity::deep_nesting)]` to the function."#,
            false,
        ));

        // Performance lints
        self.register(LintDefinition::new(
            NEEDLESS_SUBSHELL,
            LintGroup::Perf,
            Level::Allow,  // Allow by default - not yet implemented
            "subshell is unnecessary and adds overhead",
            r#"This lint detects command substitutions or subshells that are
created unnecessarily, adding process overhead.

NOTE: This lint is not yet implemented. It is reserved for future use.

Consider using variable assignments or built-in operations instead.

To suppress this lint, add `#[allow(perf::needless_subshell)]` to the function."#,
            false,
        ));

        // Bash compatibility lints
        self.register(LintDefinition::new(
            REQUIRES_BASH_5,
            LintGroup::Bash,
            Level::Allow,  // Allow by default - not yet implemented
            "feature requires Bash 5.0 or later",
            r#"This lint detects usage of features that require Bash 5.0 or later,
which may not be available on older systems.

NOTE: This lint is not yet implemented. It is reserved for future use.

Consider using alternative constructs for better compatibility, or
ensure your target environment has Bash 5.0+.

To suppress this lint, add `#[allow(bash::requires_bash_5)]` to the function."#,
            false,
        ));
    }

    fn register_legacy_aliases(&mut self) {
        // Map legacy #[allow_*] flags to new lint IDs
        self.legacy_aliases.insert("allow_nested_if_else", "style::nested_if_else");
        self.legacy_aliases.insert("allow_camel_case", "style::camel_case");
        self.legacy_aliases.insert("allow_absurd_cast", "correctness::absurd_cast");
        self.legacy_aliases.insert("allow_dead_code", "correctness::dead_code");
    }

    /// Registers a lint definition.
    pub fn register(&mut self, def: LintDefinition) {
        let id_str = def.id.as_str();
        let group = def.group;

        self.lints.insert(id_str, def);

        self.groups
            .entry(group)
            .or_insert_with(Vec::new)
            .push(id_str);
    }

    /// Looks up a lint by its ID.
    pub fn get(&self, id: &str) -> Option<&LintDefinition> {
        self.lints.get(id)
    }

    /// Looks up a lint ID by a legacy flag name.
    pub fn resolve_legacy_alias(&self, flag_name: &str) -> Option<&'static str> {
        self.legacy_aliases.get(flag_name).copied()
    }

    /// Returns all lints in a group.
    pub fn lints_in_group(&self, group: LintGroup) -> Vec<&LintDefinition> {
        self.groups
            .get(&group)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.lints.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Returns all registered lints.
    pub fn all_lints(&self) -> impl Iterator<Item = &LintDefinition> {
        self.lints.values()
    }

    /// Returns the number of registered lints.
    pub fn len(&self) -> usize {
        self.lints.len()
    }

    /// Returns true if no lints are registered.
    pub fn is_empty(&self) -> bool {
        self.lints.is_empty()
    }

    /// Returns all lint IDs as strings.
    pub fn all_lint_ids(&self) -> Vec<&'static str> {
        self.lints.keys().copied().collect()
    }

    /// Returns the default level for a lint.
    pub fn default_level(&self, id: &str) -> Level {
        self.lints
            .get(id)
            .map(|def| def.default_level)
            .unwrap_or(Level::Warn)
    }

    /// Returns the default level for a lint group.
    pub fn default_group_level(&self, group: LintGroup) -> Level {
        match group {
            LintGroup::Correctness => Level::Warn,
            LintGroup::Style => Level::Warn,
            LintGroup::Complexity => Level::Allow,
            LintGroup::Perf => Level::Warn,
            LintGroup::Bash => Level::Warn,
            LintGroup::Security => Level::Warn,
            LintGroup::Pedantic => Level::Allow,
            LintGroup::Nursery => Level::Allow,
        }
    }
}

impl Default for LintRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Global registry instance.
static REGISTRY: std::sync::OnceLock<LintRegistry> = std::sync::OnceLock::new();

/// Returns the global lint registry.
pub fn global_registry() -> &'static LintRegistry {
    REGISTRY.get_or_init(LintRegistry::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_has_builtin_lints() {
        let registry = LintRegistry::new();
        assert!(registry.get("style::nested_if_else").is_some());
        assert!(registry.get("correctness::absurd_cast").is_some());
    }

    #[test]
    fn test_legacy_alias_resolution() {
        let registry = LintRegistry::new();
        assert_eq!(
            registry.resolve_legacy_alias("allow_nested_if_else"),
            Some("style::nested_if_else")
        );
    }

    #[test]
    fn test_group_lints() {
        let registry = LintRegistry::new();
        let style_lints = registry.lints_in_group(LintGroup::Style);
        assert!(!style_lints.is_empty());
    }

    #[test]
    fn test_registry_completeness() {
        // Verify all 10 declared lints are registered
        let registry = LintRegistry::new();

        // Total lint count
        assert_eq!(registry.len(), 10, "Registry should have exactly 10 lints");

        // Style lints (3)
        assert!(registry.get("style::nested_if_else").is_some(), "Missing style::nested_if_else");
        assert!(registry.get("style::camel_case").is_some(), "Missing style::camel_case");
        assert!(registry.get("style::generic_return").is_some(), "Missing style::generic_return");

        // Correctness lints (4)
        assert!(registry.get("correctness::absurd_cast").is_some(), "Missing correctness::absurd_cast");
        assert!(registry.get("correctness::dead_code").is_some(), "Missing correctness::dead_code");
        assert!(registry.get("correctness::unreachable_code").is_some(), "Missing correctness::unreachable_code");
        assert!(registry.get("correctness::always_true_condition").is_some(), "Missing correctness::always_true_condition");

        // Complexity lints (1)
        assert!(registry.get("complexity::deep_nesting").is_some(), "Missing complexity::deep_nesting");

        // Perf lints (1)
        assert!(registry.get("perf::needless_subshell").is_some(), "Missing perf::needless_subshell");

        // Bash lints (1)
        assert!(registry.get("bash::requires_bash_5").is_some(), "Missing bash::requires_bash_5");
    }

    #[test]
    fn test_group_membership() {
        let registry = LintRegistry::new();

        // Style group should have 3 lints
        let style_lints = registry.lints_in_group(LintGroup::Style);
        assert_eq!(style_lints.len(), 3, "Style group should have 3 lints");

        // Correctness group should have 4 lints
        let correctness_lints = registry.lints_in_group(LintGroup::Correctness);
        assert_eq!(correctness_lints.len(), 4, "Correctness group should have 4 lints");

        // Complexity group should have 1 lint
        let complexity_lints = registry.lints_in_group(LintGroup::Complexity);
        assert_eq!(complexity_lints.len(), 1, "Complexity group should have 1 lint");

        // Perf group should have 1 lint
        let perf_lints = registry.lints_in_group(LintGroup::Perf);
        assert_eq!(perf_lints.len(), 1, "Perf group should have 1 lint");

        // Bash group should have 1 lint
        let bash_lints = registry.lints_in_group(LintGroup::Bash);
        assert_eq!(bash_lints.len(), 1, "Bash group should have 1 lint");
    }

    #[test]
    fn test_default_levels() {
        let registry = LintRegistry::new();

        // Most lints default to Warn
        assert_eq!(registry.default_level("style::nested_if_else"), Level::Warn);
        assert_eq!(registry.default_level("style::camel_case"), Level::Warn);
        assert_eq!(registry.default_level("correctness::absurd_cast"), Level::Warn);

        // Complexity lints default to Allow
        assert_eq!(registry.default_level("complexity::deep_nesting"), Level::Allow);

        // Unknown lints default to Warn
        assert_eq!(registry.default_level("unknown::lint"), Level::Warn);
    }

    #[test]
    fn test_opt_in_lints_default_to_allow() {
        // These lints are opt-in (default to Allow) and need explicit enabling
        let registry = LintRegistry::new();

        // style::generic_return - off by default
        assert_eq!(
            registry.default_level("style::generic_return"),
            Level::Allow,
            "style::generic_return should be Allow by default (opt-in)"
        );

        // complexity::deep_nesting - off by default (also non-functional)
        assert_eq!(
            registry.default_level("complexity::deep_nesting"),
            Level::Allow,
            "complexity::deep_nesting should be Allow by default (opt-in)"
        );

        // perf::needless_subshell - off by default (not yet implemented)
        assert_eq!(
            registry.default_level("perf::needless_subshell"),
            Level::Allow,
            "perf::needless_subshell should be Allow by default (not implemented)"
        );

        // bash::requires_bash_5 - off by default (not yet implemented)
        assert_eq!(
            registry.default_level("bash::requires_bash_5"),
            Level::Allow,
            "bash::requires_bash_5 should be Allow by default (not implemented)"
        );
    }

    #[test]
    fn test_warn_by_default_lints() {
        // These lints warn by default and are always active
        let registry = LintRegistry::new();

        assert_eq!(registry.default_level("style::nested_if_else"), Level::Warn);
        assert_eq!(registry.default_level("style::camel_case"), Level::Warn);
        assert_eq!(registry.default_level("correctness::absurd_cast"), Level::Warn);
        assert_eq!(registry.default_level("correctness::dead_code"), Level::Warn);
        assert_eq!(registry.default_level("correctness::unreachable_code"), Level::Warn);
        assert_eq!(registry.default_level("correctness::always_true_condition"), Level::Warn);
        // Note: needless_subshell and requires_bash_5 are now Allow (unimplemented)
    }

    #[test]
    fn test_lint_descriptions() {
        let registry = LintRegistry::new();

        // Verify all lints have non-empty descriptions
        for lint_id in [
            "style::nested_if_else",
            "style::camel_case",
            "style::generic_return",
            "correctness::absurd_cast",
            "correctness::dead_code",
            "correctness::unreachable_code",
            "correctness::always_true_condition",
            "complexity::deep_nesting",
            "perf::needless_subshell",
            "bash::requires_bash_5",
        ] {
            let lint = registry.get(lint_id).expect(&format!("Lint {} should exist", lint_id));
            assert!(!lint.summary.is_empty(), "Lint {} should have a summary", lint_id);
            assert!(!lint.explanation.is_empty(), "Lint {} should have an explanation", lint_id);
        }
    }

    #[test]
    fn test_lint_id_format() {
        let registry = LintRegistry::new();

        // Verify all lint IDs follow the category::name format
        for lint_id in registry.all_lint_ids() {
            assert!(
                lint_id.contains("::"),
                "Lint ID '{}' should contain '::'",
                lint_id
            );
            let parts: Vec<&str> = lint_id.split("::").collect();
            assert_eq!(
                parts.len(),
                2,
                "Lint ID '{}' should have exactly one '::'",
                lint_id
            );
            assert!(
                !parts[0].is_empty(),
                "Lint ID '{}' should have a non-empty category",
                lint_id
            );
            assert!(
                !parts[1].is_empty(),
                "Lint ID '{}' should have a non-empty name",
                lint_id
            );
        }
    }

    #[test]
    fn test_lint_passes_registered_in_registry() {
        use super::super::passes::late_passes;

        let registry = LintRegistry::new();

        // Verify all lint IDs from passes are registered in the registry
        for pass in late_passes() {
            for lint_id in pass.lint_ids() {
                assert!(
                    registry.get(lint_id.as_str()).is_some(),
                    "Lint ID '{}' from pass '{}' should be registered in the registry",
                    lint_id.as_str(),
                    pass.name()
                );
            }
        }
    }

    #[test]
    fn test_all_lint_groups_have_lints() {
        let registry = LintRegistry::new();

        // Verify all lint groups have at least one lint
        for group in [
            LintGroup::Style,
            LintGroup::Correctness,
            LintGroup::Complexity,
            LintGroup::Perf,
            LintGroup::Bash,
        ] {
            let lints = registry.lints_in_group(group);
            assert!(
                !lints.is_empty(),
                "Lint group {:?} should have at least one lint",
                group
            );
        }
    }
}
