//! Glue from the front door to `sync-patterns-rs`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::Value;

use crate::common;

fn marker_string(value: &Value) -> Option<String> {
    value
        .get("$path")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| value.as_str().map(str::to_string))
}

fn split_err(err: &str) -> (&str, &str) {
    err.split_once(": ").unwrap_or(("", err))
}

fn resolve_vault(vault_arg: Option<&str>) -> Option<PathBuf> {
    if let Some(raw) = vault_arg {
        return Some(common::py_resolve_path(raw));
    }
    let found = sync_patterns_rs::port::find_vault_root(None).ok()?;
    marker_string(&found).map(PathBuf::from)
}

fn cmd_audit(vault: Option<String>, as_json: bool) -> Option<ExitCode> {
    let root = resolve_vault(vault.as_deref())?;
    let root_str = root.to_string_lossy().into_owned();
    let res = sync_patterns_rs::port::audit_vault(common::path_marker(&root_str)).ok()?;
    if as_json {
        println!("{}", common::py_json_dumps(&res, true, Some(2)));
        return Some(ExitCode::SUCCESS);
    }
    let clean = res
        .get("clean")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let scrub = res
        .get("scrub_needed")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let blocked = res
        .get("blocked")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    println!("============================================================");
    println!("🔍 OKF Pattern Exchange Privacy & Sanitization Audit");
    println!("============================================================");
    println!("📁 Vault Root: {root_str}");
    println!("✅ Ready to Share ({} clean patterns):", clean.len());
    for item in clean.iter().take(15) {
        println!(
            "   • {} ({})",
            item.get("title").and_then(Value::as_str).unwrap_or(""),
            item.get("file").and_then(Value::as_str).unwrap_or("")
        );
    }
    if clean.len() > 15 {
        println!("   ... and {} more.", clean.len() - 15);
    }
    println!(
        "\n⚠️ Requires Scrubbing ({} patterns with customer references/paths):",
        scrub.len()
    );
    for item in &scrub {
        let reasons: Vec<String> = item
            .get("reasons")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        println!(
            "   • {}: {}",
            item.get("title").and_then(Value::as_str).unwrap_or(""),
            reasons.join("; ")
        );
    }
    if !blocked.is_empty() {
        println!("\n❌ Air-Gapped / Blocked ({} notes):", blocked.len());
        for item in &blocked {
            println!(
                "   • {}: {}",
                item.get("file").and_then(Value::as_str).unwrap_or(""),
                item.get("reason").and_then(Value::as_str).unwrap_or("")
            );
        }
    }
    println!("============================================================");
    Some(ExitCode::SUCCESS)
}

fn relative_display(path: &Path, root: &Path) -> Option<String> {
    path.strip_prefix(root)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
}

fn cmd_sanitize(file: String, output: Option<String>, vault: Option<String>) -> Option<ExitCode> {
    let root = resolve_vault(vault.as_deref())?;
    let root_str = root.to_string_lossy().into_owned();
    let file_path = common::py_resolve_path(&file);
    let content = std::fs::read_to_string(&file_path).ok()?;
    let result = sync_patterns_rs::port::sanitize_markdown(
        content,
        Some(common::path_marker(&root_str)),
        None,
        None,
    )
    .ok()?;
    let tuple = result.get("$tuple").and_then(Value::as_array)?;
    let sanitized = tuple
        .first()
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let notes = tuple
        .get(1)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let Some(output) = output else {
        println!("{sanitized}");
        return Some(ExitCode::SUCCESS);
    };
    let file_name = file_path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let input_rel = relative_display(&file_path, &root).unwrap_or_else(|| file_name.clone());
    let mut egress_violations = sync_patterns_rs::port::verify_pattern_egress_security(
        sanitized.clone(),
        Some(common::path_marker(&root_str)),
        input_rel,
    )
    .ok()?;
    let out_p = Path::new(&output).to_path_buf();
    let mut out_targets: Vec<String> = Vec::new();
    if let Some(name) = out_p.file_name() {
        out_targets.push(name.to_string_lossy().into_owned());
    }
    if let Some(stem) = out_p.file_stem() {
        out_targets.push(stem.to_string_lossy().into_owned());
    }
    for comp in out_p.components() {
        let text = comp.as_os_str().to_string_lossy().into_owned();
        if !text.is_empty() && !matches!(text.as_str(), "/" | "\\" | "." | "..") {
            out_targets.push(text);
        }
    }
    for target in out_targets {
        let violations = sync_patterns_rs::port::verify_pattern_egress_security(
            String::new(),
            Some(common::path_marker(&root_str)),
            target,
        )
        .ok()?;
        for v in violations {
            if !v.to_lowercase().contains("workstation path") && !egress_violations.contains(&v) {
                egress_violations.push(v);
            }
        }
    }
    if !egress_violations.is_empty() {
        eprintln!(
            "❌ Egress security check failed for '{file_name}':\n  - {}",
            egress_violations.join("\n  - ")
        );
        return Some(ExitCode::from(1));
    }
    let resolved_out = common::py_resolve_path(&output);
    if let Some(parent) = resolved_out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::write(&resolved_out, sanitized.as_bytes()).is_err() {
        return None;
    }
    println!(
        "✅ Sanitized file written to {} ({} redactions)",
        resolved_out.to_string_lossy(),
        notes.len()
    );
    Some(ExitCode::SUCCESS)
}

fn cmd_share(
    file: Option<String>,
    vault: Option<String>,
    repo_dir: Option<String>,
    dry_run: bool,
) -> Option<ExitCode> {
    let root = resolve_vault(vault.as_deref())?;
    let root_str = root.to_string_lossy().into_owned();
    let target = sync_patterns_rs::port::resolve_patterns_repo_dir(
        repo_dir.map(Value::String),
        Some(common::path_marker(&root_str)),
    )
    .ok()??;
    let target_str = marker_string(&target)?;
    let file = file?;
    let f_path = Path::new(&file);
    let pattern_path = if !f_path.is_absolute() && root.join(f_path).exists() {
        common::py_resolve_path(&root.join(f_path).to_string_lossy())
    } else {
        common::py_resolve_path(&file)
    };
    let res = sync_patterns_rs::port::share_pattern(
        common::path_marker(&pattern_path.to_string_lossy()),
        common::path_marker(&target_str),
        Some(common::path_marker(&root_str)),
        dry_run,
    );
    match res {
        Ok(res) => {
            println!(
                "✅ Successfully shared '{}' -> '{}'",
                res.get("source").and_then(Value::as_str).unwrap_or(""),
                res.get("destination").and_then(Value::as_str).unwrap_or("")
            );
            if let Some(notes) = res.get("scrub_notes").and_then(Value::as_array)
                && !notes.is_empty()
            {
                println!("   Applied Sanitization:");
                for n in notes {
                    if let Some(s) = n.as_str() {
                        println!("   - {s}");
                    }
                }
            }
            Some(ExitCode::SUCCESS)
        }
        Err(err) => {
            let (kind, message) = split_err(&err);
            if kind == "SecurityException" {
                eprintln!("🚨 Security Violation: {message}");
                Some(ExitCode::from(1))
            } else if matches!(kind, "ValueError" | "FileNotFoundError") {
                eprintln!("❌ Error: {message}");
                Some(ExitCode::from(1))
            } else {
                None
            }
        }
    }
}

fn cmd_init_repo(dir: String, no_git: bool) -> Option<ExitCode> {
    let res = sync_patterns_rs::port::init_patterns_repo(common::path_marker(&dir), !no_git);
    match res {
        Ok(_) => {
            println!("🚀 Initialized OKF v0.2 shared-okf-patterns repository at: {dir}");
            Some(ExitCode::SUCCESS)
        }
        Err(err) => {
            let (kind, message) = split_err(&err);
            if matches!(
                kind,
                "ValueError" | "FileNotFoundError" | "SecurityException"
            ) {
                if kind == "SecurityException" {
                    eprintln!("🚨 Security Violation: {message}");
                } else {
                    eprintln!("❌ Error: {message}");
                }
                Some(ExitCode::from(1))
            } else {
                None
            }
        }
    }
}

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    if args.is_empty() {
        return None;
    }
    let sub = common::os_str(&args[0]);
    let rest: Vec<OsString> = args[1..].to_vec();
    let mut vault: Option<String> = None;
    let mut repo_dir: Option<String> = None;
    let mut output: Option<String> = None;
    let mut as_json = false;
    let mut no_git = false;
    let mut dry_run = false;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        let word = common::os_str(&rest[i]);
        match word.as_str() {
            "--vault" | "--repo-dir" | "--target-repo" | "--patterns-repo" | "--output" | "-o" => {
                i += 1;
                if i >= rest.len() {
                    return None;
                }
                let value = common::os_str(&rest[i]);
                match word.as_str() {
                    "--vault" => vault = Some(value),
                    "--output" | "-o" => output = Some(value),
                    _ => repo_dir = Some(value),
                }
            }
            "--json" => as_json = true,
            "--no-git" => no_git = true,
            "--dry-run" => dry_run = true,
            _ if word.starts_with("--vault=") => {
                vault = Some(word["--vault=".len()..].to_string());
            }
            _ if word.starts_with("--repo-dir=") => {
                repo_dir = Some(word["--repo-dir=".len()..].to_string());
            }
            _ if word.starts_with("--output=") => {
                output = Some(word["--output=".len()..].to_string());
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    match sub.as_str() {
        "audit" => {
            if !positionals.is_empty() || output.is_some() || repo_dir.is_some() {
                return None;
            }
            cmd_audit(vault, as_json)
        }
        "sanitize" => {
            if positionals.len() != 1 || as_json || no_git || dry_run || repo_dir.is_some() {
                return None;
            }
            cmd_sanitize(positionals.pop().unwrap(), output, vault)
        }
        "share" => {
            if positionals.len() > 1 || as_json || no_git || output.is_some() {
                return None;
            }
            cmd_share(positionals.pop(), vault, repo_dir, dry_run)
        }
        "init-repo" => {
            if positionals.len() != 1
                || vault.is_some()
                || as_json
                || dry_run
                || output.is_some()
                || repo_dir.is_some()
            {
                return None;
            }
            cmd_init_repo(positionals.pop().unwrap(), no_git)
        }
        "pull" => None,
        _ => None,
    }
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
