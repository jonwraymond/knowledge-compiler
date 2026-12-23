//! Glue from the front door to `vault-hooks-rs`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::Value;

use crate::common;

fn run_impl() -> Option<ExitCode> {
    let args: Vec<OsString> = common::after_command();
    let mut positionals: Vec<String> = Vec::new();
    let mut hooks_group = "all".to_string();
    let mut scope = "auto".to_string();
    let mut plugin_dir: Option<String> = None;
    let mut config_dir: Option<String> = None;
    let mut vault_dir: Option<String> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--hooks" | "--scope" | "--plugin-dir" | "--config-dir" | "--vault" => {
                i += 1;
                if i >= args.len() {
                    return None;
                }
                let value = common::os_str(&args[i]);
                match word.as_str() {
                    "--hooks" => hooks_group = value,
                    "--scope" => scope = value,
                    "--plugin-dir" => plugin_dir = Some(value),
                    "--config-dir" => config_dir = Some(value),
                    _ => vault_dir = Some(value),
                }
            }
            "--json" => as_json = true,
            _ if word.starts_with("--hooks=") => hooks_group = word["--hooks=".len()..].to_string(),
            _ if word.starts_with("--scope=") => scope = word["--scope=".len()..].to_string(),
            _ if word.starts_with("--plugin-dir=") => {
                plugin_dir = Some(word["--plugin-dir=".len()..].to_string());
            }
            _ if word.starts_with("--config-dir=") => {
                config_dir = Some(word["--config-dir=".len()..].to_string());
            }
            _ if word.starts_with("--vault=") => {
                vault_dir = Some(word["--vault=".len()..].to_string());
            }
            _ if word.starts_with('-') && word != "-" => return None,
            _ => positionals.push(word),
        }
        i += 1;
    }
    if positionals.len() != 1 {
        return None;
    }
    let action = positionals.pop().unwrap();
    if !matches!(action.as_str(), "status" | "enable" | "disable") {
        return None;
    }
    if !matches!(hooks_group.as_str(), "all" | "sync" | "wikiskill") {
        return None;
    }
    if !matches!(scope.as_str(), "auto" | "plugin" | "user" | "workspace") {
        return None;
    }
    let plugin_value = plugin_dir.map(Value::String);
    let config_value = config_dir.map(Value::String);
    let vault_value = vault_dir.map(Value::String);
    let result = if action == "status" {
        vault_hooks_rs::port::get_hooks_status(plugin_value, config_value, None, vault_value)
    } else {
        vault_hooks_rs::port::set_hooks_state(
            action,
            hooks_group,
            scope,
            plugin_value,
            config_value,
            None,
            vault_value,
        )
    };
    let res = match result {
        Ok(res) => res,
        Err(_) => return None,
    };
    let success = res.get("success").and_then(Value::as_bool).unwrap_or(false);
    if as_json {
        println!("{}", common::py_json_dumps(&res, true, Some(2)));
    } else if !success {
        eprintln!(
            "Error: {}",
            res.get("error")
                .and_then(Value::as_str)
                .unwrap_or("Hook operation failed")
        );
    } else {
        println!(
            "Plugin hooks.json : {} ({})",
            res.get("plugin_hooks_file")
                .and_then(Value::as_str)
                .unwrap_or(""),
            if res
                .get("is_readonly_plugin")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                "read-only"
            } else {
                "writable"
            }
        );
        println!(
            "User hooks.json   : {}",
            res.get("user_hooks_file")
                .and_then(Value::as_str)
                .unwrap_or("")
        );
        if let Some(ws) = res.get("workspace_hooks_file").and_then(Value::as_str) {
            println!("Workspace hooks   : {ws}");
        }
        if let Some(hooks) = res.get("hooks").and_then(Value::as_object) {
            for (id, info) in hooks {
                let state_lbl = if info
                    .get("effective_enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    "ENABLED"
                } else {
                    "disabled"
                };
                let active_scope = info
                    .get("active_scope")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                println!("  - {id}: {state_lbl} (scope={active_scope})");
            }
        }
    }
    Some(if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    run_impl().unwrap_or_else(common::fallback)
}
