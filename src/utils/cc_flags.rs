#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum CCFlags {
    AllowNestedIfElse,
    AllowAbsurdCast,
    AllowCamelCase,
    AllowDeadCode,
    AllowGenericReturn,
    AllowUnreachableCode,
    AllowDeepNesting,
    AllowNeedlessSubshell,
    AllowRequiresBash5,
    UndefinedFlag
}

/// A lint directive parsed from source attributes.
/// Represents #[allow(...)], #[warn(...)], #[deny(...)], #[forbid(...)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintDirective {
    pub level: DirectiveLevel,
    pub lint_id: String,
}

/// The level specified in a lint directive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveLevel {
    Allow,
    Warn,
    Deny,
    Forbid,
}

impl LintDirective {
    pub fn new(level: DirectiveLevel, lint_id: String) -> Self {
        Self { level, lint_id }
    }
}

/// Parses an attribute flag and returns the corresponding CCFlags.
///
/// Supports both legacy format and new canonical format:
/// - Legacy: `#[allow_nested_if_else]` -> "allow_nested_if_else"
/// - Canonical: `#[allow(style::nested_if_else)]` -> "allow(style::nested_if_else)"
/// - Multiple: `#[allow(lint1, lint2)]` -> returns first recognized flag
pub fn get_ccflag_by_name(flag: &str) -> CCFlags {
    // First check for legacy format
    match flag {
        "allow_nested_if_else" => return CCFlags::AllowNestedIfElse,
        "allow_camel_case" => return CCFlags::AllowCamelCase,
        "allow_absurd_cast" => return CCFlags::AllowAbsurdCast,
        "allow_dead_code" => return CCFlags::AllowDeadCode,
        "allow_generic_return" => return CCFlags::AllowGenericReturn,
        "allow_unreachable_code" => return CCFlags::AllowUnreachableCode,
        "allow_deep_nesting" => return CCFlags::AllowDeepNesting,
        "allow_needless_subshell" => return CCFlags::AllowNeedlessSubshell,
        "allow_requires_bash_5" => return CCFlags::AllowRequiresBash5,
        _ => {}
    }

    // Check for canonical format: allow(<lint_id>) or deny/warn/forbid
    if let Some(lint_ids) = parse_canonical_directive(flag) {
        // Try each lint ID until we find one that maps to a CCFlag
        for lint_id in lint_ids {
            let ccflag = lint_id_to_ccflag(lint_id.trim());
            if ccflag != CCFlags::UndefinedFlag {
                return ccflag;
            }
        }
    }

    CCFlags::UndefinedFlag
}

/// Returns all CCFlags from a canonical directive (supports multiple targets and groups).
/// Group names like "style" are expanded to all CCFlags for that group.
pub fn get_all_ccflags_by_name(flag: &str) -> Vec<CCFlags> {
    // First check for legacy format
    match flag {
        "allow_nested_if_else" => return vec![CCFlags::AllowNestedIfElse],
        "allow_camel_case" => return vec![CCFlags::AllowCamelCase],
        "allow_absurd_cast" => return vec![CCFlags::AllowAbsurdCast],
        "allow_dead_code" => return vec![CCFlags::AllowDeadCode],
        "allow_generic_return" => return vec![CCFlags::AllowGenericReturn],
        "allow_unreachable_code" => return vec![CCFlags::AllowUnreachableCode],
        "allow_deep_nesting" => return vec![CCFlags::AllowDeepNesting],
        "allow_needless_subshell" => return vec![CCFlags::AllowNeedlessSubshell],
        "allow_requires_bash_5" => return vec![CCFlags::AllowRequiresBash5],
        _ => {}
    }

    // Check for canonical format with multiple targets
    if let Some(lint_ids) = parse_canonical_directive(flag) {
        let mut result = Vec::new();
        for id in lint_ids {
            let id = id.trim();
            // First try as a specific lint ID
            let ccflag = lint_id_to_ccflag(id);
            if ccflag != CCFlags::UndefinedFlag {
                result.push(ccflag);
            } else {
                // Try as a group name - expand to all CCFlags in the group
                let group_flags = group_to_ccflags(id);
                result.extend(group_flags);
            }
        }
        return result;
    }

    vec![]
}

/// Parses a canonical directive like "allow(style::nested_if_else)" or "deny(correctness)"
/// Returns the lint IDs or group names if successfully parsed.
/// Supports multiple targets: "allow(lint1, lint2)"
fn parse_canonical_directive(attr: &str) -> Option<Vec<&str>> {
    // Check for allow/warn/deny/forbid prefix
    let (directive, rest) = if attr.starts_with("allow(") && attr.ends_with(')') {
        ("allow", &attr[6..attr.len()-1])
    } else if attr.starts_with("warn(") && attr.ends_with(')') {
        ("warn", &attr[5..attr.len()-1])
    } else if attr.starts_with("deny(") && attr.ends_with(')') {
        ("deny", &attr[5..attr.len()-1])
    } else if attr.starts_with("forbid(") && attr.ends_with(')') {
        ("forbid", &attr[7..attr.len()-1])
    } else {
        return None;
    };

    // Only "allow" translates to CCFlags for backward compat
    // warn/deny/forbid are handled by the lint system directly
    if directive == "allow" {
        // Split by comma to support multiple targets
        Some(rest.split(',').collect())
    } else {
        // For non-allow directives, we still recognize them but return None
        // The lint framework handles them separately
        None
    }
}

/// Parses all lint directives from an attribute string.
/// Returns a list of LintDirectives for allow/warn/deny/forbid.
pub fn parse_lint_directives(attr: &str) -> Vec<LintDirective> {
    let mut directives = Vec::new();

    // Check for allow/warn/deny/forbid prefix
    let (level, rest) = if attr.starts_with("allow(") && attr.ends_with(')') {
        (DirectiveLevel::Allow, &attr[6..attr.len()-1])
    } else if attr.starts_with("warn(") && attr.ends_with(')') {
        (DirectiveLevel::Warn, &attr[5..attr.len()-1])
    } else if attr.starts_with("deny(") && attr.ends_with(')') {
        (DirectiveLevel::Deny, &attr[5..attr.len()-1])
    } else if attr.starts_with("forbid(") && attr.ends_with(')') {
        (DirectiveLevel::Forbid, &attr[7..attr.len()-1])
    } else {
        return directives;
    };

    // Split by comma for multiple targets
    for lint_id in rest.split(',') {
        let lint_id = lint_id.trim();
        if !lint_id.is_empty() {
            directives.push(LintDirective::new(level, lint_id.to_string()));
        }
    }

    directives
}

/// Checks if an attribute looks like a malformed lint directive.
/// Returns a warning message if the attribute appears to be a typo or malformed directive.
pub fn check_malformed_directive(attr: &str) -> Option<String> {
    // List of valid directive prefixes
    let valid_prefixes = ["allow(", "warn(", "deny(", "forbid("];
    let typo_patterns = [
        ("alow(", "allow("),
        ("alllw(", "allow("),
        ("alolw(", "allow("),
        ("warrn(", "warn("),
        ("wran(", "warn("),
        ("dney(", "deny("),
        ("dnay(", "deny("),
        ("forbi(", "forbid("),
        ("forbdi(", "forbid("),
    ];

    // Check for common typos
    for (typo, correct) in &typo_patterns {
        if attr.starts_with(typo) {
            return Some(format!(
                "malformed directive `#[{}]`: did you mean `#[{}`?",
                attr, correct
            ));
        }
    }

    // Check for missing closing parenthesis
    for prefix in &valid_prefixes {
        if attr.starts_with(prefix) && !attr.ends_with(')') {
            return Some(format!(
                "malformed directive `#[{}]`: missing closing parenthesis",
                attr
            ));
        }
    }

    // Check for directives with empty content
    for prefix in &valid_prefixes {
        if attr.starts_with(prefix) && attr.ends_with(')') {
            let content_start = prefix.len();
            let content_end = attr.len() - 1;
            let content = &attr[content_start..content_end];
            if content.trim().is_empty() {
                return Some(format!(
                    "malformed directive `#[{}]`: empty lint target",
                    attr
                ));
            }
        }
    }

    None
}

/// Maps a lint ID to the corresponding CCFlag (for allow directives).
/// NOTE: Does NOT handle group names - use group_to_ccflags for that.
fn lint_id_to_ccflag(lint_id: &str) -> CCFlags {
    match lint_id {
        // Style lints
        "style::nested_if_else" => CCFlags::AllowNestedIfElse,
        "style::camel_case" => CCFlags::AllowCamelCase,
        "style::generic_return" => CCFlags::AllowGenericReturn,
        // Correctness lints
        "correctness::absurd_cast" => CCFlags::AllowAbsurdCast,
        "correctness::dead_code" => CCFlags::AllowDeadCode,
        "correctness::always_true_condition" => CCFlags::AllowDeadCode, // shares flag with dead_code
        "correctness::unreachable_code" => CCFlags::AllowUnreachableCode,
        // Complexity lints
        "complexity::deep_nesting" => CCFlags::AllowDeepNesting,
        // Performance lints
        "perf::needless_subshell" => CCFlags::AllowNeedlessSubshell,
        // Bash compatibility lints
        "bash::requires_bash_5" => CCFlags::AllowRequiresBash5,
        _ => CCFlags::UndefinedFlag,
    }
}

/// Expands a group name into all CCFlags for that group.
/// Returns an empty vec if the name is not a recognized group.
fn group_to_ccflags(group: &str) -> Vec<CCFlags> {
    match group {
        "style" => vec![
            CCFlags::AllowNestedIfElse,
            CCFlags::AllowCamelCase,
            CCFlags::AllowGenericReturn,
        ],
        "correctness" => vec![
            CCFlags::AllowAbsurdCast,
            CCFlags::AllowDeadCode,
            CCFlags::AllowUnreachableCode,
        ],
        "complexity" => vec![
            CCFlags::AllowDeepNesting,
        ],
        "perf" => vec![
            CCFlags::AllowNeedlessSubshell,
        ],
        "bash" => vec![
            CCFlags::AllowRequiresBash5,
        ],
        _ => vec![],
    }
}

#[allow(dead_code)]
pub fn get_ccflag_name(flag: CCFlags) -> &'static str {
    match flag {
        CCFlags::AllowNestedIfElse => "allow_nested_if_else",
        CCFlags::AllowAbsurdCast => "allow_absurd_cast",
        CCFlags::AllowCamelCase => "allow_camel_case",
        CCFlags::AllowDeadCode => "allow_dead_code",
        CCFlags::AllowGenericReturn => "allow_generic_return",
        CCFlags::AllowUnreachableCode => "allow_unreachable_code",
        CCFlags::AllowDeepNesting => "allow_deep_nesting",
        CCFlags::AllowNeedlessSubshell => "allow_needless_subshell",
        CCFlags::AllowRequiresBash5 => "allow_requires_bash_5",
        CCFlags::UndefinedFlag => "undefined_flag"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_legacy_format() {
        assert_eq!(get_ccflag_by_name("allow_nested_if_else"), CCFlags::AllowNestedIfElse);
        assert_eq!(get_ccflag_by_name("allow_camel_case"), CCFlags::AllowCamelCase);
    }

    #[test]
    fn test_canonical_format() {
        assert_eq!(get_ccflag_by_name("allow(style::nested_if_else)"), CCFlags::AllowNestedIfElse);
        assert_eq!(get_ccflag_by_name("allow(style::camel_case)"), CCFlags::AllowCamelCase);
        assert_eq!(get_ccflag_by_name("allow(correctness::absurd_cast)"), CCFlags::AllowAbsurdCast);
    }

    #[test]
    fn test_multiple_targets() {
        // Multiple targets should return all recognized flags
        let flags = get_all_ccflags_by_name("allow(style::nested_if_else, style::camel_case)");
        assert_eq!(flags.len(), 2);
        assert!(flags.contains(&CCFlags::AllowNestedIfElse));
        assert!(flags.contains(&CCFlags::AllowCamelCase));
    }

    #[test]
    fn test_multiple_targets_with_unknown() {
        // Should return only recognized flags
        let flags = get_all_ccflags_by_name("allow(style::nested_if_else, unknown::lint)");
        assert_eq!(flags.len(), 1);
        assert!(flags.contains(&CCFlags::AllowNestedIfElse));
    }

    #[test]
    fn test_unknown_lint() {
        assert_eq!(get_ccflag_by_name("allow(unknown::lint)"), CCFlags::UndefinedFlag);
        assert_eq!(get_ccflag_by_name("unknown_flag"), CCFlags::UndefinedFlag);
    }

    #[test]
    fn test_parse_lint_directives_allow() {
        let directives = parse_lint_directives("allow(style::nested_if_else)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Allow);
        assert_eq!(directives[0].lint_id, "style::nested_if_else");
    }

    #[test]
    fn test_parse_lint_directives_warn() {
        let directives = parse_lint_directives("warn(style::camel_case)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Warn);
        assert_eq!(directives[0].lint_id, "style::camel_case");
    }

    #[test]
    fn test_parse_lint_directives_deny() {
        let directives = parse_lint_directives("deny(correctness::dead_code)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Deny);
        assert_eq!(directives[0].lint_id, "correctness::dead_code");
    }

    #[test]
    fn test_parse_lint_directives_forbid() {
        let directives = parse_lint_directives("forbid(security::unsafe_command)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Forbid);
        assert_eq!(directives[0].lint_id, "security::unsafe_command");
    }

    #[test]
    fn test_parse_lint_directives_multiple() {
        let directives = parse_lint_directives("warn(style::camel_case, style::nested_if_else)");
        assert_eq!(directives.len(), 2);
        assert_eq!(directives[0].level, DirectiveLevel::Warn);
        assert_eq!(directives[0].lint_id, "style::camel_case");
        assert_eq!(directives[1].level, DirectiveLevel::Warn);
        assert_eq!(directives[1].lint_id, "style::nested_if_else");
    }

    #[test]
    fn test_parse_lint_directives_invalid() {
        // Invalid format should return empty vec
        let directives = parse_lint_directives("invalid_format");
        assert!(directives.is_empty());
    }

    #[test]
    fn test_malformed_directive_typo() {
        let warning = check_malformed_directive("alow(style::nested_if_else)");
        assert!(warning.is_some());
        assert!(warning.unwrap().contains("did you mean"));
    }

    #[test]
    fn test_malformed_directive_unclosed() {
        let warning = check_malformed_directive("allow(style::nested_if_else");
        assert!(warning.is_some());
        assert!(warning.unwrap().contains("missing closing parenthesis"));
    }

    #[test]
    fn test_malformed_directive_empty() {
        let warning = check_malformed_directive("allow()");
        assert!(warning.is_some());
        assert!(warning.unwrap().contains("empty lint target"));
    }

    #[test]
    fn test_valid_directive_no_warning() {
        // Valid directives should return None
        assert!(check_malformed_directive("allow(style::nested_if_else)").is_none());
        assert!(check_malformed_directive("warn(correctness::dead_code)").is_none());
        assert!(check_malformed_directive("deny(style)").is_none());
        assert!(check_malformed_directive("forbid(correctness)").is_none());
    }

    // Tests for new lints added in the linter framework
    #[test]
    fn test_new_lints_canonical_format() {
        // style::generic_return
        assert_eq!(get_ccflag_by_name("allow(style::generic_return)"), CCFlags::AllowGenericReturn);
        // correctness::unreachable_code
        assert_eq!(get_ccflag_by_name("allow(correctness::unreachable_code)"), CCFlags::AllowUnreachableCode);
        // complexity::deep_nesting
        assert_eq!(get_ccflag_by_name("allow(complexity::deep_nesting)"), CCFlags::AllowDeepNesting);
        // perf::needless_subshell
        assert_eq!(get_ccflag_by_name("allow(perf::needless_subshell)"), CCFlags::AllowNeedlessSubshell);
        // bash::requires_bash_5
        assert_eq!(get_ccflag_by_name("allow(bash::requires_bash_5)"), CCFlags::AllowRequiresBash5);
    }

    #[test]
    fn test_new_lints_legacy_format() {
        assert_eq!(get_ccflag_by_name("allow_generic_return"), CCFlags::AllowGenericReturn);
        assert_eq!(get_ccflag_by_name("allow_unreachable_code"), CCFlags::AllowUnreachableCode);
        assert_eq!(get_ccflag_by_name("allow_deep_nesting"), CCFlags::AllowDeepNesting);
        assert_eq!(get_ccflag_by_name("allow_needless_subshell"), CCFlags::AllowNeedlessSubshell);
        assert_eq!(get_ccflag_by_name("allow_requires_bash_5"), CCFlags::AllowRequiresBash5);
    }

    #[test]
    fn test_new_lints_get_ccflag_name() {
        assert_eq!(get_ccflag_name(CCFlags::AllowGenericReturn), "allow_generic_return");
        assert_eq!(get_ccflag_name(CCFlags::AllowUnreachableCode), "allow_unreachable_code");
        assert_eq!(get_ccflag_name(CCFlags::AllowDeepNesting), "allow_deep_nesting");
        assert_eq!(get_ccflag_name(CCFlags::AllowNeedlessSubshell), "allow_needless_subshell");
        assert_eq!(get_ccflag_name(CCFlags::AllowRequiresBash5), "allow_requires_bash_5");
    }

    #[test]
    fn test_new_lints_get_all_ccflags() {
        // Test that multiple new lints can be retrieved together
        let flags = get_all_ccflags_by_name("allow(style::generic_return, correctness::unreachable_code)");
        assert_eq!(flags.len(), 2);
        assert!(flags.contains(&CCFlags::AllowGenericReturn));
        assert!(flags.contains(&CCFlags::AllowUnreachableCode));
    }

    #[test]
    fn test_new_lints_directives() {
        // Test parsing directives for new lints
        let directives = parse_lint_directives("warn(style::generic_return)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Warn);
        assert_eq!(directives[0].lint_id, "style::generic_return");

        let directives = parse_lint_directives("deny(correctness::unreachable_code)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Deny);
        assert_eq!(directives[0].lint_id, "correctness::unreachable_code");

        let directives = parse_lint_directives("forbid(complexity::deep_nesting)");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].level, DirectiveLevel::Forbid);
        assert_eq!(directives[0].lint_id, "complexity::deep_nesting");
    }

    #[test]
    fn test_group_expansion_style() {
        // allow(style) should expand to all style lints
        let flags = get_all_ccflags_by_name("allow(style)");
        assert_eq!(flags.len(), 3);
        assert!(flags.contains(&CCFlags::AllowNestedIfElse));
        assert!(flags.contains(&CCFlags::AllowCamelCase));
        assert!(flags.contains(&CCFlags::AllowGenericReturn));
    }

    #[test]
    fn test_group_expansion_correctness() {
        // allow(correctness) should expand to all correctness lints
        let flags = get_all_ccflags_by_name("allow(correctness)");
        assert_eq!(flags.len(), 3);
        assert!(flags.contains(&CCFlags::AllowAbsurdCast));
        assert!(flags.contains(&CCFlags::AllowDeadCode));
        assert!(flags.contains(&CCFlags::AllowUnreachableCode));
    }

    #[test]
    fn test_group_expansion_mixed() {
        // Mix of groups and specific lints
        let flags = get_all_ccflags_by_name("allow(style, perf::needless_subshell)");
        assert_eq!(flags.len(), 4);
        // style group (3 lints)
        assert!(flags.contains(&CCFlags::AllowNestedIfElse));
        assert!(flags.contains(&CCFlags::AllowCamelCase));
        assert!(flags.contains(&CCFlags::AllowGenericReturn));
        // specific lint
        assert!(flags.contains(&CCFlags::AllowNeedlessSubshell));
    }
}

