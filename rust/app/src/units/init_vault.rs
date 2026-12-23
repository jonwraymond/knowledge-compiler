//! Glue from the front door to `init-vault-rs`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::{Value, json};

use crate::common;

const SUCCESS_BANNER: &str = "\
🚀 OKF v0.3 Knowledge Compiler Vault initialized at: {target}

📁 Created Directory Hierarchy:
  ├── raw/               (Immutable sources)
  │   └── assets/        (Extracted diagrams & raster media)
  ├── wiki/              (Structured knowledge graph)
  │   ├── sources/       (Distilled source summaries)
  │   ├── entities/      (Account, tool, product dossiers)
  │   ├── concepts/      (Architectural deep-dives)
  │   └── synthesis/     (Cross-cutting analyses)
  ├── bases/             (Native Obsidian .base dynamic views)
  ├── GEMINI.md          (Vault schema & compiler protocol)
  ├── index.md           (Master catalog index)
  └── log.md             (Chronological audit log)";

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    let args: Vec<OsString> = common::after_command();
    let mut target = OsString::from(".");
    let mut force = false;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        match word.as_str() {
            "--target" | "-t" => {
                i += 1;
                if i >= args.len() {
                    return common::fallback();
                }
                target = args[i].clone();
            }
            "--force" | "-f" => force = true,
            "--json" => as_json = true,
            _ if word.starts_with("--target=") => {
                target = OsString::from(&word["--target=".len()..]);
            }
            _ => return common::fallback(),
        }
        i += 1;
    }
    let result = match init_vault_rs::port::init_vault(
        Value::String(common::os_str(&target)),
        force,
        as_json,
        false,
        false,
    ) {
        Ok(result) => result,
        Err(_) => return common::fallback(),
    };
    let success = result
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if as_json {
        println!("{}", common::py_json_dumps(&result, true, Some(2)));
    } else if success {
        let path = result
            .get("target_path")
            .and_then(Value::as_str)
            .unwrap_or("");
        println!("{}", SUCCESS_BANNER.replace("{target}", path));
    } else {
        let errors: Vec<String> = result
            .get("errors")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        eprintln!("❌ Error initializing vault: {}", errors.join(", "));
    }
    let _ = json!(null);
    if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
