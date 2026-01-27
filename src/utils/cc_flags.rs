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
    if let Some(lint_id) = parse_canonical_directive(flag) {
        return lint_id_to_ccflag(&lint_id);
    }

    CCFlags::UndefinedFlag
}

/// Parses a canonical directive like "allow(style::nested_if_else)" or "deny(correctness)"
/// Returns the lint ID or group name if successfully parsed.
fn parse_canonical_directive(attr: &str) -> Option<String> {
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
        Some(rest.to_string())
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
    fn test_unknown_lint() {
        assert_eq!(get_ccflag_by_name("allow(unknown::lint)"), CCFlags::UndefinedFlag);
        assert_eq!(get_ccflag_by_name("unknown_flag"), CCFlags::UndefinedFlag);
    }
}

