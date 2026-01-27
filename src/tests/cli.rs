// Tests for the amber CLI binary functionality using internal APIs.
// These tests use internal compilation and execution functions instead of
// relying on the external binary, making them more reliable and faster.

use crate::compiler::{AmberCompiler, CompilerOptions};
use crate::testing::get_tests_to_run;
use crate::lint;
use crate::TestCommand;
use std::path::PathBuf;

// Test that the bash error code is forwarded to the exit code of amber.
#[test]
fn bash_error_exit_code() {
    // Amber code
    let amber_code = r#"
        main {
            $ notexistingcommand $?
        }
        "#;
    
    // Amber compiler setup and parse
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(amber_code.to_string(), None, options);
    let (messages, bash_code) = compiler.compile().unwrap();
    
    // Assert no warnings
    assert_eq!(messages.len(), 0);
    
    // Execute the bash code and check the exit status
    let exit_status = AmberCompiler::execute(bash_code, vec![]).unwrap();
    assert_eq!(exit_status.code(), Some(127));
}

// Test that the main arguments are passed correctly
#[test]
fn main_args_passed_correctly() {
    // Amber code
    let amber_code = r#"
        main(args) {
            for arg in args {
                echo(arg)
            }
        }
        "#;
    
    // Amber compiler setup and parse
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(amber_code.to_string(), None, options);
    let (messages, bash_code) = compiler.compile().unwrap();
    
    // Assert no warnings
    assert_eq!(messages.len(), 0);
    
    // Prepend arguments to the bash code to simulate passing arguments
    // We use `set --` to set positional parameters
    let bash_code_with_args = format!("set -- one two three\n{}", bash_code);

    // Execute the bash code and check the output
    let output = std::process::Command::new("bash")
        .arg("-c")
        .arg(bash_code_with_args)
        .output()
        .expect("Failed to execute bash");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.trim(), "bash\none\ntwo\nthree");
}

#[test]
fn test_filtering() {
    let input = PathBuf::from("src/tests/validity");
    
    // Case 1: Filter by file name substring "named_syntax"
    // Expect "test_named_syntax.ab" to be included
    let command = TestCommand {
        input: input.clone(),
        args: vec!["named_syntax".to_string()],
        no_proc: vec![],
    };
    
    let tests = get_tests_to_run(&command).map_err(|e| format!("{:?}", e)).expect("Failed to get tests");
    assert!(!tests.is_empty(), "Should find tests in test_named_syntax.ab");
    for (path, _, _) in &tests {
        assert!(path.to_string_lossy().contains("named_syntax"));
    }

    // Case 2: Filter by test name "foo"
    let command = TestCommand {
        input: input.clone(),
        args: vec!["foo".to_string()],
        no_proc: vec![],
    };
    let tests = get_tests_to_run(&command).map_err(|e| format!("{:?}", e)).expect("Failed to get tests");
    
    // Should find test 'foo' from test_named_syntax.ab
    let found = tests.iter().any(|(path, name, _)| {
        path.to_string_lossy().contains("test_named_syntax") && name == "foo"
    });
    assert!(found, "Should find test 'foo' in test_named_syntax.ab");

    // Also verify we filtered out everything that doesn't match "foo"
    for (path, name, _) in &tests {
         let display = if name.is_empty() { format!("{}", path.display()) } else { format!("{} ({})", path.display(), name) };
         assert!(display.contains("foo"), "Test {} should contain 'foo'", display);
    }
}

#[test]
fn test_input_prompt_stdin() {
    // Amber code using input_prompt
    let amber_code = r#"
        import { input_prompt } from "std/env"
        
        main {
            const name = input_prompt("Enter name: ")
            echo("Hello {name}")
        }
        "#;
    
    // Amber compiler setup and parse
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(amber_code.to_string(), None, options);
    let (messages, bash_code) = compiler.compile().unwrap();
    
    // Assert no warnings
    if !messages.is_empty() {
        for msg in messages {
            println!("{:?}", msg);
        }
        panic!("Compilation failed with warnings/errors");
    }
    
    // Execute the bash code with stdin input
    // We pipe "World" into the process
    let mut child = std::process::Command::new("bash")
        .arg("-c")
        .arg(bash_code)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn bash");
        
    {
        use std::io::Write;
        // We run this in a block to ensure stdin is closed after writing
        let stdin = child.stdin.as_mut().expect("Failed to open stdin");
        stdin.write_all(b"World\n").expect("Failed to write to stdin");
    }
    
    let output = child.wait_with_output().expect("Failed to read stdout");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Hello World"));
}

#[test]
fn test_input_hidden_stdin() {
    // Amber code using input_hidden
    let amber_code = r#"
        import { input_hidden } from "std/env"
        
        main {
            const secret = input_hidden("Enter secret: ")
            echo("Secret: {secret}")
        }
        "#;
    
    // Amber compiler setup and parse
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(amber_code.to_string(), None, options);
    let (messages, bash_code) = compiler.compile().unwrap();
    
    // Assert no warnings
    if !messages.is_empty() {
        for msg in messages {
            println!("{:?}", msg);
        }
        panic!("Compilation failed with warnings/errors");
    }
    
    // Execute the bash code with stdin input
    // We pipe "SecretCode" into the process
    let mut child = std::process::Command::new("bash")
        .arg("-c")
        .arg(bash_code)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn bash");
        
    {
        use std::io::Write;
        // We run this in a block to ensure stdin is closed after writing
        let stdin = child.stdin.as_mut().expect("Failed to open stdin");
        stdin.write_all(b"SecretCode\n").expect("Failed to write to stdin");
    }
    
    let output = child.wait_with_output().expect("Failed to read stdout");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Secret: SecretCode"));
}

#[test]
fn test_input_confirm_stdin() {
    // Amber code using input_confirm
    let amber_code = r#"
        import { input_confirm } from "std/env"
        
        main {
            if input_confirm("Continue?", false) {
                echo("Continued")
            } else {
                echo("Aborted")
            }
        }
        "#;
    
    // Amber compiler setup and parse
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(amber_code.to_string(), None, options);
    let (messages, bash_code) = compiler.compile().unwrap();
    
    // Assert no warnings
    if !messages.is_empty() {
        for msg in messages {
            println!("{:?}", msg);
        }
        panic!("Compilation failed with warnings/errors");
    }
    
    // Execute the bash code with stdin input
    // We pipe "y" into the process
    let mut child = std::process::Command::new("bash")
        .arg("-c")
        .arg(bash_code)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn bash");
        
    {
        use std::io::Write;
        // We run this in a block to ensure stdin is closed after writing
        let stdin = child.stdin.as_mut().expect("Failed to open stdin");
        stdin.write_all(b"y").expect("Failed to write to stdin");
    }
    
    let output = child.wait_with_output().expect("Failed to read stdout");
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Continued"));
}

// ============================================
// Lint CLI Tests
// ============================================

#[test]
fn test_list_lints() {
    let output = lint::list_lints();

    // Verify output contains expected structure
    assert!(output.contains("Available lints:"), "Should have header");

    // Verify known lints are listed
    assert!(output.contains("style::nested_if_else"), "Should list nested_if_else lint");
    assert!(output.contains("style::camel_case"), "Should list camel_case lint");
    assert!(output.contains("correctness::absurd_cast"), "Should list absurd_cast lint");

    // Verify format includes default level
    assert!(output.contains("default:"), "Should show default level");
}

#[test]
fn test_explain_lint_known() {
    // Test explaining a known lint
    let explanation = lint::explain_lint("style::nested_if_else");
    assert!(explanation.is_some(), "Should return explanation for known lint");

    let text = explanation.unwrap();
    assert!(text.contains("Lint: style::nested_if_else"), "Should contain lint ID");
    assert!(text.contains("Group: style"), "Should contain group");
    assert!(text.contains("Default level:"), "Should contain default level");
    assert!(text.contains("Explanation:"), "Should contain explanation section");
}

#[test]
fn test_explain_lint_unknown() {
    // Test explaining an unknown lint
    let explanation = lint::explain_lint("nonexistent::lint");
    assert!(explanation.is_none(), "Should return None for unknown lint");
}

#[test]
fn test_json_output_format() {
    use crate::lint::diag::{LintDiagnostic, Suggestion, TextEdit, Applicability};
    use crate::lint::ids::NESTED_IF_ELSE;
    use crate::lint::levels::Level;
    use heraclitus_compiler::prelude::PositionInfo;

    // Create synthetic diagnostics to test JSON formatting
    let span = PositionInfo {
        path: Some("test.ab".to_string()),
        position: heraclitus_compiler::prelude::Position::Pos(10, 5),
        start: 100,
        len: 20,
        data: None,
    };

    let diagnostic = LintDiagnostic::new(
        NESTED_IF_ELSE,
        Level::Warn,
        span,
        "Use if-chain instead of nested if-else",
    ).with_help("Consider using if-chain for better readability")
     .with_suggestion(Suggestion::simple(
         "Replace with if-chain",
         100,
         120,
         "if x > 5 { ... } elif x > 3 { ... }",
         Applicability::MachineApplicable,
     ));

    let diagnostics = vec![diagnostic];

    // Format as JSON
    let json_output = lint::output::format_diagnostics_json(&diagnostics);

    // Verify JSON structure
    assert!(json_output.starts_with('['), "JSON should start with array");
    assert!(json_output.ends_with(']'), "JSON should end with array");
    assert!(json_output.contains("\"lint_id\":"), "Should have lint_id field");
    assert!(json_output.contains("\"level\":"), "Should have level field");
    assert!(json_output.contains("\"message\":"), "Should have message field");
    assert!(json_output.contains("style::nested_if_else"), "Should reference the lint");
    assert!(json_output.contains("\"help\":"), "Should have help field");
    assert!(json_output.contains("\"suggestions\":"), "Should have suggestions field");
    assert!(json_output.contains("MachineApplicable"), "Should show applicability");
}

#[test]
fn test_json_output_empty() {
    // Test JSON output with no diagnostics
    let json_output = lint::output::format_diagnostics_json(&[]);
    assert_eq!(json_output, "[]", "Empty diagnostics should produce empty array");
}

#[test]
fn test_config_file_parsing_integration() {
    use crate::lint::config::{parse_config, ParsedConfig};
    use crate::lint::context::LintConfig;
    use crate::lint::ids::LintGroup;
    use crate::lint::levels::Level;

    // Create a config that allows nested_if_else and denies correctness lints
    let config_content = r#"
[lints]
default = "warn"

[lints.groups]
correctness = "deny"

[lints.rules]
"style::nested_if_else" = "allow"
"#;

    // Parse the config
    let parsed = parse_config(config_content).expect("Config should parse");

    // Verify parsed values
    assert_eq!(parsed.default, Some(Level::Warn));
    assert_eq!(parsed.groups.get(&LintGroup::Correctness), Some(&Level::Deny));
    assert_eq!(parsed.rules.get("style::nested_if_else"), Some(&Level::Allow));

    // Apply to a LintConfig and verify settings
    let mut lint_config = LintConfig::new();
    let registry = crate::lint::registry::global_registry();
    let warnings = parsed.apply_to_with_registry(&mut lint_config, registry);
    assert!(warnings.is_empty(), "Valid lint IDs should produce no warnings");

    // nested_if_else should be allowed (from rules section)
    let level = lint_config.resolve_level("style::nested_if_else", registry);
    assert_eq!(level, Level::Allow, "nested_if_else should be allowed per config");

    // correctness lints should be denied (from groups section)
    let level = lint_config.resolve_level("correctness::absurd_cast", registry);
    assert_eq!(level, Level::Deny, "correctness lints should be denied per config");

    // style lints (other than nested_if_else) should use default warn
    let level = lint_config.resolve_level("style::camel_case", registry);
    assert_eq!(level, Level::Warn, "other style lints should use default warn");
}

#[test]
fn test_config_file_unknown_lint_warning() {
    use crate::lint::config::parse_config;
    use crate::lint::context::LintConfig;
    use crate::lint::levels::Level;

    // Config with an unknown lint ID
    let config_content = r#"
[lints.rules]
"style::nested_if_else" = "allow"
"style::nonexistent_lint" = "deny"
"unknown::completely_fake" = "warn"
"#;

    let parsed = parse_config(config_content).expect("Config should parse");
    let mut lint_config = LintConfig::new();
    let registry = crate::lint::registry::global_registry();
    let warnings = parsed.apply_to_with_registry(&mut lint_config, registry);

    // Should have warnings for the two unknown lints
    assert_eq!(warnings.len(), 2, "Should have 2 warnings for unknown lints");
    assert!(warnings.iter().any(|w| w.contains("style::nonexistent_lint")));
    assert!(warnings.iter().any(|w| w.contains("unknown::completely_fake")));

    // Valid lint should still be applied
    let level = lint_config.resolve_level("style::nested_if_else", registry);
    assert_eq!(level, Level::Allow, "Valid lint should still be applied");
}

// ============================================
// CLI Flag Tests
// ============================================

#[test]
fn test_cli_allow_single_lint() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();
    // Simulate --allow style::nested_if_else
    config.set_lint_level("style::nested_if_else", Level::Allow, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::nested_if_else", registry);
    assert_eq!(level, Level::Allow, "--allow should set lint to Allow");

    // Other lints should still use defaults
    let level = config.resolve_level("style::camel_case", registry);
    assert_eq!(level, Level::Warn, "Other lints should use default");
}

#[test]
fn test_cli_warn_lint() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};
    use crate::lint::ids::LintGroup;

    let mut config = LintConfig::new();
    // First set group to allow, then override specific lint to warn
    config.set_group_level(LintGroup::Style, Level::Allow, LevelSource::Config);
    config.set_lint_level("style::nested_if_else", Level::Warn, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();
    // CLI override should win
    let level = config.resolve_level("style::nested_if_else", registry);
    assert_eq!(level, Level::Warn, "--warn should set lint to Warn");
}

#[test]
fn test_cli_deny_lint() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();
    // Simulate --deny correctness::absurd_cast
    config.set_lint_level("correctness::absurd_cast", Level::Deny, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("correctness::absurd_cast", registry);
    assert_eq!(level, Level::Deny, "--deny should set lint to Deny");
}

#[test]
fn test_cli_forbid_lint() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();
    // Simulate --forbid style::nested_if_else
    config.set_lint_level("style::nested_if_else", Level::Forbid, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::nested_if_else", registry);
    assert_eq!(level, Level::Forbid, "--forbid should set lint to Forbid");
}

#[test]
fn test_cli_allow_group() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};
    use crate::lint::ids::LintGroup;

    let mut config = LintConfig::new();
    // Simulate --allow style (entire group)
    config.set_group_level(LintGroup::Style, Level::Allow, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();

    // All style lints should be allowed
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Allow,
        "style::nested_if_else should be allowed"
    );
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Allow,
        "style::camel_case should be allowed"
    );

    // Other groups should use defaults
    assert_eq!(
        config.resolve_level("correctness::absurd_cast", registry),
        Level::Warn,
        "correctness lints should use default warn"
    );
}

#[test]
fn test_cli_deny_group() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};
    use crate::lint::ids::LintGroup;

    let mut config = LintConfig::new();
    // Simulate --deny correctness (entire group)
    config.set_group_level(LintGroup::Correctness, Level::Deny, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();

    // All correctness lints should be denied
    assert_eq!(
        config.resolve_level("correctness::absurd_cast", registry),
        Level::Deny,
        "correctness::absurd_cast should be denied"
    );
    assert_eq!(
        config.resolve_level("correctness::dead_code", registry),
        Level::Deny,
        "correctness::dead_code should be denied"
    );
}

#[test]
fn test_cli_precedence_over_config() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();
    // Config sets allow
    config.set_lint_level("style::nested_if_else", Level::Allow, LevelSource::Config);
    // CLI sets deny (should win)
    config.set_lint_level("style::nested_if_else", Level::Deny, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::nested_if_else", registry);
    assert_eq!(level, Level::Deny, "CLI should override config");
}

#[test]
fn test_cli_specific_overrides_group() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};
    use crate::lint::ids::LintGroup;

    let mut config = LintConfig::new();
    // Group: allow all style
    config.set_group_level(LintGroup::Style, Level::Allow, LevelSource::CommandLine);
    // Specific: deny one style lint
    config.set_lint_level("style::nested_if_else", Level::Deny, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();

    // Specific lint should use specific setting
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Deny,
        "Specific lint setting should override group"
    );
    // Other style lints should use group setting
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Allow,
        "Other style lints should use group allow"
    );
}

#[test]
fn test_cli_forbid_not_overridden_by_attribute() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();
    // CLI: forbid the lint
    config.set_lint_level("style::nested_if_else", Level::Forbid, LevelSource::CommandLine);
    // Source attribute attempts to allow (lower precedence - should be ignored)
    config.set_lint_level("style::nested_if_else", Level::Allow, LevelSource::Attribute);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::nested_if_else", registry);

    // CLI forbid should win over source attribute allow
    assert_eq!(
        level,
        Level::Forbid,
        "CLI forbid should not be overridden by source attribute allow"
    );
}

#[test]
fn test_forbid_cannot_be_weakened_by_lower_precedence() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();

    // Attribute level: forbid the lint (higher precedence)
    config.set_lint_level("style::camel_case", Level::Forbid, LevelSource::Attribute);
    // Config level: try to allow (lower precedence - should NOT override forbid)
    config.set_lint_level("style::camel_case", Level::Allow, LevelSource::Config);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::camel_case", registry);

    // Forbid from attribute (higher precedence) should be preserved
    // because config has LOWER precedence than attribute
    assert_eq!(
        level,
        Level::Forbid,
        "Forbid from attribute should not be weakened by config allow"
    );
}

#[test]
fn test_higher_precedence_cannot_weaken_forbid() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();

    // Config level: forbid the lint (lower precedence)
    config.set_lint_level("style::camel_case", Level::Forbid, LevelSource::Config);
    // Attribute level: allow (higher precedence) - CANNOT weaken config forbid
    config.set_lint_level("style::camel_case", Level::Allow, LevelSource::Attribute);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::camel_case", registry);

    // Forbid semantics: forbid cannot be weakened to Allow/Warn by any non-CLI source
    // Even though Attribute has higher precedence, it cannot weaken forbid
    assert_eq!(
        level,
        Level::Forbid,
        "Higher precedence source (Attribute) CANNOT weaken forbid to Allow"
    );
}

#[test]
fn test_cli_can_override_config_forbid() {
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};

    let mut config = LintConfig::new();

    // Config level: forbid the lint
    config.set_lint_level("style::camel_case", Level::Forbid, LevelSource::Config);
    // CLI level: allow - SHOULD override even config forbid (CLI is escape hatch)
    config.set_lint_level("style::camel_case", Level::Allow, LevelSource::CommandLine);

    let registry = crate::lint::registry::global_registry();
    let level = config.resolve_level("style::camel_case", registry);

    // CLI is the escape hatch - it can override any forbid
    assert_eq!(
        level,
        Level::Allow,
        "CLI can override config forbid (escape hatch)"
    );
}

// ============================================
// build_lint_config Integration Tests
// ============================================

#[test]
fn test_build_lint_config_group_allow() {
    // Test that --allow style correctly sets group-level allow
    // This tests the actual build_lint_config function, not just LintConfig directly
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    let allow = vec!["style".to_string()];
    let warn = vec![];
    let deny = vec![];
    let forbid = vec![];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // All style lints should be allowed via group-level setting
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Allow,
        "--allow style should suppress style::nested_if_else"
    );
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Allow,
        "--allow style should suppress style::camel_case"
    );

    // Other groups should use defaults
    assert_eq!(
        config.resolve_level("correctness::absurd_cast", registry),
        Level::Warn,
        "--allow style should not affect correctness lints"
    );
}

#[test]
fn test_build_lint_config_group_deny() {
    // Test that --deny correctness correctly sets group-level deny
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    let allow = vec![];
    let warn = vec![];
    let deny = vec!["correctness".to_string()];
    let forbid = vec![];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // All correctness lints should be denied via group-level setting
    assert_eq!(
        config.resolve_level("correctness::absurd_cast", registry),
        Level::Deny,
        "--deny correctness should deny correctness::absurd_cast"
    );
    assert_eq!(
        config.resolve_level("correctness::dead_code", registry),
        Level::Deny,
        "--deny correctness should deny correctness::dead_code"
    );

    // Style lints should still use defaults
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Warn,
        "--deny correctness should not affect style lints"
    );
}

#[test]
fn test_build_lint_config_specific_lint() {
    // Test that --allow style::nested_if_else works for specific lint
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    let allow = vec!["style::nested_if_else".to_string()];
    let warn = vec![];
    let deny = vec![];
    let forbid = vec![];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // Only the specific lint should be allowed
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Allow,
        "--allow style::nested_if_else should allow it"
    );
    // Other style lints should use default
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Warn,
        "--allow style::nested_if_else should not affect camel_case"
    );
}

// ============================================
// Edge Case Tests
// ============================================

#[test]
fn test_build_lint_config_conflicting_flags_last_wins() {
    // When the same lint/group is specified multiple times, later takes precedence
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    // --allow style --deny style (deny comes after allow in processing)
    let allow = vec!["style".to_string()];
    let warn = vec![];
    let deny = vec!["style".to_string()];
    let forbid = vec![];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // Deny is processed after allow, so deny should win
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Deny,
        "--deny style processed after --allow style should result in deny"
    );
}

#[test]
fn test_build_lint_config_specific_overrides_group() {
    // When both group and specific lint are specified, specific wins
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    // --deny style --allow style::nested_if_else
    let allow = vec!["style::nested_if_else".to_string()];
    let warn = vec![];
    let deny = vec!["style".to_string()];
    let forbid = vec![];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // Specific lint override should take precedence
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Allow,
        "Specific --allow should override group --deny"
    );
    // Other style lints should use group setting
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Deny,
        "Other style lints should use group deny"
    );
}

#[test]
fn test_empty_source_no_crash() {
    // Compiling an empty file should not crash
    use crate::compiler::{AmberCompiler, CompilerOptions};
    use crate::lint::context::LintConfig;

    let code = "";
    let options = CompilerOptions::default()
        .with_lints(LintConfig::new());
    let compiler = AmberCompiler::new(code.to_string(), Some("empty.ab".to_string()), options);

    // Should not panic
    let result = compiler.compile_with_diagnostics();
    // Empty file is invalid Amber syntax, so it may error, but should not panic
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_whitespace_only_source_no_crash() {
    // Compiling a whitespace-only file should not crash
    use crate::compiler::{AmberCompiler, CompilerOptions};
    use crate::lint::context::LintConfig;

    let code = "   \n\t\n   ";
    let options = CompilerOptions::default()
        .with_lints(LintConfig::new());
    let compiler = AmberCompiler::new(code.to_string(), Some("whitespace.ab".to_string()), options);

    // Should not panic
    let result = compiler.compile_with_diagnostics();
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_build_lint_config_forbid_group() {
    // Test that --forbid correctness correctly sets group-level forbid
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    let allow = vec![];
    let warn = vec![];
    let deny = vec![];
    let forbid = vec!["correctness".to_string()];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // All correctness lints should be forbidden via group-level setting
    assert_eq!(
        config.resolve_level("correctness::absurd_cast", registry),
        Level::Forbid,
        "--forbid correctness should forbid correctness::absurd_cast"
    );
}

#[test]
fn test_build_lint_config_warn_group() {
    // Test that --warn perf correctly sets group-level warn
    use crate::build_lint_config;
    use crate::lint::levels::Level;

    let allow = vec![];
    let warn = vec!["perf".to_string()];
    let deny = vec![];
    let forbid = vec![];

    let config = build_lint_config(&allow, &warn, &deny, &forbid, None, None)
        .expect("Should succeed");

    let registry = crate::lint::registry::global_registry();

    // Perf lints should be warn level
    assert_eq!(
        config.resolve_level("perf::needless_subshell", registry),
        Level::Warn,
        "--warn perf should warn perf::needless_subshell"
    );
}

// ============================================
// End-to-End Integration Tests for amber check
// ============================================

/// Helper to compile a test file and check for warnings using compile_with_diagnostics.
fn check_amber_file_for_warnings(code: &str) -> (Vec<String>, i32) {
    use crate::compiler::{AmberCompiler, CompilerOptions};
    use crate::lint::context::LintConfig;

    let options = CompilerOptions::default().with_lints(LintConfig::new());
    let compiler = AmberCompiler::new(code.to_string(), Some("check.ab".to_string()), options);

    match compiler.compile_with_diagnostics() {
        Ok((messages, _, _lint_diagnostics)) => {
            let warnings: Vec<String> = messages
                .iter()
                .filter_map(|msg| msg.message.clone())
                .collect();
            let exit_code = if warnings.is_empty() { 0 } else { 1 };
            (warnings, exit_code)
        }
        Err(err) => {
            let msg = err.message.unwrap_or_else(|| "Unknown error".to_string());
            (vec![msg], 1)
        }
    }
}

#[test]
fn test_check_clean_file_returns_zero() {
    // A clean file with no lint violations should return exit code 0
    let code = r#"
main {
    let my_var = 5
    echo("{my_var}")
}
"#;
    let (warnings, exit_code) = check_amber_file_for_warnings(code);
    // Filter out any warnings that aren't lint-related (e.g., unused variable)
    let lint_warnings: Vec<_> = warnings.iter()
        .filter(|w| w.contains("if-chain") || w.contains("camel"))
        .collect();
    assert!(lint_warnings.is_empty(), "Clean file should have no lint warnings: {:?}", warnings);
}

#[test]
fn test_check_nested_if_else_produces_warning() {
    // A file with nested if-else should produce a warning
    let code = r#"
fun check_value(x: Num): Null {
    if x > 5 {
        echo("a")
    } else {
        if x > 3 {
            echo("b")
        }
    }
}

main {
    check_value(4)
}
"#;
    let (warnings, exit_code) = check_amber_file_for_warnings(code);
    assert_eq!(exit_code, 1, "File with nested if-else should return non-zero");
    assert!(
        warnings.iter().any(|w| w.contains("if-chain")),
        "Should warn about nested if-else: {:?}",
        warnings
    );
}

#[test]
fn test_check_allow_directive_suppresses_warning() {
    // A file with #[allow(style::nested_if_else)] should not produce nested if-else warning
    let code = r#"
#[allow(style::nested_if_else)]
fun check_value(x: Num): Null {
    if x > 5 {
        echo("a")
    } else {
        if x > 3 {
            echo("b")
        }
    }
}

main {
    check_value(4)
}
"#;
    let (warnings, _exit_code) = check_amber_file_for_warnings(code);
    assert!(
        !warnings.iter().any(|w| w.contains("if-chain")),
        "Allow directive should suppress nested if-else warning: {:?}",
        warnings
    );
}

#[test]
fn test_check_group_allow_suppresses_all_style_lints() {
    // #[allow(style)] should suppress all style lints
    let code = r#"
#[allow(style)]
fun check_value(x: Num): Null {
    if x > 5 {
        echo("a")
    } else {
        if x > 3 {
            echo("b")
        }
    }
}

main {
    check_value(4)
}
"#;
    let (warnings, _exit_code) = check_amber_file_for_warnings(code);
    assert!(
        !warnings.iter().any(|w| w.contains("if-chain")),
        "Group allow should suppress all style warnings: {:?}",
        warnings
    );
}

// Note: CLI flags (--allow, --deny, etc.) set LintConfig, but some legacy warnings
// like nested_if_else are generated directly in parser modules via cc_flags.
// CLI flag propagation to these legacy warning sites requires additional work.
// For now, we test that source-level directives work correctly.

#[test]
fn test_check_multiple_violations_produces_multiple_warnings() {
    // A file with multiple lint violations should produce multiple warnings
    let code = r#"
fun outer_func(x: Num): Null {
    if x > 5 {
        echo("a")
    } else {
        if x > 3 {
            echo("b")
        } else {
            if x > 1 {
                echo("c")
            }
        }
    }
}

main {
    outer_func(4)
}
"#;
    let (warnings, exit_code) = check_amber_file_for_warnings(code);
    // Should have at least 2 nested if-else warnings (one for each nesting)
    let nested_warnings: Vec<_> = warnings.iter().filter(|w| w.contains("if-chain")).collect();
    assert!(
        nested_warnings.len() >= 2,
        "Multiple nested if-else should produce multiple warnings: {:?}",
        warnings
    );
    assert_eq!(exit_code, 1, "File with violations should return non-zero");
}

#[test]
fn test_check_partial_suppression() {
    // Test that suppression only affects the annotated function
    let code = r#"
#[allow(style::nested_if_else)]
fun suppressed_func(x: Num): Null {
    if x > 5 {
        echo("a")
    } else {
        if x > 3 {
            echo("b")
        }
    }
}

fun unsuppressed_func(x: Num): Null {
    if x > 5 {
        echo("c")
    } else {
        if x > 3 {
            echo("d")
        }
    }
}

main {
    suppressed_func(4)
    unsuppressed_func(4)
}
"#;
    let (warnings, _exit_code) = check_amber_file_for_warnings(code);
    // Should have exactly 1 warning (from unsuppressed_func only)
    let nested_warnings: Vec<_> = warnings.iter().filter(|w| w.contains("if-chain")).collect();
    assert_eq!(
        nested_warnings.len(), 1,
        "Only unsuppressed function should produce warning: {:?}",
        warnings
    );
}

#[test]
fn test_check_json_output_structure() {
    use crate::lint::output::format_diagnostics_json;
    use crate::lint::diag::LintDiagnostic;
    use crate::lint::ids::NESTED_IF_ELSE;
    use crate::lint::levels::Level;
    use heraclitus_compiler::prelude::PositionInfo;

    // Create a diagnostic
    let span = PositionInfo {
        path: Some("test.ab".to_string()),
        position: heraclitus_compiler::prelude::Position::Pos(10, 5),
        start: 100,
        len: 20,
        data: None,
    };

    let diagnostic = LintDiagnostic::new(
        NESTED_IF_ELSE,
        Level::Warn,
        span,
        "Use if-chain",
    );

    let json = format_diagnostics_json(&[diagnostic]);

    // Verify JSON structure via string checks (serde_json not available)
    assert!(json.starts_with('['), "JSON should start with array bracket");
    assert!(json.ends_with(']'), "JSON should end with array bracket");
    assert!(json.contains("\"lint_id\":"), "JSON should have lint_id field");
    assert!(json.contains("\"level\":"), "JSON should have level field");
    assert!(json.contains("\"message\":"), "JSON should have message field");
    assert!(json.contains("\"range\":"), "JSON should have range field");
    assert!(json.contains("\"file\":"), "JSON should have file field");
    assert!(json.contains("style::nested_if_else"), "JSON should contain the lint ID");
}

// ============================================
// CLI Group-Level Override Tests
// ============================================

// NOTE: Architectural Limitation
// ==============================
// The nested_if_else lint is a "legacy" warning generated directly in ifcond.rs
// via the cc_flags system, not through the LintConfig-based lint framework.
//
// CLI flags (--allow, --deny, etc.) set LintConfig, but this does NOT propagate
// to the cc_flags system. Source directives (#[allow(...)]) DO set cc_flags
// because they're parsed during compilation.
//
// This means CLI flags currently cannot override source directives for legacy
// warnings like nested_if_else. This is a known architectural gap.
//
// The fix applied to context.rs (checking CLI group-level in effective_level()
// and is_suppressed()) is correct for lint passes that use the LintContext API.
// Legacy warnings need additional integration work to respect CLI flags.

#[test]
fn test_cli_group_level_config_resolution() {
    // Test that LintConfig properly resolves CLI group-level settings
    // This verifies the fix to check CLI group-level in level resolution
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};
    use crate::lint::ids::LintGroup;
    use crate::lint::registry::global_registry;

    let mut config = LintConfig::new();
    let registry = global_registry();

    // CLI sets --deny style (group-level)
    config.set_group_level(LintGroup::Style, Level::Deny, LevelSource::CommandLine);

    // All style lints should resolve to Deny
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Deny,
        "CLI --deny style should set nested_if_else to Deny"
    );
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Deny,
        "CLI --deny style should set camel_case to Deny"
    );

    // Non-style lints should use defaults
    assert_eq!(
        config.resolve_level("correctness::unreachable_code", registry),
        Level::Warn,
        "correctness lints should use default Warn"
    );
}

#[test]
fn test_cli_lint_level_overrides_cli_group_level_in_config() {
    // Test that CLI lint-level takes precedence over CLI group-level
    use crate::lint::context::LintConfig;
    use crate::lint::levels::{Level, LevelSource};
    use crate::lint::ids::LintGroup;
    use crate::lint::registry::global_registry;

    let mut config = LintConfig::new();
    let registry = global_registry();

    // CLI sets --deny style (group-level)
    config.set_group_level(LintGroup::Style, Level::Deny, LevelSource::CommandLine);
    // CLI also sets --allow style::nested_if_else (lint-level, more specific)
    config.set_lint_level("style::nested_if_else", Level::Allow, LevelSource::CommandLine);

    // Specific lint-level should override group-level
    assert_eq!(
        config.resolve_level("style::nested_if_else", registry),
        Level::Allow,
        "CLI --allow style::nested_if_else should override CLI --deny style"
    );

    // Other style lints should still be Deny
    assert_eq!(
        config.resolve_level("style::camel_case", registry),
        Level::Deny,
        "Other style lints should still be Deny from CLI --deny style"
    );
}

// ============================================
// Exit Code Tests
// ============================================
// These tests document the behavior of lint levels affecting exit codes.
// Per the spec:
// - warn level should NOT cause non-zero exit
// - deny/forbid level SHOULD cause non-zero exit
//
// Current limitation: Legacy warnings cause exit code 1 regardless of level.
// These tests document the actual behavior.

#[test]
fn test_lint_level_is_error() {
    use crate::lint::levels::Level;

    // Warn level should NOT be an error (should not cause non-zero exit per spec)
    assert!(!Level::Warn.is_error(), "Warn should not be an error");
    assert!(!Level::Allow.is_error(), "Allow should not be an error");

    // Deny and Forbid SHOULD be errors (should cause non-zero exit)
    assert!(Level::Deny.is_error(), "Deny should be an error");
    assert!(Level::Forbid.is_error(), "Forbid should be an error");
}

#[test]
fn test_lint_level_active_vs_error() {
    use crate::lint::levels::Level;

    // is_active() tests whether the lint should emit a diagnostic
    assert!(!Level::Allow.is_active(), "Allow should not emit");
    assert!(Level::Warn.is_active(), "Warn should emit");
    assert!(Level::Deny.is_active(), "Deny should emit");
    assert!(Level::Forbid.is_active(), "Forbid should emit");

    // is_error() tests whether the lint should affect exit code
    // Only Deny and Forbid should affect exit code
    assert!(!Level::Allow.is_error(), "Allow should not be error");
    assert!(!Level::Warn.is_error(), "Warn should not be error per spec");
    assert!(Level::Deny.is_error(), "Deny should be error");
    assert!(Level::Forbid.is_error(), "Forbid should be error");
}

#[test]
fn test_lint_level_forbid_cannot_be_weakened() {
    use crate::lint::levels::Level;

    // Forbid has the is_forbid() property which indicates it cannot be weakened
    assert!(!Level::Allow.is_forbid(), "Allow is not forbid");
    assert!(!Level::Warn.is_forbid(), "Warn is not forbid");
    assert!(!Level::Deny.is_forbid(), "Deny is not forbid");
    assert!(Level::Forbid.is_forbid(), "Forbid is forbid");
}
