//! Glue from the front door to `sanitize-check-rs`.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::{Value, json};

use crate::common;

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut targets: Vec<String> = Vec::new();
    let mut strict = false;
    let mut fix = false;
    let mut repo_root_arg: Option<String> = None;
    let mut vault_arg = "~/ObsidianVault".to_string();
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--repo-root" | "--vault" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                if word == "--repo-root" {
                    repo_root_arg = Some(value);
                } else {
                    vault_arg = value;
                }
            }
            "--strict" => strict = true,
            "--fix" | "--rewrite-entities" => fix = true,
            "--json" => as_json = true,
            _ if word.starts_with("--repo-root=") => {
                repo_root_arg = Some(word["--repo-root=".len()..].to_string());
            }
            _ if word.starts_with("--vault=") => {
                vault_arg = word["--vault=".len()..].to_string();
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => targets.push(word),
        }
        i += 1;
    }
    let default_ce = PathBuf::from(common::expanduser("~/shared-okf-patterns"));
    let target_paths: Vec<PathBuf> = if !targets.is_empty() {
        targets.iter().map(PathBuf::from).collect()
    } else if std::env::current_dir()
        .map(|cwd| cwd.join("scripts").join("validate_patterns.py").is_file())
        .unwrap_or(false)
    {
        vec![std::env::current_dir().unwrap_or_default()]
    } else {
        vec![default_ce.clone()]
    };
    let repo_root: Option<PathBuf> = if let Some(raw) = repo_root_arg.as_deref() {
        Some(common::py_resolve_path(&common::expanduser(raw)))
    } else if target_paths.len() == 1
        && common::py_resolve_path(&common::expanduser(&target_paths[0].to_string_lossy())).is_dir()
    {
        Some(common::py_resolve_path(&common::expanduser(
            &target_paths[0].to_string_lossy(),
        )))
    } else if default_ce.is_dir() {
        Some(common::py_resolve_path(&default_ce.to_string_lossy()))
    } else {
        None
    };
    let vault_path = PathBuf::from(common::expanduser(&vault_arg));
    let vault_root: Option<PathBuf> = if vault_path.is_dir() {
        Some(common::py_resolve_path(&vault_path.to_string_lossy()))
    } else {
        None
    };
    let targets_value = Value::Array(
        target_paths
            .iter()
            .map(|p| common::path_marker(&p.to_string_lossy()))
            .collect(),
    );
    let report = match sanitize_check_rs::port::run_sanitize_check(
        targets_value,
        repo_root.map(|p| common::path_marker(&p.to_string_lossy())),
        vault_root.map(|p| common::path_marker(&p.to_string_lossy())),
        strict,
        fix,
    ) {
        Ok(report) => report,
        Err(_) => return None,
    };
    if as_json {
        println!("{}", common::py_json_dumps(&report, false, Some(2)));
    } else {
        let mode_str = if strict {
            "STRICT (DLP + Air-Gap + Link Graph)"
        } else {
            "STANDARD (DLP + Air-Gap)"
        };
        println!("{}", "=".repeat(72));
        println!("🛡️  Knowledge Compiler — Sanitize Check [{mode_str}]");
        println!("{}", "=".repeat(72));
        println!(
            "📂 Scanned Markdown Files : {}",
            report
                .get("scanned_files")
                .and_then(Value::as_u64)
                .unwrap_or(0)
        );
        let fixed_files = report
            .get("fixed_files")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if !fixed_files.is_empty() {
            let rewritten = report
                .get("rewritten_links")
                .and_then(Value::as_array)
                .map(|a| a.len())
                .unwrap_or(0);
            println!(
                "🔧 Rewrote Entity Links   : {rewritten} link(s) across {} file(s)",
                fixed_files.len()
            );
        }
        println!(
            "🚨 Total Violations       : {}",
            report
                .get("violation_count")
                .and_then(Value::as_u64)
                .unwrap_or(0)
        );
        let violations = report
            .get("violations")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if !violations.is_empty() {
            println!("{}", "-".repeat(72));
            for v in &violations {
                let cat = v.get("category").and_then(Value::as_str).unwrap_or("");
                let file = v.get("file").and_then(Value::as_str).unwrap_or("");
                let line = v.get("line").and_then(Value::as_i64).unwrap_or(0);
                let message = v.get("message").and_then(Value::as_str).unwrap_or("");
                println!("  ❌ [{cat}] {file}:{line} — {message}");
            }
            println!("{}", "=".repeat(72));
        } else {
            println!(
                "✅ PASSED: Zero DLP leaks, zero customer identifiers, and 100% link integrity!"
            );
            println!("{}", "=".repeat(72));
        }
    }
    let _ = json!(null);
    let ok = report.get("ok").and_then(Value::as_bool).unwrap_or(false);
    Some(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
