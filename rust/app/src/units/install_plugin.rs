//! Glue from the front door to `install-plugin-rs`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::Value;

use crate::common;

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut target_dir: Option<String> = None;
    let mut sync_repo_bundle = false;
    let mut enable_hooks: Option<String> = None;
    let mut disable_hooks: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--target-dir" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                target_dir = Some(common::os_str(&args[i]));
            }
            "--sync-repo-bundle" => sync_repo_bundle = true,
            "--enable-hooks" => {
                if i + 1 < args.len() && !common::os_str(&args[i + 1]).starts_with('-') {
                    i += 1;
                    enable_hooks = Some(common::os_str(&args[i]));
                } else {
                    enable_hooks = Some("all".to_string());
                }
            }
            "--disable-hooks" => {
                if i + 1 < args.len() && !common::os_str(&args[i + 1]).starts_with('-') {
                    i += 1;
                    disable_hooks = Some(common::os_str(&args[i]));
                } else {
                    disable_hooks = Some("all".to_string());
                }
            }
            _ if word.starts_with("--target-dir=") => {
                target_dir = Some(word["--target-dir=".len()..].to_string());
            }
            _ if word.starts_with("--enable-hooks=") => {
                enable_hooks = Some(word["--enable-hooks=".len()..].to_string());
            }
            _ if word.starts_with("--disable-hooks=") => {
                disable_hooks = Some(word["--disable-hooks=".len()..].to_string());
            }
            _ => return None,
        }
        i += 1;
    }
    if sync_repo_bundle || (enable_hooks.is_some() && disable_hooks.is_some()) {
        return None;
    }
    for value in [enable_hooks.as_deref(), disable_hooks.as_deref()]
        .into_iter()
        .flatten()
    {
        if !matches!(value, "all" | "sync" | "wikiskill") {
            return None;
        }
    }
    if disable_hooks.is_some() {
        return None;
    }
    let result = match install_plugin_rs::port::install_global_plugin(
        None,
        target_dir.map(|t| common::path_marker(&t)),
        None,
        true,
        enable_hooks.map(Value::String),
        disable_hooks.map(Value::String),
    ) {
        Ok(v) => v,
        Err(_) => return None,
    };
    let det = result.get("detection").cloned().unwrap_or(Value::Null);
    let truthy = |key: &str| -> bool {
        det.get(key)
            .map(|v| match v {
                Value::Bool(b) => *b,
                Value::Null => false,
                Value::String(s) => !s.is_empty(),
                Value::Array(a) => !a.is_empty(),
                Value::Object(o) => !o.is_empty(),
                Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
            })
            .unwrap_or(false)
    };
    let mut harnesses: Vec<&str> = Vec::new();
    if truthy("antigravity_cli") {
        harnesses.push("Host CLI");
    }
    if truthy("antigravity") {
        harnesses.push("Antigravity");
    }
    if harnesses.is_empty() {
        harnesses.push("Default (~/.gemini/config)");
    }
    let join_strings = |key: &str| -> String {
        result
            .get(key)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };
    println!("============================================================");
    println!(" Knowledge Compiler — Global Plugin Installer (v1.3.2)");
    println!("============================================================");
    println!(" Detected Harnesses : {}", harnesses.join(", "));
    println!(
        " Plugin Directory   : {}",
        result
            .get("plugin_dir")
            .and_then(Value::as_str)
            .unwrap_or("")
    );
    println!(" Installed Skills   : {}", join_strings("copied_skills"));
    println!(" Installed Scripts  : {}", join_strings("copied_scripts"));
    println!("============================================================");
    Some(ExitCode::SUCCESS)
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
