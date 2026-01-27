// Linter Framework Tests
// Following TDD approach: write tests first, then implement to pass them.

#[cfg(test)]
mod ids_tests {
    use crate::lint::ids::{LintId, LintGroupId};

    #[test]
    fn lint_id_from_str() {
        let id = LintId::new("style::nested_if_else");
        assert_eq!(id.as_str(), "style::nested_if_else");
    }

    #[test]
    fn lint_id_category() {
        let id = LintId::new("style::nested_if_else");
        assert_eq!(id.category(), "style");
    }

    #[test]
    fn lint_id_name() {
        let id = LintId::new("style::nested_if_else");
        assert_eq!(id.name(), "nested_if_else");
    }

    #[test]
    fn lint_id_equality() {
        let id1 = LintId::new("style::nested_if_else");
        let id2 = LintId::new("style::nested_if_else");
        let id3 = LintId::new("correctness::absurd_cast");
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn lint_id_display() {
        let id = LintId::new("style::nested_if_else");
        assert_eq!(format!("{}", id), "style::nested_if_else");
    }

    #[test]
    fn lint_group_id_from_str() {
        assert_eq!(LintGroupId::from_str("style"), Some(LintGroupId::Style));
        assert_eq!(LintGroupId::from_str("correctness"), Some(LintGroupId::Correctness));
        assert_eq!(LintGroupId::from_str("complexity"), Some(LintGroupId::Complexity));
        assert_eq!(LintGroupId::from_str("perf"), Some(LintGroupId::Perf));
        assert_eq!(LintGroupId::from_str("bash"), Some(LintGroupId::Bash));
        assert_eq!(LintGroupId::from_str("security"), Some(LintGroupId::Security));
        assert_eq!(LintGroupId::from_str("pedantic"), Some(LintGroupId::Pedantic));
        assert_eq!(LintGroupId::from_str("nursery"), Some(LintGroupId::Nursery));
        assert_eq!(LintGroupId::from_str("unknown"), None);
    }

    #[test]
    fn lint_group_id_as_str() {
        assert_eq!(LintGroupId::Style.as_str(), "style");
        assert_eq!(LintGroupId::Correctness.as_str(), "correctness");
        assert_eq!(LintGroupId::Complexity.as_str(), "complexity");
        assert_eq!(LintGroupId::Perf.as_str(), "perf");
        assert_eq!(LintGroupId::Bash.as_str(), "bash");
        assert_eq!(LintGroupId::Security.as_str(), "security");
        assert_eq!(LintGroupId::Pedantic.as_str(), "pedantic");
        assert_eq!(LintGroupId::Nursery.as_str(), "nursery");
    }

    #[test]
    fn lint_id_belongs_to_group() {
        let style_lint = LintId::new("style::nested_if_else");
        let correctness_lint = LintId::new("correctness::absurd_cast");

        assert!(style_lint.belongs_to_group(LintGroupId::Style));
        assert!(!style_lint.belongs_to_group(LintGroupId::Correctness));
        assert!(correctness_lint.belongs_to_group(LintGroupId::Correctness));
    }
}

#[cfg(test)]
mod levels_tests {
    use crate::lint::levels::Level;

    #[test]
    fn level_ordering() {
        // Forbid > Deny > Warn > Allow
        assert!(Level::Forbid > Level::Deny);
        assert!(Level::Deny > Level::Warn);
        assert!(Level::Warn > Level::Allow);
    }

    #[test]
    fn level_from_str() {
        assert_eq!(Level::from_str("allow"), Some(Level::Allow));
        assert_eq!(Level::from_str("warn"), Some(Level::Warn));
        assert_eq!(Level::from_str("deny"), Some(Level::Deny));
        assert_eq!(Level::from_str("forbid"), Some(Level::Forbid));
        assert_eq!(Level::from_str("unknown"), None);
    }

    #[test]
    fn level_as_str() {
        assert_eq!(Level::Allow.as_str(), "allow");
        assert_eq!(Level::Warn.as_str(), "warn");
        assert_eq!(Level::Deny.as_str(), "deny");
        assert_eq!(Level::Forbid.as_str(), "forbid");
    }

    #[test]
    fn level_is_error() {
        assert!(!Level::Allow.is_error());
        assert!(!Level::Warn.is_error());
        assert!(Level::Deny.is_error());
        assert!(Level::Forbid.is_error());
    }

    #[test]
    fn level_display() {
        assert_eq!(format!("{}", Level::Allow), "allow");
        assert_eq!(format!("{}", Level::Warn), "warn");
        assert_eq!(format!("{}", Level::Deny), "deny");
        assert_eq!(format!("{}", Level::Forbid), "forbid");
    }
}

#[cfg(test)]
mod registry_tests {
    use crate::lint::ids::{LintId, LintGroupId};
    use crate::lint::levels::Level;
    use crate::lint::registry::{LintDefinition, LintRegistry};

    #[test]
    fn lint_definition_creation() {
        let def = LintDefinition::new(
            LintId::new("style::nested_if_else"),
            LintGroupId::Style,
            Level::Warn,
            "Nested if-else can be simplified",
            "Use if-chain instead of nested if-else statements for better readability.",
            true,
        );

        assert_eq!(def.id.as_str(), "style::nested_if_else");
        assert_eq!(def.group, LintGroupId::Style);
        assert_eq!(def.default_level, Level::Warn);
        assert!(def.has_fix);
    }

    #[test]
    fn registry_register_lint() {
        let mut registry = LintRegistry::new();
        let def = LintDefinition::new(
            LintId::new("style::nested_if_else"),
            LintGroupId::Style,
            Level::Warn,
            "Nested if-else can be simplified",
            "Use if-chain instead.",
            true,
        );

        registry.register(def);

        assert!(registry.get(&LintId::new("style::nested_if_else")).is_some());
    }

    #[test]
    fn registry_get_by_group() {
        let mut registry = LintRegistry::new();

        registry.register(LintDefinition::new(
            LintId::new("style::nested_if_else"),
            LintGroupId::Style,
            Level::Warn,
            "summary1",
            "explanation1",
            false,
        ));
        registry.register(LintDefinition::new(
            LintId::new("style::generic_return"),
            LintGroupId::Style,
            Level::Warn,
            "summary2",
            "explanation2",
            false,
        ));
        registry.register(LintDefinition::new(
            LintId::new("correctness::absurd_cast"),
            LintGroupId::Correctness,
            Level::Warn,
            "summary3",
            "explanation3",
            false,
        ));

        let style_lints = registry.get_by_group(LintGroupId::Style);
        assert_eq!(style_lints.len(), 2);

        let correctness_lints = registry.get_by_group(LintGroupId::Correctness);
        assert_eq!(correctness_lints.len(), 1);
    }

    #[test]
    fn registry_list_all() {
        let mut registry = LintRegistry::new();

        registry.register(LintDefinition::new(
            LintId::new("style::nested_if_else"),
            LintGroupId::Style,
            Level::Warn,
            "summary1",
            "explanation1",
            false,
        ));
        registry.register(LintDefinition::new(
            LintId::new("correctness::absurd_cast"),
            LintGroupId::Correctness,
            Level::Warn,
            "summary2",
            "explanation2",
            false,
        ));

        let all_lints = registry.list_all();
        assert_eq!(all_lints.len(), 2);
    }
}

#[cfg(test)]
mod diag_tests {
    use crate::lint::ids::LintId;
    use crate::lint::levels::Level;
    use crate::lint::diag::{LintDiagnostic, Suggestion, Applicability, TextEdit, Span};

    #[test]
    fn lint_diagnostic_creation() {
        let diag = LintDiagnostic::new(
            LintId::new("style::nested_if_else"),
            Level::Warn,
            Span::new(10, 50),
            "Nested if-else can be simplified".to_string(),
        );

        assert_eq!(diag.id.as_str(), "style::nested_if_else");
        assert_eq!(diag.level, Level::Warn);
        assert_eq!(diag.message, "Nested if-else can be simplified");
    }

    #[test]
    fn lint_diagnostic_with_help() {
        let diag = LintDiagnostic::new(
            LintId::new("style::nested_if_else"),
            Level::Warn,
            Span::new(10, 50),
            "Nested if-else can be simplified".to_string(),
        ).with_help("Use if-chain instead".to_string());

        assert_eq!(diag.help, Some("Use if-chain instead".to_string()));
    }

    #[test]
    fn lint_diagnostic_with_suggestion() {
        let suggestion = Suggestion {
            message: "Replace with if-chain".to_string(),
            edits: vec![TextEdit {
                span: Span::new(10, 50),
                replacement: "if condition1 { ... } else if condition2 { ... }".to_string(),
            }],
            applicability: Applicability::MachineApplicable,
        };

        let diag = LintDiagnostic::new(
            LintId::new("style::nested_if_else"),
            Level::Warn,
            Span::new(10, 50),
            "Nested if-else can be simplified".to_string(),
        ).with_suggestion(suggestion);

        assert_eq!(diag.suggestions.len(), 1);
        assert_eq!(diag.suggestions[0].applicability, Applicability::MachineApplicable);
    }

    #[test]
    fn applicability_is_machine_applicable() {
        assert!(Applicability::MachineApplicable.is_machine_applicable());
        assert!(!Applicability::MaybeIncorrect.is_machine_applicable());
        assert!(!Applicability::HasPlaceholders.is_machine_applicable());
    }
}

#[cfg(test)]
mod suppression_tests {
    use crate::lint::ids::{LintId, LintGroupId};
    use crate::lint::levels::Level;
    use crate::lint::suppression::{Directive, DirectiveKind, LintTarget, SuppressionMap};

    #[test]
    fn directive_parsing_lint_id() {
        let directive = Directive::parse("allow(style::nested_if_else)");
        assert!(directive.is_some());
        let directive = directive.unwrap();
        assert_eq!(directive.kind, DirectiveKind::Allow);
        assert_eq!(directive.target, LintTarget::Lint(LintId::new("style::nested_if_else")));
    }

    #[test]
    fn directive_parsing_group() {
        let directive = Directive::parse("deny(correctness)");
        assert!(directive.is_some());
        let directive = directive.unwrap();
        assert_eq!(directive.kind, DirectiveKind::Deny);
        assert_eq!(directive.target, LintTarget::Group(LintGroupId::Correctness));
    }

    #[test]
    fn directive_parsing_all_kinds() {
        assert!(Directive::parse("allow(style::test)").is_some());
        assert!(Directive::parse("warn(style::test)").is_some());
        assert!(Directive::parse("deny(style::test)").is_some());
        assert!(Directive::parse("forbid(style::test)").is_some());
    }

    #[test]
    fn backward_compat_allow_nested_if_else() {
        // Test that old-style flags map to new lint IDs
        let directive = Directive::from_legacy_flag("allow_nested_if_else");
        assert!(directive.is_some());
        let directive = directive.unwrap();
        assert_eq!(directive.kind, DirectiveKind::Allow);
        assert_eq!(directive.target, LintTarget::Lint(LintId::new("style::nested_if_else")));
    }

    #[test]
    fn backward_compat_allow_absurd_cast() {
        let directive = Directive::from_legacy_flag("allow_absurd_cast");
        assert!(directive.is_some());
        let directive = directive.unwrap();
        assert_eq!(directive.kind, DirectiveKind::Allow);
        assert_eq!(directive.target, LintTarget::Lint(LintId::new("correctness::absurd_cast")));
    }

    #[test]
    fn backward_compat_allow_dead_code() {
        let directive = Directive::from_legacy_flag("allow_dead_code");
        assert!(directive.is_some());
        let directive = directive.unwrap();
        assert_eq!(directive.kind, DirectiveKind::Allow);
        assert_eq!(directive.target, LintTarget::Lint(LintId::new("correctness::dead_code")));
    }

    #[test]
    fn suppression_map_resolve_level() {
        let mut map = SuppressionMap::new();
        let lint_id = LintId::new("style::nested_if_else");

        // Default level should be Warn
        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Warn);

        // Add a directive to allow this lint
        map.add_directive(Directive {
            kind: DirectiveKind::Allow,
            target: LintTarget::Lint(lint_id.clone()),
        });

        // Now it should be Allow
        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Allow);
    }

    #[test]
    fn suppression_map_forbid_cannot_be_overridden() {
        let mut map = SuppressionMap::new();
        let lint_id = LintId::new("style::nested_if_else");

        // First forbid the lint
        map.add_directive(Directive {
            kind: DirectiveKind::Forbid,
            target: LintTarget::Lint(lint_id.clone()),
        });

        // Then try to allow it (should not work)
        map.add_directive(Directive {
            kind: DirectiveKind::Allow,
            target: LintTarget::Lint(lint_id.clone()),
        });

        // Should still be Forbid
        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Forbid);
    }

    #[test]
    fn suppression_map_group_directive() {
        let mut map = SuppressionMap::new();
        let lint_id = LintId::new("style::nested_if_else");

        // Add a directive for the whole style group
        map.add_directive(Directive {
            kind: DirectiveKind::Deny,
            target: LintTarget::Group(LintGroupId::Style),
        });

        // Lint in style group should be Deny
        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Deny);
    }
}

#[cfg(test)]
mod context_tests {
    use crate::lint::context::LintContext;
    use crate::lint::ids::LintId;
    use crate::lint::levels::Level;
    use crate::lint::diag::{LintDiagnostic, Span};

    #[test]
    fn context_emit_diagnostic() {
        let mut ctx = LintContext::new("test.ab", "let x = 1");

        let diag = LintDiagnostic::new(
            LintId::new("style::test"),
            Level::Warn,
            Span::new(0, 9),
            "Test message".to_string(),
        );

        ctx.emit(diag);

        assert_eq!(ctx.diagnostics().len(), 1);
    }

    #[test]
    fn context_lint_is_allowed() {
        let mut ctx = LintContext::new("test.ab", "let x = 1");
        let lint_id = LintId::new("style::test");

        // By default, lint is not suppressed
        assert!(!ctx.is_lint_allowed(&lint_id));

        // Add suppression
        ctx.suppress_lint(lint_id.clone());

        // Now it should be allowed (suppressed)
        assert!(ctx.is_lint_allowed(&lint_id));
    }

    #[test]
    fn context_source_access() {
        let ctx = LintContext::new("test.ab", "let x = 1\nlet y = 2");

        assert_eq!(ctx.source(), "let x = 1\nlet y = 2");
        assert_eq!(ctx.file_path(), "test.ab");
    }
}

#[cfg(test)]
mod passes_tests {
    use crate::lint::passes::{EarlyLintPass, LateLintPass, LintPassRunner, LintStage};
    use crate::lint::ids::LintId;
    use crate::lint::context::LintContext;
    use crate::lint::levels::Level;
    use crate::lint::diag::{LintDiagnostic, Span};

    // A simple test pass that always emits a warning
    struct TestEarlyPass;

    impl EarlyLintPass for TestEarlyPass {
        fn name(&self) -> &'static str {
            "test_early_pass"
        }

        fn lint_ids(&self) -> &'static [LintId] {
            static IDS: [LintId; 1] = [LintId::new_const("style::test_early")];
            &IDS
        }

        fn check_source(&mut self, ctx: &mut LintContext) {
            if ctx.source().contains("test_trigger") {
                ctx.emit(LintDiagnostic::new(
                    LintId::new("style::test_early"),
                    Level::Warn,
                    Span::new(0, 12),
                    "Test early lint triggered".to_string(),
                ));
            }
        }
    }

    #[test]
    fn early_pass_triggers_on_pattern() {
        let mut runner = LintPassRunner::new();
        runner.register_early_pass(Box::new(TestEarlyPass));

        let mut ctx = LintContext::new("test.ab", "test_trigger");
        runner.run_early_passes(&mut ctx);

        assert_eq!(ctx.diagnostics().len(), 1);
        assert_eq!(ctx.diagnostics()[0].message, "Test early lint triggered");
    }

    #[test]
    fn early_pass_does_not_trigger_when_suppressed() {
        let mut runner = LintPassRunner::new();
        runner.register_early_pass(Box::new(TestEarlyPass));

        let mut ctx = LintContext::new("test.ab", "test_trigger");
        ctx.suppress_lint(LintId::new("style::test_early"));

        runner.run_early_passes(&mut ctx);

        // Should be suppressed
        assert_eq!(ctx.diagnostics().len(), 0);
    }

    #[test]
    fn lint_stage_ordering() {
        assert!(LintStage::Early < LintStage::Late);
        assert!(LintStage::Late < LintStage::Bash);
    }
}

// ============================================================================
// UI Tests - Integration tests for lint behavior
// ============================================================================

#[cfg(test)]
mod ui_tests {
    use crate::lint::context::LintContext;
    use crate::lint::diag::{LintDiagnostic, Span};
    use crate::lint::ids::{LintId, LintGroupId};
    use crate::lint::levels::Level;
    use crate::lint::registry::LintRegistry;
    use crate::lint::suppression::{Directive, DirectiveKind, LintTarget, SuppressionMap, parse_directive_multi};

    #[test]
    fn registry_contains_builtin_lints() {
        let registry = LintRegistry::with_builtin_lints();

        // Check for seed lints
        assert!(registry.get(&LintId::new("style::nested_if_else")).is_some());
        assert!(registry.get(&LintId::new("correctness::absurd_cast")).is_some());
        assert!(registry.get(&LintId::new("correctness::dead_code")).is_some());
        assert!(registry.get(&LintId::new("style::unused_variable")).is_some());
        assert!(registry.get(&LintId::new("style::prefer_const")).is_some());
        assert!(registry.get(&LintId::new("style::camel_case")).is_some());
    }

    #[test]
    fn scoped_suppression_works() {
        let mut ctx = LintContext::new("test.ab", "let x = 1");
        let lint_id = LintId::new("style::nested_if_else");

        assert!(!ctx.is_lint_allowed(&lint_id));
        ctx.suppress_lint(lint_id.clone());
        assert!(ctx.is_lint_allowed(&lint_id));
    }

    #[test]
    fn diagnostic_emission() {
        let mut ctx = LintContext::new("test.ab", "if x { } else { if y { } }");

        let diag = LintDiagnostic::new(
            LintId::new("style::nested_if_else"),
            Level::Warn,
            Span::new(16, 26),
            "Nested if-else can be simplified".to_string(),
        )
        .with_help("Use 'else if' instead".to_string());

        ctx.emit(diag);

        assert_eq!(ctx.diagnostics().len(), 1);
        let emitted = &ctx.diagnostics()[0];
        assert_eq!(emitted.id.as_str(), "style::nested_if_else");
        assert_eq!(emitted.level, Level::Warn);
        assert!(emitted.help.is_some());
    }

    #[test]
    fn suppressed_lint_no_emission() {
        let mut ctx = LintContext::new("test.ab", "if x { } else { if y { } }");
        let lint_id = LintId::new("style::nested_if_else");

        ctx.suppress_lint(lint_id.clone());

        let diag = LintDiagnostic::new(
            lint_id,
            Level::Warn,
            Span::new(16, 26),
            "Nested if-else can be simplified".to_string(),
        );

        ctx.emit(diag);
        assert_eq!(ctx.diagnostics().len(), 0);
    }

    #[test]
    fn legacy_flag_mapping() {
        let directive = Directive::from_legacy_flag("allow_nested_if_else").unwrap();
        assert_eq!(directive.kind, DirectiveKind::Allow);

        if let LintTarget::Lint(id) = directive.target {
            assert_eq!(id.as_str(), "style::nested_if_else");
        } else {
            panic!("Expected LintTarget::Lint");
        }
    }

    #[test]
    fn group_suppression() {
        let mut map = SuppressionMap::new();
        let lint_id = LintId::new("style::nested_if_else");

        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Warn);

        map.add_directive(Directive::new(
            DirectiveKind::Allow,
            LintTarget::Group(LintGroupId::Style),
        ));

        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Allow);

        let correctness_lint = LintId::new("correctness::absurd_cast");
        assert_eq!(map.resolve_level(&correctness_lint, Level::Warn), Level::Warn);
    }

    #[test]
    fn forbid_cannot_be_overridden() {
        let mut map = SuppressionMap::new();
        let lint_id = LintId::new("style::nested_if_else");

        map.add_directive(Directive::new(
            DirectiveKind::Forbid,
            LintTarget::Lint(lint_id.clone()),
        ));

        map.add_directive(Directive::new(
            DirectiveKind::Allow,
            LintTarget::Lint(lint_id.clone()),
        ));

        assert_eq!(map.resolve_level(&lint_id, Level::Warn), Level::Forbid);
    }

    #[test]
    fn lint_definition_metadata() {
        let registry = LintRegistry::with_builtin_lints();

        let nested_if_lint = registry.get(&LintId::new("style::nested_if_else")).unwrap();
        assert_eq!(nested_if_lint.group, LintGroupId::Style);
        assert_eq!(nested_if_lint.default_level, Level::Warn);
        assert!(nested_if_lint.has_fix);
        assert!(!nested_if_lint.summary.is_empty());
        assert!(!nested_if_lint.explanation.is_empty());

        let absurd_cast_lint = registry.get(&LintId::new("correctness::absurd_cast")).unwrap();
        assert_eq!(absurd_cast_lint.group, LintGroupId::Correctness);
        assert!(!absurd_cast_lint.has_fix);
    }

    #[test]
    fn directive_parsing_multiple_targets() {
        let directives = parse_directive_multi("allow(style::nested_if_else, style::camel_case)");
        assert_eq!(directives.len(), 2);

        for dir in &directives {
            assert_eq!(dir.kind, DirectiveKind::Allow);
        }
    }

    #[test]
    fn json_diagnostic_format() {
        let diag = LintDiagnostic::new(
            LintId::new("style::nested_if_else"),
            Level::Warn,
            Span::new(10, 20),
            "Test message".to_string(),
        )
        .with_help("Test help".to_string());

        let source = "let x = 1\nif foo {\n} else {\n  if bar { }\n}";
        let json = diag.to_json("test.ab", source);

        assert_eq!(json.lint_id, "style::nested_if_else");
        assert_eq!(json.level, "warn");
        assert_eq!(json.message, "Test message");
        assert_eq!(json.help, Some("Test help".to_string()));
        assert_eq!(json.file, "test.ab");
    }
}
