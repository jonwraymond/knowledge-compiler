//! Glue from the front door to `vault-query-rs`.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::{Value, json};

use crate::common;

fn resolve_vault(explicit: Option<&str>) -> PathBuf {
    if let Some(raw) = explicit {
        let raw = common::strip(raw);
        if raw.is_empty() {
            return PathBuf::from("/nonexistent_invalid_vault_path");
        }
        return common::py_resolve_path(raw);
    }
    for key in ["KC_VAULT_PATH", "OBSIDIAN_VAULT_PATH"] {
        if let Ok(value) = std::env::var(key) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return common::py_resolve_path(trimmed);
            }
        }
    }
    // No environment default: walk up from cwd looking for a wiki/ directory, else cwd.
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut cur = Some(cwd.as_path());
    while let Some(dir) = cur {
        if dir.join("wiki").is_dir() {
            return common::py_resolve_path(&dir.to_string_lossy());
        }
        cur = dir.parent();
    }
    common::py_resolve_path(&cwd.to_string_lossy())
}

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut query: Option<String> = None;
    let mut vault: Option<String> = None;
    let mut limit_raw: Option<String> = None;
    let mut include_raw = false;
    let mut check_duplicate = false;
    let mut federated = false;
    let mut patterns_path: Option<String> = None;
    let mut as_json = false;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--vault" | "--limit" | "--patterns-path" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                match word.as_str() {
                    "--vault" => vault = Some(value),
                    "--limit" => limit_raw = Some(value),
                    _ => patterns_path = Some(value),
                }
            }
            "--include-raw" => include_raw = true,
            "--check-duplicate" => check_duplicate = true,
            "--federated" => federated = true,
            "--json" => as_json = true,
            _ if word.starts_with("--vault=") => vault = Some(word["--vault=".len()..].to_string()),
            _ if word.starts_with("--limit=") => {
                limit_raw = Some(word["--limit=".len()..].to_string())
            }
            _ if word.starts_with("--patterns-path=") => {
                patterns_path = Some(word["--patterns-path=".len()..].to_string());
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    if positionals.len() > 1 {
        return None;
    }
    query = positionals.into_iter().next();
    let query = query.unwrap_or_default();
    let limit = match &limit_raw {
        Some(raw) => {
            let parsed = common::parse_py_int_saturating(raw)?;
            parsed.max(1)
        }
        None => 10,
    };

    if common::strip(&query).is_empty() {
        let err_msg = "Missing or empty search query.";
        if as_json {
            println!(
                "{}",
                common::py_json_dumps(&json!({"error": err_msg}), true, None)
            );
        } else {
            eprintln!("Error: {err_msg}");
        }
        return Some(ExitCode::from(2));
    }

    let vault_root = resolve_vault(vault.as_deref());
    if !common::vault_is_valid(&vault_root) {
        let err_msg = format!(
            "Invalid or nonexistent vault root (missing wiki/ directory): {}",
            vault_root.to_string_lossy()
        );
        if as_json {
            println!(
                "{}",
                common::py_json_dumps(
                    &json!({"error": err_msg, "vault": vault_root.to_string_lossy()}),
                    true,
                    None
                )
            );
        } else {
            eprintln!("Error: {err_msg}");
        }
        return Some(ExitCode::from(2));
    }

    let vault_value = Value::String(vault_root.to_string_lossy().into_owned());
    let query_value = Value::String(query.clone());

    if check_duplicate {
        let payload = match vault_query_rs::port::check_duplicate(vault_value, query_value, limit) {
            Ok(p) => p,
            Err(_) => return None,
        };
        if as_json {
            println!("{}", common::py_json_dumps(&payload, false, Some(2)));
        } else {
            println!(
                "Duplicate Check for {}: create_safety={}",
                common::py_repr_str(&query),
                payload
                    .get("create_safety")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            );
            if let Some(items) = payload.get("matches").and_then(Value::as_array) {
                for item in items {
                    let id = item.get("id").and_then(Value::as_str).unwrap_or("");
                    let title = item.get("title").and_then(Value::as_str).unwrap_or("");
                    let sim = item
                        .get("similarity")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0);
                    let bm25 = item
                        .get("bm25_score")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0);
                    let reason = item.get("reason").and_then(Value::as_str).unwrap_or("");
                    println!("  - [{id}] {title} (similarity={sim:.2}, bm25={bm25:.2}: {reason})");
                }
            }
        }
        return Some(ExitCode::SUCCESS);
    }

    if federated {
        let _ = patterns_path;
        return None;
    }

    let payload = match vault_query_rs::port::search_vault(
        vault_value,
        query_value,
        limit,
        include_raw,
        None,
    ) {
        Ok(p) => p,
        Err(_) => return None,
    };
    if as_json {
        println!("{}", common::py_json_dumps(&payload, false, Some(2)));
    } else {
        println!(
            "Vault Query {}: {} result(s)",
            common::py_repr_str(&query),
            payload
                .get("total_results")
                .and_then(Value::as_u64)
                .unwrap_or(0)
        );
        if let Some(items) = payload.get("results").and_then(Value::as_array) {
            for item in items {
                let untrusted = item
                    .get("untrusted")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let score = item.get("score").and_then(Value::as_f64).unwrap_or(0.0);
                if untrusted {
                    let excerpt = item.get("excerpt").and_then(Value::as_str).unwrap_or("");
                    println!("  - [UNTRUSTED RAW] (score={score:.4}) {excerpt}");
                } else {
                    let id = item.get("id").and_then(Value::as_str).unwrap_or("");
                    let title = item.get("title").and_then(Value::as_str).unwrap_or("");
                    let excerpt = item.get("excerpt").and_then(Value::as_str).unwrap_or("");
                    println!("  - [{id}] {title} (score={score:.4})\n    {excerpt}");
                }
            }
        }
    }
    Some(ExitCode::SUCCESS)
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
