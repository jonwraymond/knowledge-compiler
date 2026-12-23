//! Glue from the front door to `extract-source-rs`.

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::Value;

use crate::common;

fn marker_string(value: &Value) -> Option<String> {
    if let Some(s) = value.get("$path").and_then(Value::as_str) {
        return Some(s.to_string());
    }
    value.as_str().map(str::to_string)
}

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut target = "raw".to_string();
    let mut vault_arg: Option<String> = None;
    let mut force = false;
    let mut rebuild_cache = false;
    let mut max_rows: Option<i64> = None;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--vault" | "--max-rows" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                if word == "--vault" {
                    vault_arg = Some(value);
                } else {
                    max_rows = Some(common::parse_py_int_saturating(&value)?);
                }
            }
            "--force" => force = true,
            "--rebuild-cache" => rebuild_cache = true,
            _ if word.starts_with("--vault=") => {
                vault_arg = Some(word["--vault=".len()..].to_string());
            }
            _ if word.starts_with("--max-rows=") => {
                max_rows = Some(common::parse_py_int_saturating(
                    &word["--max-rows=".len()..],
                )?);
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    if positionals.len() > 1 {
        return None;
    }
    if let Some(value) = positionals.into_iter().next() {
        target = value;
    }
    let vault_root = match extract_source_rs::port::find_vault_root(vault_arg.map(Value::String)) {
        Ok(v) => v,
        Err(_) => return None,
    };
    let vault_display = marker_string(&vault_root)?;
    println!("[*] Target Knowledge Compiler Vault: {vault_display}");
    if rebuild_cache {
        if extract_source_rs::port::rebuild_cache(vault_root).is_err() {
            return None;
        }
        return Some(ExitCode::SUCCESS);
    }
    let mut success = true;
    if target.starts_with("http://") || target.starts_with("https://") {
        match extract_source_rs::port::extract_url(target.clone(), vault_root, force) {
            Ok(v) => success = v,
            Err(_) => return None,
        }
    } else if target == "raw" || target == "all" {
        if extract_source_rs::port::scan_raw_directory(vault_root, force, max_rows).is_err() {
            return None;
        }
    } else {
        let mut target_path = common::py_resolve_path(&target);
        if !target_path.exists() {
            let raw_target = Path::new(&vault_display).join("raw").join(&target);
            if raw_target.exists() {
                target_path = raw_target;
            } else {
                eprintln!("[!] Target not found: {target}");
                return Some(ExitCode::from(1));
            }
        }
        if target_path.is_dir() {
            if extract_source_rs::port::scan_raw_directory(vault_root, force, max_rows).is_err() {
                return None;
            }
        } else {
            let suffix = target_path
                .extension()
                .map(|s| format!(".{}", s.to_string_lossy().to_lowercase()))
                .unwrap_or_default();
            let target_marker = common::path_marker(&target_path.to_string_lossy());
            let result = match suffix.as_str() {
                ".pptx" => extract_source_rs::port::extract_pptx(target_marker, vault_root, force),
                ".pdf" => extract_source_rs::port::extract_pdf(target_marker, vault_root, force),
                ".docx" => extract_source_rs::port::extract_docx(target_marker, vault_root, force),
                ".xlsx" | ".xls" => extract_source_rs::port::extract_xlsx(
                    target_marker,
                    vault_root,
                    force,
                    max_rows,
                ),
                ".csv" => {
                    extract_source_rs::port::extract_csv(target_marker, vault_root, force, max_rows)
                }
                ".md" | ".txt" => {
                    let name = target_path
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    println!("[✓] Target is already plain text: {name}");
                    return Some(ExitCode::SUCCESS);
                }
                _ => {
                    eprintln!("[!] Unsupported file extension: {suffix}");
                    return Some(ExitCode::from(1));
                }
            };
            match result {
                Ok(v) => success = v.as_bool().unwrap_or(false),
                Err(_) => return None,
            }
        }
    }
    Some(if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
