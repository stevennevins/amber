// Lint Registry Module
// Contains lint definitions and provides lookup functionality.

use std::collections::HashMap;

use super::ids::{LintGroupId, LintId};
use super::levels::Level;

/// Definition of a single lint rule.
#[derive(Clone, Debug)]
pub struct LintDefinition {
    /// Unique identifier for this lint.
    pub id: LintId,
    /// The group this lint belongs to.
    pub group: LintGroupId,
    /// Default severity level for this lint.
    pub default_level: Level,
    /// Short summary of what this lint checks for.
    pub summary: &'static str,
    /// Detailed explanation shown with --explain.
    pub explanation: &'static str,
    /// Whether this lint has an automatic fix.
    pub has_fix: bool,
}

impl LintDefinition {
    /// Creates a new lint definition.
    pub fn new(
        id: LintId,
        group: LintGroupId,
        default_level: Level,
        summary: &'static str,
        explanation: &'static str,
        has_fix: bool,
    ) -> Self {
        LintDefinition {
            id,
            group,
            default_level,
            summary,
            explanation,
            has_fix,
        }
    }
}

/// Registry containing all registered lints.
#[derive(Clone, Debug, Default)]
pub struct LintRegistry {
    /// All lint definitions indexed by ID.
    lints: HashMap<&'static str, LintDefinition>,
    /// Lints grouped by their group ID.
    by_group: HashMap<LintGroupId, Vec<LintId>>,
}

impl LintRegistry {
    /// Creates a new empty registry.
    pub fn new() -> Self {
        LintRegistry {
            lints: HashMap::new(),
            by_group: HashMap::new(),
        }
    }

    /// Creates a registry with all built-in lints registered.
    pub fn with_builtin_lints() -> Self {
        let mut registry = Self::new();
        register_builtin_lints(&mut registry);
        registry
    }

    /// Registers a lint definition.
    pub fn register(&mut self, def: LintDefinition) {
        let id = def.id.clone();
        let group = def.group;

        self.lints.insert(def.id.as_str(), def);

        self.by_group
            .entry(group)
            .or_default()
            .push(id);
    }

    /// Gets a lint definition by ID.
    pub fn get(&self, id: &LintId) -> Option<&LintDefinition> {
        self.lints.get(id.as_str())
    }

    /// Gets all lints in a specific group.
    pub fn get_by_group(&self, group: LintGroupId) -> Vec<&LintDefinition> {
        self.by_group
            .get(&group)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.lints.get(id.as_str()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Lists all registered lints.
    pub fn list_all(&self) -> Vec<&LintDefinition> {
        self.lints.values().collect()
    }

    /// Gets the default level for a lint.
    pub fn default_level(&self, id: &LintId) -> Level {
        self.get(id)
            .map(|def| def.default_level)
            .unwrap_or(Level::Warn)
    }

    /// Checks if a lint ID is registered.
    pub fn contains(&self, id: &LintId) -> bool {
        self.lints.contains_key(id.as_str())
    }

    /// Returns the number of registered lints.
    pub fn len(&self) -> usize {
        self.lints.len()
    }

    /// Returns true if no lints are registered.
    pub fn is_empty(&self) -> bool {
        self.lints.is_empty()
    }
}

/// Registers all built-in lints.
/// These are the seed lints that map to existing Amber warnings.
fn register_builtin_lints(registry: &mut LintRegistry) {
    // style::nested_if_else - maps to #[allow_nested_if_else]
    registry.register(LintDefinition::new(
        LintId::new("style::nested_if_else"),
        LintGroupId::Style,
        Level::Warn,
        "Nested if-else can be simplified with if-chain",
        r#"This lint detects nested if-else statements that could be rewritten
as if-chains for better readability.

Example of code that triggers this lint:
```amber
if condition1 {
    // ...
} else {
    if condition2 {
        // ...
    }
}
```

Should be written as:
```amber
if condition1 {
    // ...
} else if condition2 {
    // ...
}
```

To suppress this lint, use `#[allow(style::nested_if_else)]` or the
legacy `#[allow_nested_if_else]` attribute."#,
        true, // has fix
    ));

    // correctness::absurd_cast - maps to #[allow_absurd_cast]
    registry.register(LintDefinition::new(
        LintId::new("correctness::absurd_cast"),
        LintGroupId::Correctness,
        Level::Warn,
        "Cast will always fail or is redundant",
        r#"This lint detects type casts that are either:
- Always going to fail at runtime
- Redundant because the value is already of the target type

Example:
```amber
let text = "hello"
let num = text as Num  // Will always fail
```

To suppress this lint, use `#[allow(correctness::absurd_cast)]` or the
legacy `#[allow_absurd_cast]` attribute."#,
        false,
    ));

    // correctness::dead_code - maps to #[allow_dead_code]
    registry.register(LintDefinition::new(
        LintId::new("correctness::dead_code"),
        LintGroupId::Correctness,
        Level::Warn,
        "Code will never be executed",
        r#"This lint detects code that can never be reached because:
- It follows a condition that is always true/false
- It follows an unconditional return/break/continue

Example:
```amber
if true {
    echo "always"
} else {
    echo "never"  // dead code
}
```

To suppress this lint, use `#[allow(correctness::dead_code)]` or the
legacy `#[allow_dead_code]` attribute."#,
        false,
    ));

    // style::unused_variable - for unused variable warnings
    registry.register(LintDefinition::new(
        LintId::new("style::unused_variable"),
        LintGroupId::Style,
        Level::Warn,
        "Variable is declared but never used",
        r#"This lint detects variables that are declared but never used in the code.
Unused variables can indicate dead code or missing logic.

Example:
```amber
let unused = 42  // Warning: Unused variable 'unused'
echo "hello"
```

To suppress this warning, either:
- Remove the unused variable
- Prefix the variable name with underscore: `let _unused = 42`
- Use `#[allow(style::unused_variable)]` attribute"#,
        false,
    ));

    // style::prefer_const - for variables that could be const
    registry.register(LintDefinition::new(
        LintId::new("style::prefer_const"),
        LintGroupId::Style,
        Level::Warn,
        "Variable is never modified, consider using 'const'",
        r#"This lint detects variables that are never modified after declaration
and could be declared as constants instead.

Example:
```amber
let value = 42  // Warning: never modified
echo value
```

Should be written as:
```amber
const value = 42
echo value
```"#,
        true, // has fix
    ));

    // style::camel_case - maps to #[allow_camel_case]
    registry.register(LintDefinition::new(
        LintId::new("style::camel_case"),
        LintGroupId::Style,
        Level::Warn,
        "Identifier uses camelCase instead of snake_case",
        r#"This lint detects identifiers that use camelCase naming instead of
the preferred snake_case style in Amber.

Example:
```amber
let myVariable = 42  // Warning: use my_variable instead
```

To suppress this lint, use `#[allow(style::camel_case)]` or the
legacy `#[allow_camel_case]` attribute."#,
        true, // has fix
    ));
}

/// Mapping from legacy flag names to lint IDs.
pub fn legacy_flag_to_lint_id(flag: &str) -> Option<LintId> {
    match flag {
        "allow_nested_if_else" => Some(LintId::new("style::nested_if_else")),
        "allow_absurd_cast" => Some(LintId::new("correctness::absurd_cast")),
        "allow_dead_code" => Some(LintId::new("correctness::dead_code")),
        "allow_camel_case" => Some(LintId::new("style::camel_case")),
        _ => None,
    }
}
