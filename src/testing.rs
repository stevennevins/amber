use crate::compiler::{AmberCompiler, CompilerOptions};
use crate::TestCommand;
use colored::Colorize;
use heraclitus_compiler::prelude::Message;
use similar::{ChangeTag, TextDiff};
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::fs;
use rayon::prelude::*;

const SNAPSHOTS_DIR: &str = "__snapshots__";

/// Find all .ab files recursively in a directory
pub fn find_amber_files(dir: &PathBuf, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                find_amber_files(&path, files)?;
            } else if let Some(ext) = path.extension() {
                if ext == "ab" {
                    files.push(path);
                }
            }
        }
    }
    Ok(())
}

/// Extract expected output from comments in the source code
/// Looks for lines starting with `// Output` followed by `// ` prefixed lines
fn extract_expected_output(code: &str) -> Option<String> {
    let mut lines = code.lines().peekable();
    let mut output_lines = Vec::new();
    let mut in_output = false;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed == "// Output" {
            in_output = true;
            continue;
        }
        if in_output {
            if trimmed.starts_with("// ") {
                output_lines.push(&trimmed[3..]);
            } else if trimmed == "//" {
                output_lines.push("");
            } else {
                break;
            }
        }
    }

    if output_lines.is_empty() {
        None
    } else {
        Some(output_lines.join("\n"))
    }
}

/// Get the path to the snapshot file for a given test
fn get_snapshot_path(file: &Path, test_name: &str) -> PathBuf {
    let parent = file.parent().unwrap_or(Path::new("."));
    let snapshots_dir = parent.join(SNAPSHOTS_DIR);
    let file_stem = file.file_stem().unwrap_or_default().to_string_lossy();

    let snapshot_name = if test_name.is_empty() {
        format!("{}.snap", file_stem)
    } else {
        format!("{}@{}.snap", file_stem, test_name)
    };

    snapshots_dir.join(snapshot_name)
}

/// Read snapshot file if it exists
fn read_snapshot(snapshot_path: &Path) -> Option<String> {
    fs::read_to_string(snapshot_path).ok()
}

/// Write snapshot file, creating directory if needed
fn write_snapshot(snapshot_path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = snapshot_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(snapshot_path, content)
}

/// Print a colorized diff between expected and actual output
fn print_diff(expected: &str, actual: &str) {
    let diff = TextDiff::from_lines(expected, actual);

    println!("{}", "--- Expected".red());
    println!("{}", "+++ Actual".green());
    println!();

    for change in diff.iter_all_changes() {
        match change.tag() {
            ChangeTag::Delete => print!("{}", format!("- {}", change).red()),
            ChangeTag::Insert => print!("{}", format!("+ {}", change).green()),
            ChangeTag::Equal => print!("  {}", change),
        }
    }
}

/// Prompt for interactive snapshot review
fn interactive_prompt(test_name: &str, expected: &str, actual: &str) -> InteractiveAction {
    println!();
    println!("{}", format!("Snapshot mismatch for: {}", test_name).yellow().bold());
    println!();
    print_diff(expected, actual);
    println!();
    println!("Accept new snapshot? {}[y]{}, {}[n]{}, Accept {}[a]{}ll, {}[q]{}uit",
        "(Yes".dimmed(), ")".dimmed(),
        "(No".dimmed(), ")".dimmed(),
        "(All".dimmed(), ")".dimmed(),
        "(Quit".dimmed(), ")".dimmed());
    print!("> ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return InteractiveAction::Skip;
    }

    match input.trim().to_lowercase().as_str() {
        "y" | "yes" => InteractiveAction::Accept,
        "n" | "no" => InteractiveAction::Skip,
        "a" | "all" => InteractiveAction::AcceptAll,
        "q" | "quit" => InteractiveAction::Quit,
        _ => InteractiveAction::Skip,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum InteractiveAction {
    Accept,
    Skip,
    AcceptAll,
    Quit,
}

/// Result of running a single test
#[derive(Debug, Clone)]
pub enum TestResult {
    Pass,
    OutputMismatch { expected: String, actual: String, snapshot_path: PathBuf },
    CompileError(Message),
    RuntimeError { stdout: String, stderr: String },
    SnapshotCreated { path: PathBuf },
    SnapshotUpdated { path: PathBuf },
}

pub fn get_tests_to_run(command: &TestCommand) -> Result<Vec<(PathBuf, String, String)>, Vec<Message>> {
    let input_path = &command.input;
    let mut files = vec![];
    if input_path.is_dir() {
        find_amber_files(input_path, &mut files).map_err(|e| vec![Message::new_err_msg(e.to_string())])?;
    } else {
        files.push(input_path.clone());
    }
    files.sort();

    // Discovery phase
    let mut tests = vec![];
    let mut errors = vec![];
    for file in &files {
        let code = match fs::read_to_string(file) {
            Ok(c) => c,
            Err(e) => {
                errors.push(Message::new_err_msg(format!("Failed to read file {}: {}", file.display(), e)));
                continue;
            }
        };

        let options = CompilerOptions::from_args(&command.no_proc, false, true, None);
        let compiler = AmberCompiler::new(code.clone(), Some(file.to_string_lossy().to_string()), options);

        match compiler.tokenize() {
            Ok(tokens) => {
                match compiler.parse(tokens) {
                    Ok((_, meta)) => {
                        for name in meta.test_names {
                            tests.push((file.clone(), name, code.clone()));
                        }
                    }
                    Err(e) => {
                        errors.push(e);
                        continue;
                    }
                }
            }
            Err(e) => {
                errors.push(e);
                continue;
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    // Filter tests
    if let Some(pattern) = command.args.first() {
        tests.retain(|(file, name, _)| {
            let test_name_display = if name.is_empty() {
                format!("{}", file.display())
            } else {
                format!("{} ({})", file.display(), name)
            };
            test_name_display.contains(pattern)
        });
    }

    Ok(tests)
}

/// Run a single test and return the result
fn run_single_test(
    file: &Path,
    name: &str,
    code: &str,
    command: &TestCommand,
) -> TestResult {
    let options = CompilerOptions::from_args(&command.no_proc, false, true, Some(name.to_string()));
    let compiler = AmberCompiler::new(code.to_string(), Some(file.to_string_lossy().to_string()), options);

    let bash_code = match compiler.compile() {
        Ok((_, code)) => code,
        Err(e) => return TestResult::CompileError(e),
    };

    let output = match Command::new("bash").arg("-c").arg(&bash_code).output() {
        Ok(o) => o,
        Err(e) => return TestResult::RuntimeError {
            stdout: String::new(),
            stderr: format!("Failed to execute bash: {}", e),
        },
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let actual_output = stdout.trim().to_string();

    // Check for expected output in comments first
    if let Some(expected) = extract_expected_output(code) {
        if expected.trim() == actual_output {
            return TestResult::Pass;
        } else {
            return TestResult::OutputMismatch {
                expected: expected.trim().to_string(),
                actual: actual_output,
                snapshot_path: get_snapshot_path(file, name),
            };
        }
    }

    // Check for snapshot file
    if !command.skip_snapshot_tests {
        let snapshot_path = get_snapshot_path(file, name);

        if let Some(expected) = read_snapshot(&snapshot_path) {
            if expected.trim() == actual_output {
                return TestResult::Pass;
            } else if command.update_snapshots {
                if let Err(e) = write_snapshot(&snapshot_path, &actual_output) {
                    return TestResult::RuntimeError {
                        stdout,
                        stderr: format!("Failed to update snapshot: {}", e),
                    };
                }
                return TestResult::SnapshotUpdated { path: snapshot_path };
            } else {
                return TestResult::OutputMismatch {
                    expected: expected.trim().to_string(),
                    actual: actual_output,
                    snapshot_path,
                };
            }
        } else if command.update_snapshots {
            // Create new snapshot
            if let Err(e) = write_snapshot(&snapshot_path, &actual_output) {
                return TestResult::RuntimeError {
                    stdout,
                    stderr: format!("Failed to create snapshot: {}", e),
                };
            }
            return TestResult::SnapshotCreated { path: snapshot_path };
        }
    }

    // No expected output defined - just check exit code
    if output.status.success() {
        TestResult::Pass
    } else {
        let err_msg = format!("{}\n{}", stdout, stderr).trim().to_string();
        TestResult::RuntimeError {
            stdout,
            stderr: if err_msg.is_empty() { "(No output)".to_string() } else { stderr },
        }
    }
}

pub fn handle_test(command: TestCommand) -> Result<i32, Box<dyn Error>> {
    let tests = match get_tests_to_run(&command) {
        Ok(t) => t,
        Err(errors) => {
            for e in errors {
                e.show();
            }
            return Ok(1);
        }
    };

    let total = tests.len();
    if total == 0 {
        println!("No tests found");
        return Ok(0);
    }

    // For interactive mode, we need to run sequentially
    if command.interactive {
        return handle_test_interactive(tests, command);
    }

    // Parallel execution for non-interactive mode
    let results: Vec<_> = tests.par_iter().enumerate().map(|(i, (file, name, code))| {
        let test_name_display = if name.is_empty() {
            format!("{}", file.display())
        } else {
            format!("{} ({})", file.display(), name)
        };

        let result = run_single_test(file, name, code, &command);
        (i, test_name_display, result)
    }).collect();

    print_results(&results, total)
}

fn handle_test_interactive(
    tests: Vec<(PathBuf, String, String)>,
    command: TestCommand,
) -> Result<i32, Box<dyn Error>> {
    let total = tests.len();
    let mut results = Vec::new();
    let mut accept_all = false;

    for (i, (file, name, code)) in tests.iter().enumerate() {
        let test_name_display = if name.is_empty() {
            format!("{}", file.display())
        } else {
            format!("{} ({})", file.display(), name)
        };

        let mut result = run_single_test(file, name, code, &command);

        // Handle interactive snapshot review
        if let TestResult::OutputMismatch { expected, actual, snapshot_path } = &result {
            if accept_all {
                if let Err(e) = write_snapshot(snapshot_path, actual) {
                    eprintln!("Failed to write snapshot: {}", e);
                } else {
                    result = TestResult::SnapshotUpdated { path: snapshot_path.clone() };
                }
            } else {
                let action = interactive_prompt(&test_name_display, expected, actual);
                match action {
                    InteractiveAction::Accept => {
                        if let Err(e) = write_snapshot(snapshot_path, actual) {
                            eprintln!("Failed to write snapshot: {}", e);
                        } else {
                            result = TestResult::SnapshotUpdated { path: snapshot_path.clone() };
                        }
                    }
                    InteractiveAction::AcceptAll => {
                        accept_all = true;
                        if let Err(e) = write_snapshot(snapshot_path, actual) {
                            eprintln!("Failed to write snapshot: {}", e);
                        } else {
                            result = TestResult::SnapshotUpdated { path: snapshot_path.clone() };
                        }
                    }
                    InteractiveAction::Quit => {
                        println!("\nQuitting interactive mode...");
                        results.push((i, test_name_display, result));
                        return print_results(&results, total);
                    }
                    InteractiveAction::Skip => {}
                }
            }
        }

        results.push((i, test_name_display, result));
    }

    print_results(&results, total)
}

fn print_results(results: &[(usize, String, TestResult)], total: usize) -> Result<i32, Box<dyn Error>> {
    let mut passed = 0;
    let mut failed = Vec::new();
    let mut snapshots_created = 0;
    let mut snapshots_updated = 0;

    for (i, name, result) in results {
        match result {
            TestResult::Pass => {
                println!("[{}/{}] {} {} ... {}", i + 1, total, "✓".green(), name, "Pass".green());
                passed += 1;
            }
            TestResult::SnapshotCreated { path } => {
                println!("[{}/{}] {} {} ... {} ({})",
                    i + 1, total, "✓".green(), name, "Snapshot created".cyan(),
                    path.display());
                passed += 1;
                snapshots_created += 1;
            }
            TestResult::SnapshotUpdated { path } => {
                println!("[{}/{}] {} {} ... {} ({})",
                    i + 1, total, "✓".green(), name, "Snapshot updated".cyan(),
                    path.display());
                passed += 1;
                snapshots_updated += 1;
            }
            TestResult::OutputMismatch { .. } => {
                println!("[{}/{}] {} {} ... {}", i + 1, total, "×".red(), name, "Failed".red());
                failed.push((i + 1, name.clone(), result.clone()));
            }
            TestResult::CompileError(_) => {
                println!("[{}/{}] {} {} ... {}", i + 1, total, "×".red(), name, "Compile error".red());
                failed.push((i + 1, name.clone(), result.clone()));
            }
            TestResult::RuntimeError { .. } => {
                println!("[{}/{}] {} {} ... {}", i + 1, total, "×".red(), name, "Runtime error".red());
                failed.push((i + 1, name.clone(), result.clone()));
            }
        }
    }

    // Print detailed failure information
    if !failed.is_empty() {
        println!();
        println!("{}", "═".repeat(60).dimmed());
        println!();

        for (i, name, result) in &failed {
            println!("[{}] {} {}:", i, "×".red(), name.bold());
            println!();

            match result {
                TestResult::OutputMismatch { expected, actual, .. } => {
                    print_diff(expected, actual);
                }
                TestResult::CompileError(msg) => {
                    if let Some(m) = &msg.message {
                        println!("{}", m);
                    } else {
                        msg.show();
                    }
                }
                TestResult::RuntimeError { stdout, stderr } => {
                    if !stdout.is_empty() {
                        println!("{}", stdout);
                    }
                    if !stderr.is_empty() {
                        println!("{}", stderr.red());
                    }
                }
                _ => {}
            }
            println!();
        }

        println!("{}", "Summary of failed tests:".red());
        for (_, name, _) in &failed {
            println!("{} {}", "×".red(), name);
        }
        println!();
    }

    // Print summary
    println!();
    if failed.is_empty() {
        println!("{}", " Success ".white().on_green());
    } else {
        println!("{}", " Failure ".white().on_red());
    }

    let mut summary = format!("{} passed | {} failed", passed, failed.len());
    if snapshots_created > 0 {
        summary.push_str(&format!(" | {} snapshots created", snapshots_created));
    }
    if snapshots_updated > 0 {
        summary.push_str(&format!(" | {} snapshots updated", snapshots_updated));
    }
    println!("{}", summary);

    if failed.is_empty() {
        Ok(0)
    } else {
        Ok(1)
    }
}
