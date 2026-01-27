#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum CCFlags {
    AllowNestedIfElse,
    AllowAbsurdCast,
    AllowCamelCase,
    AllowDeadCode,
    UndefinedFlag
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

/// Returns all CCFlags from a canonical directive (supports multiple targets).
pub fn get_all_ccflags_by_name(flag: &str) -> Vec<CCFlags> {
    // First check for legacy format
    match flag {
        "allow_nested_if_else" => return vec![CCFlags::AllowNestedIfElse],
        "allow_camel_case" => return vec![CCFlags::AllowCamelCase],
        "allow_absurd_cast" => return vec![CCFlags::AllowAbsurdCast],
        "allow_dead_code" => return vec![CCFlags::AllowDeadCode],
        _ => {}
    }

    // Check for canonical format with multiple targets
    if let Some(lint_ids) = parse_canonical_directive(flag) {
        return lint_ids
            .iter()
            .map(|id| lint_id_to_ccflag(id.trim()))
            .filter(|f| *f != CCFlags::UndefinedFlag)
            .collect();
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

/// Maps a lint ID to the corresponding CCFlag (for allow directives).
fn lint_id_to_ccflag(lint_id: &str) -> CCFlags {
    match lint_id {
        // Style lints
        "style::nested_if_else" => CCFlags::AllowNestedIfElse,
        "style::camel_case" => CCFlags::AllowCamelCase,
        // Correctness lints
        "correctness::absurd_cast" => CCFlags::AllowAbsurdCast,
        "correctness::dead_code" => CCFlags::AllowDeadCode,
        // Group-level allows (apply to all lints in group)
        "style" => CCFlags::AllowNestedIfElse, // For now, just suppress nested_if_else
        _ => CCFlags::UndefinedFlag,
    }
}

#[allow(dead_code)]
pub fn get_ccflag_name(flag: CCFlags) -> &'static str {
    match flag {
        CCFlags::AllowNestedIfElse => "allow_nested_if_else",
        CCFlags::AllowAbsurdCast => "allow_absurd_cast",
        CCFlags::AllowCamelCase => "allow_camel_case",
        CCFlags::AllowDeadCode => "allow_dead_code",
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
}

