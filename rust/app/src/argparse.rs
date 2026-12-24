//! Front-door parity with the console-script launcher and Python argparse.
//!
//! The launcher reports an unknown script name and exits 2; argparse answers `--help`,
//! rejects unknown options, invalid int values and invalid choices. Serving those here keeps
//! those invocations in Rust instead of falling back to the original for a usage message.

use std::ffi::OsString;
use std::process::ExitCode;

use crate::common;

const SCRIPTS: &[&str] = &[
    "kc-install-plugin",
    "vault-analyze-trace",
    "vault-correct",
    "vault-extract",
    "vault-graph",
    "vault-hooks",
    "vault-init",
    "vault-lint",
    "vault-query",
    "vault-sanitize-check",
    "vault-sync-patterns",
    "vault-wikiskill-eval",
];

const ANALYZE_HELP: &str = include_str!("help/analyze-help.txt");
const CORRECT_HELP: &str = include_str!("help/correct-help.txt");
const EXTRACT_HELP: &str = include_str!("help/extract-help.txt");
const GRAPH_HELP: &str = include_str!("help/graph-help.txt");
const HOOKS_HELP: &str = include_str!("help/hooks-help.txt");
const INIT_HELP: &str = include_str!("help/init-help.txt");
const INSTALL_PLUGIN_HELP: &str = include_str!("help/install-plugin-help.txt");
const LINT_HELP: &str = include_str!("help/lint-help.txt");
const QUERY_HELP: &str = include_str!("help/query-help.txt");
const SANITIZE_CHECK_HELP: &str = include_str!("help/sanitize-check-help.txt");
const SYNC_HELP: &str = include_str!("help/sync-help.txt");
const SYNC_AUDIT_HELP: &str = include_str!("help/sync-audit-help.txt");
const SYNC_INIT_REPO_HELP: &str = include_str!("help/sync-init-repo-help.txt");
const SYNC_PULL_HELP: &str = include_str!("help/sync-pull-help.txt");
const SYNC_SANITIZE_HELP: &str = include_str!("help/sync-sanitize-help.txt");
const SYNC_SHARE_HELP: &str = include_str!("help/sync-share-help.txt");
const WIKISKILL_HELP: &str = include_str!("help/wikiskill-help.txt");

const ANALYZE_EMPTY_TRACEBACK: &str = include_str!("help/analyze-empty-traceback.txt");
const LINT_EMPTY_MANIFEST_TRACEBACK: &str = include_str!("help/lint-empty-manifest-traceback.txt");

const ANALYZE_LONG: &[&str] = &[
    "--help",
    "--transcript",
    "--error-log",
    "--propose",
    "--proposal-dir",
    "--json",
];
const ANALYZE_SHORT: &[&str] = &["-h", "-t", "-e"];
const ANALYZE_VALUES: &[&str] = &["--transcript", "-t", "--error-log", "-e", "--proposal-dir"];

const CORRECT_LONG: &[&str] = &[
    "--help",
    "--stale",
    "--target",
    "--replacement",
    "--vault-path",
    "--apply",
    "--dry-run",
    "--auto",
    "--json",
];
const CORRECT_SHORT: &[&str] = &["-h", "-s", "-t", "-r", "-p", "-n"];
const CORRECT_VALUES: &[&str] = &[
    "--stale",
    "-s",
    "--target",
    "-t",
    "--replacement",
    "-r",
    "--vault-path",
    "-p",
];

const EXTRACT_LONG: &[&str] = &[
    "--help",
    "--vault",
    "--force",
    "--rebuild-cache",
    "--max-rows",
];
const EXTRACT_SHORT: &[&str] = &["-h"];
const EXTRACT_VALUES: &[&str] = &["--vault", "--max-rows"];

const GRAPH_LONG: &[&str] = &[
    "--help",
    "--export",
    "--serve",
    "--sidecar",
    "--host",
    "--port",
    "--json",
];
const GRAPH_SHORT: &[&str] = &["-h"];
const GRAPH_VALUES: &[&str] = &["--host", "--port"];

const HOOKS_LONG: &[&str] = &[
    "--help",
    "--hooks",
    "--scope",
    "--plugin-dir",
    "--config-dir",
    "--vault",
    "--json",
];
const HOOKS_SHORT: &[&str] = &["-h"];
const HOOKS_VALUES: &[&str] = &[
    "--hooks",
    "--scope",
    "--plugin-dir",
    "--config-dir",
    "--vault",
];

const INIT_LONG: &[&str] = &["--help", "--target", "--force", "--json"];
const INIT_SHORT: &[&str] = &["-h", "-t", "-f"];
const INIT_VALUES: &[&str] = &["--target", "-t"];

const INSTALL_PLUGIN_LONG: &[&str] = &[
    "--help",
    "--target-dir",
    "--sync-repo-bundle",
    "--enable-hooks",
    "--disable-hooks",
];
const INSTALL_PLUGIN_SHORT: &[&str] = &["-h"];
const INSTALL_PLUGIN_VALUES: &[&str] = &["--target-dir"];

const LINT_LONG: &[&str] = &[
    "--help",
    "--fix",
    "--migrate-sources",
    "--migrate-v03",
    "--portable-links",
    "--strict",
    "--strict-drift",
    "--mentions",
    "--dedup-manifest",
    "--apply-manifest",
    "--approve-human",
    "--actor",
    "--json",
    "--check-okf-upstream",
];
const LINT_SHORT: &[&str] = &["-h"];
const LINT_VALUES: &[&str] = &[
    "--dedup-manifest",
    "--apply-manifest",
    "--approve-human",
    "--actor",
];

const QUERY_LONG: &[&str] = &[
    "--help",
    "--vault",
    "--limit",
    "--include-raw",
    "--federated",
    "--patterns-path",
    "--check-duplicate",
    "--json",
];
const QUERY_SHORT: &[&str] = &["-h"];
const QUERY_VALUES: &[&str] = &["--vault", "--limit", "--patterns-path"];

const SANITIZE_LONG: &[&str] = &[
    "--help",
    "--strict",
    "--fix",
    "--rewrite-entities",
    "--repo-root",
    "--vault",
    "--json",
];
const SANITIZE_SHORT: &[&str] = &["-h"];
const SANITIZE_VALUES: &[&str] = &["--repo-root", "--vault"];

const SYNC_LONG: &[&str] = &[
    "--help",
    "--vault",
    "--json",
    "--output",
    "--repo-dir",
    "--patterns-repo",
    "--repo-url",
    "--no-auto-clone",
    "--no-git-pull",
    "--overwrite",
    "--dry-run",
    "--all-clean",
    "--open-pr",
    "--branch",
    "--base",
    "--pr-title",
    "--target-repo",
    "--no-git",
];
const SYNC_SHORT: &[&str] = &["-h", "-o"];
const SYNC_VALUES: &[&str] = &[
    "--vault",
    "--output",
    "-o",
    "--repo-dir",
    "--patterns-repo",
    "--repo-url",
    "--branch",
    "--base",
    "--pr-title",
    "--target-repo",
];

const WIKISKILL_LONG: &[&str] = &[
    "--help",
    "--baseline-skill",
    "--candidate-skill",
    "--eval-suite",
    "--max-bytes",
    "--vault",
    "--apply-impact",
    "--json",
];
const WIKISKILL_SHORT: &[&str] = &["-h"];
const WIKISKILL_VALUES: &[&str] = &[
    "--baseline-skill",
    "--candidate-skill",
    "--eval-suite",
    "--max-bytes",
    "--vault",
];

struct Cmd {
    help: &'static str,
    long: &'static [&'static str],
    short: &'static [&'static str],
    values: &'static [&'static str],
}

fn spec(command: &str) -> Option<Cmd> {
    let cmd = match command {
        "vault-analyze-trace" => Cmd {
            help: ANALYZE_HELP,
            long: ANALYZE_LONG,
            short: ANALYZE_SHORT,
            values: ANALYZE_VALUES,
        },
        "vault-correct" => Cmd {
            help: CORRECT_HELP,
            long: CORRECT_LONG,
            short: CORRECT_SHORT,
            values: CORRECT_VALUES,
        },
        "vault-extract" => Cmd {
            help: EXTRACT_HELP,
            long: EXTRACT_LONG,
            short: EXTRACT_SHORT,
            values: EXTRACT_VALUES,
        },
        "vault-graph" => Cmd {
            help: GRAPH_HELP,
            long: GRAPH_LONG,
            short: GRAPH_SHORT,
            values: GRAPH_VALUES,
        },
        "vault-hooks" => Cmd {
            help: HOOKS_HELP,
            long: HOOKS_LONG,
            short: HOOKS_SHORT,
            values: HOOKS_VALUES,
        },
        "vault-init" => Cmd {
            help: INIT_HELP,
            long: INIT_LONG,
            short: INIT_SHORT,
            values: INIT_VALUES,
        },
        "kc-install-plugin" => Cmd {
            help: INSTALL_PLUGIN_HELP,
            long: INSTALL_PLUGIN_LONG,
            short: INSTALL_PLUGIN_SHORT,
            values: INSTALL_PLUGIN_VALUES,
        },
        "vault-lint" => Cmd {
            help: LINT_HELP,
            long: LINT_LONG,
            short: LINT_SHORT,
            values: LINT_VALUES,
        },
        "vault-query" => Cmd {
            help: QUERY_HELP,
            long: QUERY_LONG,
            short: QUERY_SHORT,
            values: QUERY_VALUES,
        },
        "vault-sanitize-check" => Cmd {
            help: SANITIZE_CHECK_HELP,
            long: SANITIZE_LONG,
            short: SANITIZE_SHORT,
            values: SANITIZE_VALUES,
        },
        "vault-sync-patterns" => Cmd {
            help: SYNC_HELP,
            long: SYNC_LONG,
            short: SYNC_SHORT,
            values: SYNC_VALUES,
        },
        "vault-wikiskill-eval" => Cmd {
            help: WIKISKILL_HELP,
            long: WIKISKILL_LONG,
            short: WIKISKILL_SHORT,
            values: WIKISKILL_VALUES,
        },
        _ => return None,
    };
    Some(cmd)
}

fn prog(help: &str) -> &str {
    help.strip_prefix("usage: ")
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap_or("")
}

fn usage_block(help: &str) -> &str {
    help.split("\n\n").next().unwrap_or(help)
}

fn fail(help: &str, message: &str) -> ExitCode {
    eprintln!("{}\n{}: error: {}", usage_block(help), prog(help), message);
    ExitCode::from(2)
}

fn allowed(cmd: &Cmd, token: &str) -> bool {
    cmd.long.contains(&token) || cmd.short.contains(&token)
}

fn is_negative_number(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() >= 2 && bytes[0] == b'-' && (bytes[1].is_ascii_digit())
}

fn positionals(args: &[String], values: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if values.contains(&arg.as_str()) {
            i += 2;
            continue;
        }
        if arg.starts_with('-') && arg != "-" {
            i += 1;
            continue;
        }
        out.push(arg.clone());
        i += 1;
    }
    out
}

fn option_value<'a>(args: &'a [String], option: &str) -> Option<&'a str> {
    let prefix = format!("{option}=");
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(rest) = arg.strip_prefix(&prefix) {
            return Some(rest);
        }
        if arg == option && i + 1 < args.len() {
            return Some(&args[i + 1]);
        }
        i += 1;
    }
    None
}

fn option_present(args: &[String], option: &str) -> bool {
    let prefix = format!("{option}=");
    args.iter().any(|a| a == option || a.starts_with(&prefix))
}

fn is_py_int_literal(text: &str) -> bool {
    let cleaned = text.trim();
    let rest = cleaned
        .strip_prefix('-')
        .or_else(|| cleaned.strip_prefix('+'))
        .unwrap_or(cleaned);
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
}

fn invalid_int(args: &[String], option: &str) -> Option<String> {
    let value = option_value(args, option)?;
    if is_py_int_literal(value) {
        None
    } else {
        Some(value.to_string())
    }
}

fn unknown_options(cmd: &Cmd, args: &[String]) -> Vec<String> {
    let mut unknown = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "-" || !arg.starts_with('-') {
            i += 1;
            continue;
        }
        if let Some(eq) = arg.find('=') {
            let name = &arg[..eq];
            if !allowed(cmd, name) {
                unknown.push(arg.clone());
            }
            i += 1;
            continue;
        }
        if allowed(cmd, arg) {
            if cmd.values.contains(&arg.as_str()) {
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if is_negative_number(arg) {
            i += 1;
            continue;
        }
        unknown.push(arg.clone());
        i += 1;
    }
    unknown
}

fn sync_subcommand(args: &[String]) -> Option<String> {
    positionals(args, SYNC_VALUES).into_iter().next()
}

fn help_for(command: &str, args: &[String]) -> &'static str {
    if command == "vault-sync-patterns"
        && let Some(sub) = sync_subcommand(args)
    {
        return match sub.as_str() {
            "audit" => SYNC_AUDIT_HELP,
            "init-repo" => SYNC_INIT_REPO_HELP,
            "pull" => SYNC_PULL_HELP,
            "sanitize" => SYNC_SANITIZE_HELP,
            "share" => SYNC_SHARE_HELP,
            _ => SYNC_HELP,
        };
    }
    spec(command).map(|c| c.help).unwrap_or("")
}

/// Returns `Some(exit code)` when the invocation is answered here instead of a unit.
pub fn intercept(argv: &[OsString]) -> Option<ExitCode> {
    let words: Vec<String> = argv
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if words.len() < 2 || !SCRIPTS.contains(&words[1].as_str()) {
        let name = if words.len() >= 2 {
            words[1].as_str()
        } else {
            "<none>"
        };
        // Legacy launcher wording retained verbatim: the recorded app-cases
        // assert this exact stderr text for unknown-script traps.
        eprintln!(
            "kc_run: unknown script {}; expected one of: {}",
            common::py_repr_str(name),
            SCRIPTS.join(", ")
        );
        return Some(ExitCode::from(2));
    }
    let command = words[1].clone();
    let args = &words[2..];
    let cmd = spec(&command)?;

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{}", help_for(&command, args));
        return Some(ExitCode::SUCCESS);
    }

    // Invalid int option values are rejected by argparse before the script runs.
    for option in ["--max-rows", "--limit", "--max-bytes"] {
        if let Some(value) = invalid_int(args, option) {
            return Some(fail(
                cmd.help,
                &format!(
                    "argument {option}: invalid int value: {}",
                    common::py_repr_str(&value)
                ),
            ));
        }
    }

    let pos = positionals(args, cmd.values);

    match command.as_str() {
        "vault-hooks" => {
            let action = pos.first().map(String::as_str);
            match action {
                None => {
                    return Some(fail(
                        cmd.help,
                        "the following arguments are required: action",
                    ));
                }
                Some(a) if !["status", "enable", "disable"].contains(&a) => {
                    return Some(fail(
                        cmd.help,
                        &format!(
                            "argument action: invalid choice: {} (choose from 'status', 'enable', 'disable')",
                            common::py_repr_str(a)
                        ),
                    ));
                }
                Some(_) => {}
            }
            if let Some(scope) = option_value(args, "--scope")
                && !["auto", "plugin", "user", "workspace"].contains(&scope)
            {
                return Some(fail(
                    cmd.help,
                    &format!(
                        "argument --scope: invalid choice: {} (choose from 'auto', 'plugin', 'user', 'workspace')",
                        common::py_repr_str(scope)
                    ),
                ));
            }
        }
        "vault-sync-patterns" => {
            if sync_subcommand(args).is_none() {
                return Some(fail(
                    cmd.help,
                    "the following arguments are required: command",
                ));
            }
        }
        "vault-wikiskill-eval" => {
            let required = ["--baseline-skill", "--candidate-skill", "--eval-suite"];
            let missing: Vec<&str> = required
                .iter()
                .copied()
                .filter(|o| !option_present(args, o))
                .collect();
            if !missing.is_empty() {
                return Some(fail(
                    cmd.help,
                    &format!(
                        "the following arguments are required: {}",
                        missing.join(", ")
                    ),
                ));
            }
        }
        "vault-correct" => {
            if pos.first().map(|s| s.is_empty()).unwrap_or(false) {
                print!("{}", CORRECT_HELP);
                return Some(ExitCode::from(2));
            }
        }
        "vault-analyze-trace" => {
            if pos.first().map(|s| s.is_empty()).unwrap_or(false) {
                eprint!("{ANALYZE_EMPTY_TRACEBACK}");
                return Some(ExitCode::from(1));
            }
        }
        "vault-lint" if option_value(args, "--dedup-manifest") == Some("") => {
            eprint!("{LINT_EMPTY_MANIFEST_TRACEBACK}");
            return Some(ExitCode::from(1));
        }
        _ => {}
    }

    let unknown = unknown_options(&cmd, args);
    if !unknown.is_empty() {
        return Some(fail(
            cmd.help,
            &format!("unrecognized arguments: {}", unknown.join(" ")),
        ));
    }
    None
}
