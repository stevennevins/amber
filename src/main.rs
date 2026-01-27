mod compiler;
mod docs;
mod modules;
mod rules;
mod stdlib;
mod translate;
mod utils;
mod optimizer;
mod lint;

mod testing;

pub mod built_info {
    include!(concat!(env!("OUT_DIR"), "/built.rs"));
}

#[cfg(test)]
pub mod tests;

use crate::compiler::{AmberCompiler, CompilerOptions};
use clap::{Args, CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use colored::Colorize;
use heraclitus_compiler::prelude::*;
use std::error::Error;
use std::io::{prelude::*, stdin};
use std::path::PathBuf;
use std::process::Command;
use std::{fs, io};
use lint::config::find_and_load_config;
use lint::context::LintConfig;
use lint::ids::LintGroup;
use lint::levels::{Level, LevelSource};
use lint::fix::apply_fixes;
use lint::output::format_diagnostics_json;
use std::collections::HashMap;

fn get_version() -> &'static str {
    built_info::GIT_VERSION.unwrap_or(built_info::PKG_VERSION)
}

#[derive(Parser, Clone, Debug)]
#[command(version(get_version()), arg_required_else_help(true))]
struct Cli {
    #[command(subcommand)]
    command: Option<CommandKind>,

    /// Input filename ('-' to read from stdin)
    input: Option<PathBuf>,

    /// Arguments passed to Amber script
    #[arg(trailing_var_arg = true)]
    args: Vec<String>,

    /// Disable a postprocessor
    /// Available postprocessors: 'bshchk'
    /// To select multiple, pass multiple times with different values
    /// Argument also supports a wildcard match, like "*" or "b*chk"
    #[arg(long, verbatim_doc_comment)]
    no_proc: Vec<String>,
}

#[derive(Subcommand, Clone, Debug)]
enum CommandKind {
    /// Execute Amber code fragment
    Eval(EvalCommand),
    /// Execute Amber script
    Run(RunCommand),
    /// Check Amber script for errors and run lints
    Check(CheckCommand),
    /// Compile Amber script to Bash
    Build(BuildCommand),
    /// Generate Amber script documentation
    Docs(DocsCommand),
    /// Generate Bash completion script
    Completion,
    /// Run Amber tests
    Test(TestCommand),
    /// Run lints on Amber script (alias for check with lint focus)
    Lint(LintCommand),
}

#[derive(Args, Clone, Debug)]
struct EvalCommand {
    /// Code to evaluate
    code: String,
}

#[derive(Args, Clone, Debug)]
struct RunCommand {
    /// Input filename ('-' to read from stdin)
    input: PathBuf,

    /// Arguments passed to Amber script
    #[arg(trailing_var_arg = true)]
    args: Vec<String>,

    /// Disable a postprocessor
    /// Available postprocessors: 'bshchk'
    /// To select multiple, pass multiple times with different values
    /// Argument also supports a wildcard match, like "*" or "b*chk"
    #[arg(long, verbatim_doc_comment)]
    no_proc: Vec<String>,
}

#[derive(Args, Clone, Debug)]
struct CheckCommand {
    /// Input filename ('-' to read from stdin)
    input: PathBuf,

    /// Disable a postprocessor
    /// Available postprocessors: 'bshchk'
    /// To select multiple, pass multiple times with different values
    /// Argument also supports a wildcard match, like "*" or "b*chk"
    #[arg(long, verbatim_doc_comment)]
    no_proc: Vec<String>,

    /// Path to lint configuration file
    /// If not specified, searches for .amber-lint.toml in parent directories
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Set lint level to allow (disable lint)
    #[arg(long = "allow", short = 'A', value_name = "LINT")]
    allow: Vec<String>,

    /// Set lint level to warn (default for most lints)
    #[arg(long = "warn", short = 'W', value_name = "LINT")]
    warn: Vec<String>,

    /// Set lint level to deny (causes non-zero exit)
    #[arg(long = "deny", short = 'D', value_name = "LINT")]
    deny: Vec<String>,

    /// Set lint level to forbid (cannot be overridden)
    #[arg(long = "forbid", short = 'F', value_name = "LINT")]
    forbid: Vec<String>,

    /// Output format (text or json)
    #[arg(long, default_value = "text")]
    format: String,

    /// Disable linting (only run parse and typecheck)
    #[arg(long)]
    no_lints: bool,
}

#[derive(Args, Clone, Debug)]
struct LintCommand {
    /// Input filename ('-' to read from stdin)
    /// Not required when using --list-lints or --explain
    input: Option<PathBuf>,

    /// Path to lint configuration file
    /// If not specified, searches for .amber-lint.toml in parent directories
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Set lint level to allow (disable lint)
    #[arg(long = "allow", short = 'A', value_name = "LINT")]
    allow: Vec<String>,

    /// Set lint level to warn (default for most lints)
    #[arg(long = "warn", short = 'W', value_name = "LINT")]
    warn: Vec<String>,

    /// Set lint level to deny (causes non-zero exit)
    #[arg(long = "deny", short = 'D', value_name = "LINT")]
    deny: Vec<String>,

    /// Set lint level to forbid (cannot be overridden)
    #[arg(long = "forbid", short = 'F', value_name = "LINT")]
    forbid: Vec<String>,

    /// Output format (text or json)
    #[arg(long, default_value = "text")]
    format: String,

    /// List all available lints
    #[arg(long)]
    list_lints: bool,

    /// Show explanation for a specific lint
    #[arg(long, value_name = "LINT")]
    explain: Option<String>,

    /// Apply machine-applicable fixes
    #[arg(long)]
    fix: bool,
}

#[derive(Args, Clone, Debug)]
struct BuildCommand {
    /// Input filename ('-' to read from stdin)
    input: PathBuf,

    /// Output filename ('-' to output to stdout)
    output: Option<PathBuf>,

    /// Disable a postprocessor
    /// Available postprocessors: 'bshchk'
    /// To select multiple, pass multiple times with different values
    /// Argument also supports a wildcard match, like "*" or "b*chk"
    #[arg(long, verbatim_doc_comment)]
    no_proc: Vec<String>,

    /// Minify the output file
    #[arg(long)]
    minify: bool,
}

#[derive(Args, Clone, Debug)]
struct DocsCommand {
    /// Input filename ('-' to read from stdin)
    input: PathBuf,

    /// Output directory (relative to input file, default 'docs', '-' to write to stdout)
    output: Option<PathBuf>,

    /// Show standard library usage in documentation
    #[arg(long)]
    usage: bool,
}

#[derive(Args, Clone, Debug)]
pub struct TestCommand {
    /// Input filename or directory ('-' to read from stdin)
    #[arg(default_value = ".")]
    pub input: PathBuf,

    /// Arguments passed to Amber script
    #[arg(trailing_var_arg = true)]
    pub args: Vec<String>,

    /// Disable a postprocessor
    /// Available postprocessors: 'bshchk'
    /// To select multiple, pass multiple times with different values
    /// Argument also supports a wildcard match, like "*" or "b*chk"
    #[arg(long, verbatim_doc_comment)]
    pub no_proc: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let exit_code = if let Some(command) = cli.command {
        match command {
            CommandKind::Eval(command) => handle_eval(command)?,
            CommandKind::Run(command) => {
                let options = CompilerOptions::from_args(&command.no_proc, false, false, None);
                let (code, messages) = compile_input(command.input, options);
                execute_output(code, command.args, messages)?
            }
            CommandKind::Check(command) => {
                handle_check(command)
            }
            CommandKind::Lint(command) => {
                handle_lint(command)
            }
            CommandKind::Build(command) => {
                let output = create_output(&command);
                let options = CompilerOptions::from_args(&command.no_proc, command.minify, false, None);
                let (code, _) = compile_input(command.input, options);
                write_output(output, code);
                0
            }
            CommandKind::Docs(command) => {
                handle_docs(command)?;
                0
            }
            CommandKind::Completion => {
                handle_completion();
                0
            }
            CommandKind::Test(command) => testing::handle_test(command)?,
        }
    } else if let Some(input) = cli.input {
        let options = CompilerOptions::from_args(&cli.no_proc, false, false, None);
        let (code, messages) = compile_input(input, options);
        execute_output(code, cli.args, messages)?
    } else {
        0
    };

    std::process::exit(exit_code);
}

fn create_output(command: &BuildCommand) -> PathBuf {
    if let Some(output) = &command.output {
        output.clone()
    } else if command.input.as_os_str() == "-" {
        command.input.clone()
    } else {
        command.input.with_extension("sh")
    }
}

/// Output format for diagnostics.
enum OutputFormat {
    Text,
    Json,
}

impl OutputFormat {
    fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => Self::Json,
            _ => Self::Text,
        }
    }
}

fn compile_input(input: PathBuf, options: CompilerOptions) -> (String, bool) {
    compile_input_with_format(input, options, OutputFormat::Text)
}

fn compile_input_with_format(input: PathBuf, options: CompilerOptions, format: OutputFormat) -> (String, bool) {
    let input_str = input.to_string_lossy().to_string();
    let amber_code = if input_str == "-" {
        let mut code = String::new();
        match stdin().read_to_string(&mut code) {
            Ok(_) => code,
            Err(err) => handle_err(err),
        }
    } else {
        match fs::read_to_string(&input_str) {
            Ok(code) => code,
            Err(err) => handle_err(err),
        }
    };
    let compiler = AmberCompiler::new(amber_code, Some(input_str.clone()), options);

    // Use compile_with_diagnostics to get lint diagnostics for proper JSON output
    let (messages, bash_code, lint_diagnostics) = match compiler.compile_with_diagnostics() {
        Ok(result) => result,
        Err(err) => {
            match format {
                OutputFormat::Text => err.show(),
                OutputFormat::Json => {
                    // Output error as JSON
                    let msg = err.message.as_deref().unwrap_or("Unknown error");
                    println!(r#"[{{"level": "error", "message": "{}"}}]"#,
                        msg.replace('\\', "\\\\").replace('"', "\\\""));
                }
            }
            std::process::exit(1);
        }
    };

    match format {
        OutputFormat::Text => {
            messages.iter().for_each(|m| m.show());
        }
        OutputFormat::Json => {
            // If we have lint diagnostics, output them using proper format
            if !lint_diagnostics.is_empty() {
                println!("{}", format_diagnostics_json(&lint_diagnostics));
            } else {
                // Fall back to message-based JSON output if no lint diagnostics
                let json_msgs: Vec<String> = messages.iter().map(|m| {
                    let level = if m.message.as_ref().map(|s| s.contains("Error")).unwrap_or(false) {
                        "error"
                    } else {
                        "warn"
                    };
                    let msg = m.message.as_deref().unwrap_or("").replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
                    let file = input_str.replace('\\', "\\\\").replace('"', "\\\"");
                    format!(r#"{{"level": "{}", "message": "{}", "file": "{}"}}"#, level, msg, file)
                }).collect();
                if !json_msgs.is_empty() {
                    println!("[{}]", json_msgs.join(",\n  "));
                } else {
                    println!("[]");
                }
            }
        }
    }
    // Check if there are any deny/forbid level lint diagnostics that should cause non-zero exit
    let has_lint_errors = lint_diagnostics.iter().any(|d| d.level.is_error());
    let has_issues = !messages.is_empty() || has_lint_errors;
    (bash_code, has_issues)
}

fn execute_output(code: String, args: Vec<String>, messages: bool) -> Result<i32, Box<dyn Error>> {
    if messages {
        render_dash();
    }
    let exit_status = AmberCompiler::execute(code, args)?;
    Ok(exit_status.code().unwrap_or(1))
}

fn write_output(output: PathBuf, code: String) {
    let output = output.to_string_lossy().to_string();
    if output == "-" {
        print!("{code}");
    } else {
        match fs::File::create(&output) {
            Ok(mut file) => {
                write!(file, "{code}").unwrap();
                set_file_permission(&file, output);
            }
            Err(err) => {
                Message::new_err_msg(err.to_string()).show();
                std::process::exit(1);
            }
        }
    }
}

fn handle_eval(command: EvalCommand) -> Result<i32, Box<dyn Error>> {
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(command.code, None, options);
    match compiler.compile() {
        Ok((messages, code)) => {
            messages.iter().for_each(|m| m.show());
            (!messages.is_empty()).then(render_dash);
            let exit_status = AmberCompiler::execute(code, vec![])?;
            Ok(exit_status.code().unwrap_or(1))
        }
        Err(err) => {
            err.show();
            Ok(1)
        }
    }
}

fn handle_docs(command: DocsCommand) -> Result<(), Box<dyn Error>> {
    let input = command.input.to_string_lossy().to_string();
    let code = match fs::read_to_string(&input) {
        Ok(code) => code,
        Err(err) => {
            Message::new_err_msg(err.to_string()).show();
            std::process::exit(1);
        }
    };
    let options = CompilerOptions::default();
    let compiler = AmberCompiler::new(code, Some(input), options);
    let output = command.output.unwrap_or_else(|| PathBuf::from("docs"));
    let output = output.to_string_lossy().to_string();
    let output = if output != "-" { Some(output) } else { None };
    match compiler.generate_docs(output, command.usage) {
        Ok(_) => Ok(()),
        Err(err) => {
            err.show();
            std::process::exit(1);
        }
    }
}

fn handle_completion() {
    let mut command = Cli::command();
    let name = command.get_name().to_string();
    clap_complete::generate(Shell::Bash, &mut command, name, &mut io::stdout());
}

/// Validates a lint ID and warns if it's unknown.
/// Returns true if valid (lint or group name), false otherwise.
fn validate_lint_id(lint_id: &str, registry: &lint::registry::LintRegistry) {
    // Check if it's a valid lint ID
    if registry.get(lint_id).is_some() {
        return;
    }
    // Check if it's a valid group name
    if lint::ids::LintGroup::from_str(lint_id).is_some() {
        return;
    }
    // Unknown lint - emit warning
    Message::new_warn_msg(format!("unknown lint: `{}`", lint_id)).show();
}

/// Builds a LintConfig from CLI lint level arguments.
fn build_lint_config(
    allow: &[String],
    warn: &[String],
    deny: &[String],
    forbid: &[String],
    input_path: Option<&PathBuf>,
    explicit_config: Option<&PathBuf>,
) -> Result<LintConfig, String> {
    let mut config = LintConfig::new();
    let registry = lint::registry::global_registry();

    // Load config file - explicit path takes precedence over search
    if let Some(config_path) = explicit_config {
        match lint::config::load_config_file(config_path) {
            Ok(parsed) => {
                let warnings = parsed.apply_to_with_registry(&mut config, registry);
                for warning in warnings {
                    Message::new_warn_msg(warning).show();
                }
            }
            Err(e) => {
                return Err(format!("Failed to load config file '{}': {}", config_path.display(), e));
            }
        }
    } else if let Some(path) = input_path {
        // Fall back to searching for config file
        if let Some(parent) = path.parent() {
            if let Some(parsed) = find_and_load_config(parent) {
                let warnings = parsed.apply_to_with_registry(&mut config, registry);
                for warning in warnings {
                    Message::new_warn_msg(warning).show();
                }
            }
        }
    }

    // Apply CLI overrides (highest precedence) with validation
    // Detects group names (e.g., "style") vs specific lint IDs (e.g., "style::nested_if_else")
    for lint_id in allow {
        validate_lint_id(lint_id, registry);
        if let Some(group) = LintGroup::from_str(lint_id) {
            config.set_group_level(group, Level::Allow, LevelSource::CommandLine);
        } else {
            config.set_lint_level(lint_id, Level::Allow, LevelSource::CommandLine);
        }
    }
    for lint_id in warn {
        validate_lint_id(lint_id, registry);
        if let Some(group) = LintGroup::from_str(lint_id) {
            config.set_group_level(group, Level::Warn, LevelSource::CommandLine);
        } else {
            config.set_lint_level(lint_id, Level::Warn, LevelSource::CommandLine);
        }
    }
    for lint_id in deny {
        validate_lint_id(lint_id, registry);
        if let Some(group) = LintGroup::from_str(lint_id) {
            config.set_group_level(group, Level::Deny, LevelSource::CommandLine);
        } else {
            config.set_lint_level(lint_id, Level::Deny, LevelSource::CommandLine);
        }
    }
    for lint_id in forbid {
        validate_lint_id(lint_id, registry);
        if let Some(group) = LintGroup::from_str(lint_id) {
            config.set_group_level(group, Level::Forbid, LevelSource::CommandLine);
        } else {
            config.set_lint_level(lint_id, Level::Forbid, LevelSource::CommandLine);
        }
    }

    Ok(config)
}

fn handle_check(command: CheckCommand) -> i32 {
    let format = OutputFormat::from_str(&command.format);

    if command.no_lints {
        // Just compile, no lints
        let options = CompilerOptions::from_args(&command.no_proc, false, false, None);
        compile_input_with_format(command.input, options, format);
        return 0;
    }

    let lint_config = match build_lint_config(
        &command.allow,
        &command.warn,
        &command.deny,
        &command.forbid,
        Some(&command.input),
        command.config.as_ref(),
    ) {
        Ok(config) => config,
        Err(e) => {
            Message::new_err_msg(e).show();
            return 1;
        }
    };

    let options = CompilerOptions::from_args(&command.no_proc, false, false, None)
        .with_lints(lint_config);
    let (_, has_messages) = compile_input_with_format(command.input, options, format);

    // Return non-zero if there were any warnings/errors (including lint errors)
    if has_messages { 1 } else { 0 }
}

fn handle_lint(command: LintCommand) -> i32 {
    // Handle --list-lints flag
    if command.list_lints {
        print!("{}", lint::list_lints());
        return 0;
    }

    // Handle --explain flag
    if let Some(lint_id) = &command.explain {
        match lint::explain_lint(lint_id) {
            Some(explanation) => {
                println!("{}", explanation);
                return 0;
            }
            None => {
                Message::new_err_msg(format!("Unknown lint: {}", lint_id)).show();
                return 1;
            }
        }
    }

    // For linting, we need an input file
    let input = match command.input {
        Some(path) => path,
        None => {
            Message::new_err_msg("Input file required for linting. Use --list-lints or --explain without an input file.").show();
            return 1;
        }
    };

    let format = OutputFormat::from_str(&command.format);

    let mut lint_config = match build_lint_config(
        &command.allow,
        &command.warn,
        &command.deny,
        &command.forbid,
        Some(&input),
        command.config.as_ref(),
    ) {
        Ok(config) => config,
        Err(e) => {
            Message::new_err_msg(e).show();
            return 1;
        }
    };

    // Enable fix mode if requested
    if command.fix {
        lint_config.fix_mode = true;
    }

    // Handle fix mode specially
    if command.fix {
        return handle_lint_fix(input, lint_config, format);
    }

    // Compile and lint
    let options = CompilerOptions::from_args(&[], false, false, None)
        .with_lints(lint_config);
    let (_, has_messages) = compile_input_with_format(input, options, format);

    // Return non-zero if there were compilation errors or deny/forbid level lint diagnostics
    if has_messages { 1 } else { 0 }
}

/// Handles lint with --fix mode: compiles, collects diagnostics, and applies fixes.
fn handle_lint_fix(input: PathBuf, lint_config: LintConfig, format: OutputFormat) -> i32 {
    let input_str = input.to_string_lossy().to_string();
    let is_stdin = input_str == "-";

    // Read the source (from file or stdin)
    let amber_code = if is_stdin {
        let mut code = String::new();
        match stdin().read_to_string(&mut code) {
            Ok(_) => code,
            Err(err) => {
                Message::new_err_msg(format!("Failed to read from stdin: {}", err)).show();
                return 1;
            }
        }
    } else {
        match fs::read_to_string(&input_str) {
            Ok(code) => code,
            Err(err) => {
                Message::new_err_msg(format!("Failed to read {}: {}", input_str, err)).show();
                return 1;
            }
        }
    };

    // Compile with lint diagnostics
    let options = CompilerOptions::from_args(&[], false, false, None)
        .with_lints(lint_config);
    let compiler = AmberCompiler::new(amber_code.clone(), Some(input_str.clone()), options);

    let (messages, _, lint_diagnostics) = match compiler.compile_with_diagnostics() {
        Ok(result) => result,
        Err(err) => {
            err.show();
            return 1;
        }
    };

    // Apply fixes from lint diagnostics
    let fix_result = if is_stdin {
        // For stdin, apply fixes in memory and output to stdout
        use lint::diag::{Applicability, TextEdit};
        use lint::fix::apply_fixes_to_source;

        // Collect all machine-applicable edits
        let edits: Vec<TextEdit> = lint_diagnostics
            .iter()
            .flat_map(|diag| &diag.suggestions)
            .filter(|s| s.applicability == Applicability::MachineApplicable)
            .flat_map(|s| &s.edits)
            .cloned()
            .collect();

        let mut result = lint::fix::FixResult::new();
        if !edits.is_empty() {
            match apply_fixes_to_source(&amber_code, &edits) {
                Ok(fixed_code) => {
                    result.applied = edits.len();
                    // Output fixed code to stdout
                    print!("{}", fixed_code);
                }
                Err(err) => {
                    result.errors.push(err);
                    // Output original code on error
                    print!("{}", amber_code);
                }
            }
        } else {
            // No fixes to apply, output original code
            print!("{}", amber_code);
        }
        result
    } else {
        // For files, use the normal file-based fix application
        let mut source_map: HashMap<String, String> = HashMap::new();
        source_map.insert(input_str.clone(), amber_code);
        apply_fixes(&lint_diagnostics, &source_map)
    };

    // Show results based on output format
    match format {
        OutputFormat::Text => {
            // Report fix results (only for file input, not stdin)
            if !is_stdin {
                if fix_result.applied > 0 {
                    println!("Applied {} fix(es) to {}", fix_result.applied, input_str);
                }
                if fix_result.skipped > 0 {
                    println!("Skipped {} conflicting fix(es)", fix_result.skipped);
                }
            }
            for error in &fix_result.errors {
                Message::new_err_msg(error.clone()).show();
            }
            messages.iter().for_each(|m| m.show());
        }
        OutputFormat::Json => {
            // Build a comprehensive JSON output including fix results and diagnostics
            let diagnostics_json = if !lint_diagnostics.is_empty() {
                format_diagnostics_json(&lint_diagnostics)
            } else if !messages.is_empty() {
                // Fall back to message-based format if no lint diagnostics
                let json_msgs: Vec<String> = messages.iter().map(|m| {
                    let level = if m.message.as_ref().map(|s| s.contains("Error")).unwrap_or(false) {
                        "error"
                    } else {
                        "warn"
                    };
                    let msg = m.message.as_deref().unwrap_or("").replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
                    let file = input_str.replace('\\', "\\\\").replace('"', "\\\"");
                    format!(r#"{{"level": "{}", "message": "{}", "file": "{}"}}"#, level, msg, file)
                }).collect();
                format!("[{}]", json_msgs.join(",\n  "))
            } else {
                "[]".to_string()
            };

            // Build errors array
            let errors_json: Vec<String> = fix_result.errors.iter().map(|e| {
                format!(r#""{}""#, e.replace('\\', "\\\\").replace('"', "\\\""))
            }).collect();

            // Output combined JSON object with fix results and diagnostics
            println!(
                r#"{{"fix": {{"applied": {}, "skipped": {}, "errors": [{}]}}, "diagnostics": {}}}"#,
                fix_result.applied,
                fix_result.skipped,
                errors_json.join(", "),
                diagnostics_json
            );
        }
    }

    // Return non-zero if there were errors or deny/forbid level lint diagnostics
    let has_lint_errors = lint_diagnostics.iter().any(|d| d.level.is_error());
    if !fix_result.errors.is_empty() || !messages.is_empty() || has_lint_errors { 1 } else { 0 }
}

#[cfg(windows)]
fn set_file_permission(_file: &fs::File, _output: String) {
    // We don't need to set permission on Windows
}

#[cfg(not(windows))]
fn set_file_permission(file: &fs::File, path: String) {
    use std::os::unix::prelude::PermissionsExt;
    let mut perm = fs::metadata(path).unwrap().permissions();
    perm.set_mode(0o755);
    file.set_permissions(perm).unwrap();
}

fn handle_err(err: std::io::Error) -> ! {
    Message::new_err_msg(err.to_string()).show();
    std::process::exit(1);
}

#[inline]
#[allow(unused_must_use)]
pub fn render_dash() {
    let str = "%.s─".dimmed();
    Command::new("bash")
        .arg("-c")
        .arg(format!("printf {str} $(seq 1 $(tput cols))"))
        .spawn()
        .unwrap()
        .wait();
    println!();
}
