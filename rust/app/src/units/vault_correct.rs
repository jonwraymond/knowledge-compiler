//! Glue from the front door to `vault-correct-rs`.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::{Value, json};

use crate::common;

fn marker_to_path(value: &Value) -> Option<PathBuf> {
    value
        .get("$path")
        .and_then(Value::as_str)
        .map(PathBuf::from)
}

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut fact: Option<String> = None;
    let mut stale: Option<String> = None;
    let mut target: Option<String> = None;
    let mut replacement: Option<String> = None;
    let mut vault_path: Option<String> = None;
    let mut apply = false;
    let mut dry_run = false;
    let mut auto = false;
    let mut as_json = false;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--stale" | "-s" | "--target" | "-t" | "--replacement" | "-r" | "--vault-path"
            | "-p" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                match word.as_str() {
                    "--stale" | "-s" => stale = Some(value),
                    "--target" | "-t" => target = Some(value),
                    "--replacement" | "-r" => replacement = Some(value),
                    _ => vault_path = Some(value),
                }
            }
            "--apply" => apply = true,
            "--dry-run" | "-n" => dry_run = true,
            "--auto" => auto = true,
            "--json" => as_json = true,
            _ if word.starts_with("--stale=") => stale = Some(word["--stale=".len()..].to_string()),
            _ if word.starts_with("--target=") => {
                target = Some(word["--target=".len()..].to_string())
            }
            _ if word.starts_with("--replacement=") => {
                replacement = Some(word["--replacement=".len()..].to_string());
            }
            _ if word.starts_with("--vault-path=") => {
                vault_path = Some(word["--vault-path=".len()..].to_string());
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    if positionals.len() > 1 {
        return None;
    }
    fact = positionals.into_iter().next();
    let fact = match fact {
        Some(f) if !f.trim().is_empty() => f,
        _ => return None,
    };
    let vault_root: PathBuf = if let Some(raw) = vault_path.as_deref() {
        common::py_resolve_path(raw)
    } else {
        let found = match vault_correct_rs::port::find_vault_root(None) {
            Ok(v) => v,
            Err(_) => return None,
        };
        match marker_to_path(&found) {
            Some(p) => p,
            None => return None,
        }
    };
    let root_str = vault_root.to_string_lossy().into_owned();
    let valid = vault_root.is_dir() && vault_root.join("wiki").is_dir();
    if !valid {
        let msg = format!("Vault path does not exist or is missing wiki/ directory: {root_str}");
        let payload = json!({
            "vault_path": root_str,
            "fact": fact,
            "stale_claim": stale,
            "dry_run": true,
            "applied": false,
            "errors": [msg],
        });
        if as_json {
            println!("{}", common::py_json_dumps(&payload, true, Some(2)));
        } else {
            eprintln!("Error: {msg}");
        }
        return Some(ExitCode::from(2));
    }
    let is_apply = apply && !dry_run;
    if is_apply
        && stale
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
    {
        let msg = "Explicit stale_claim (--stale) is required when passing --apply.";
        let payload = json!({
            "vault_path": root_str,
            "fact": fact,
            "stale_claim": stale,
            "dry_run": false,
            "applied": false,
            "errors": [msg],
        });
        if as_json {
            println!("{}", common::py_json_dumps(&payload, true, Some(2)));
        } else {
            eprintln!("Error: {msg}");
        }
        return Some(ExitCode::from(2));
    }
    let results = match vault_correct_rs::port::execute_vault_correction(
        common::path_marker(&root_str),
        Value::String(fact.clone()),
        stale,
        target,
        Some(!is_apply),
        Some(auto),
        replacement,
        Some(is_apply),
    ) {
        Ok(v) => v,
        Err(_) => return None,
    };
    let errors: Vec<String> = results
        .get("errors")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let cas_conflict = results
        .get("cas_conflict")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let exit_code: u8 = if cas_conflict {
        2
    } else if !errors.is_empty() {
        1
    } else {
        0
    };
    if as_json {
        println!("{}", common::py_json_dumps(&results, true, Some(2)));
        return Some(ExitCode::from(exit_code));
    }
    let mode_label = if is_apply && exit_code == 0 {
        "APPLIED"
    } else {
        "PLAN / DIFF PREVIEW"
    };
    println!("\n🔍 OKF v0.2 Vault Correction Sweep ({mode_label})");
    println!("📁 Vault: {root_str}");
    println!("📌 Corrected Fact: \"{fact}\"\n");
    let auth = results
        .get("authoritative_updated")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let rest = results
        .get("restatements_refactored")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let hist = results
        .get("historical_preserved")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !auth.is_empty() {
        println!("  AUTHORITATIVE (Source of Truth):");
        for au in &auth {
            let rel = au.get("rel_path").and_then(Value::as_str).unwrap_or("");
            let status = au.get("status").and_then(Value::as_str).unwrap_or("");
            println!("    ✓ {rel}  ← {status}");
        }
    }
    if !rest.is_empty() {
        println!("\n  RESTATEMENTS (Refactored to Wikilinks):");
        for rf in &rest {
            let rel = rf.get("rel_path").and_then(Value::as_str).unwrap_or("");
            let repl = rf.get("replacements").and_then(Value::as_i64).unwrap_or(0);
            let status = rf.get("status").and_then(Value::as_str).unwrap_or("");
            println!("    🔗 {rel}  → {repl} assertion(s) ({status})");
        }
    }
    if !hist.is_empty() {
        println!("\n  HISTORICAL RECORDS ({} notes preserved):", hist.len());
        for hp in hist.iter().take(5) {
            let rel = hp.get("rel_path").and_then(Value::as_str).unwrap_or("");
            let reason = hp.get("reason").and_then(Value::as_str).unwrap_or("");
            println!("    ✋ {rel}  ({reason})");
        }
        if hist.len() > 5 {
            println!("    ... and {} more historical notes.", hist.len() - 5);
        }
    }
    let diffs = results
        .get("diffs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !diffs.is_empty() && !is_apply {
        println!("\n  PLANNED DIFFS:");
        for d in &diffs {
            if let Some(text) = d.get("diff").and_then(Value::as_str)
                && !text.is_empty()
            {
                println!("{}", text.trim_end());
            }
        }
    }
    let warnings: Vec<String> = results
        .get("warnings")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if !warnings.is_empty() {
        println!("\n  ⚠️ WARNINGS:");
        for w in &warnings {
            println!("    • {w}");
        }
    }
    if !errors.is_empty() {
        println!("\n  ❌ ERRORS:");
        for e in &errors {
            println!("    • {e}");
        }
    }
    println!(
        "\n📊 Summary: {} authoritative, {} restatements, {} historical notes preserved.",
        auth.len(),
        rest.len(),
        hist.len()
    );
    if !is_apply && exit_code == 0 {
        println!(
            "Plan preview completed (0 files modified). Re-run with --apply to write changes."
        );
    }
    Some(if exit_code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(exit_code)
    })
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
