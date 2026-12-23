//! Glue from the front door to `vault-graph-rs`.
//!
//! Handles the compiled-graph modes the app replay records: summary (default),
//! `--json` and `--export [PATH]`. Serving modes and argparse help/usage
//! errors return to the original, which owns the server and its usage text.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::ArgMatches;
use serde_json::Value;

use crate::common;

use vault_graph_rs::port::{
    build_vault_graph, expanduser, export_graph_html, find_vault_root, path_exists,
    pure_path_string, resolve_default_export_html_path,
};

enum ExportArg {
    None,
    Default,
    Path(String),
}

fn init_default_vault(path: &Path) -> Result<(), String> {
    let target = Value::String(path.to_string_lossy().into_owned());
    let _ = init_vault_rs::port::init_vault(target, false, false, true, false)?;
    Ok(())
}

fn expand_home(raw: &str) -> PathBuf {
    expanduser(raw)
}

fn resolve_default_vault(arg: Option<&str>) -> Result<PathBuf, String> {
    if let Some(a) = arg
        && !a.is_empty()
        && a != "."
    {
        let p = expand_home(a);
        return Ok(find_vault_root(&p));
    }
    for key in ["KC_VAULT_PATH", "OBSIDIAN_VAULT_PATH"] {
        if let Ok(v) = std::env::var(key)
            && !v.is_empty()
        {
            let p = expand_home(&v);
            if !path_exists(&p) {
                init_default_vault(&p)?;
            }
            return Ok(find_vault_root(&p));
        }
    }
    for cand in ["~/knowledge-vault", "~/ObsidianVault"] {
        let p = expand_home(cand);
        if path_exists(&p) {
            return Ok(find_vault_root(&p));
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if path_exists(&cwd.join("GEMINI.md")) || cwd.join("wiki").is_dir() {
        return Ok(find_vault_root(&cwd));
    }
    let default_vault = expand_home("~/ObsidianVault");
    init_default_vault(&default_vault)?;
    Ok(vault_graph_rs::port::find_vault_root(&default_vault))
}

pub fn run(_command: &str, _matches: &ArgMatches) -> ExitCode {
    let args: Vec<OsString> = common::after_command();
    let mut vault_arg: Option<String> = None;
    let mut export = ExportArg::None;
    let mut as_json = false;
    let mut i = 0usize;
    while i < args.len() {
        let word = common::os_str(&args[i]);
        if word == "--json" {
            as_json = true;
        } else if word == "--export" {
            if i + 1 < args.len() {
                let next = common::os_str(&args[i + 1]);
                if next.starts_with('-') && next != "-" {
                    export = ExportArg::Default;
                } else {
                    export = ExportArg::Path(next);
                    i += 1;
                }
            } else {
                export = ExportArg::Default;
            }
        } else if let Some(rest) = word.strip_prefix("--export=") {
            export = ExportArg::Path(rest.to_string());
        } else if word == "-h"
            || word == "--help"
            || word == "--serve"
            || word == "--sidecar"
            || word == "--host"
            || word == "--port"
            || word.starts_with("--host=")
            || word.starts_with("--port=")
            || word == "--"
            || word.starts_with('-')
        {
            return common::fallback();
        } else if vault_arg.is_none() {
            vault_arg = Some(word);
        } else {
            return common::fallback();
        }
        i += 1;
    }

    let vault_root = match resolve_default_vault(vault_arg.as_deref()) {
        Ok(p) => p,
        Err(_) => return common::fallback(),
    };
    let vault_marker = common::path_marker(&vault_root.to_string_lossy());

    match export {
        ExportArg::None => {
            let data = match build_vault_graph(vault_marker, None, false, false, false) {
                Ok(d) => d,
                Err(_) => return common::fallback(),
            };
            if as_json {
                println!("{}", common::py_json_dumps(&data, false, Some(2)));
            } else {
                let vault_path = data
                    .get("vaultPath")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let stats = data.get("stats").cloned().unwrap_or_else(|| Value::Null);
                let wiki = stats.get("wikiNotes").and_then(Value::as_i64).unwrap_or(0);
                let total = stats.get("totalFiles").and_then(Value::as_i64).unwrap_or(0);
                let edges = stats.get("totalEdges").and_then(Value::as_i64).unwrap_or(0);
                let orphans = stats
                    .get("orphanNotes")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                println!("{}", "=".repeat(60));
                println!("🌐 OKF v0.2 WebGL Vault Graph Topology Summary");
                println!("{}", "=".repeat(60));
                println!("📁 Vault Path : {vault_path}");
                println!("📚 Wiki Notes : {wiki} (Total MD: {total})");
                println!("🔗 Directed Edges : {edges}");
                println!("🏝️ Orphan Notes : {orphans}");
                println!(
                    "💡 Run with `--serve` (live web UI) or `--export graph.html` (standalone)."
                );
                println!("{}", "=".repeat(60));
            }
            ExitCode::SUCCESS
        }
        ExportArg::Default | ExportArg::Path(_) => {
            let target = match &export {
                ExportArg::Default => {
                    match resolve_default_export_html_path(
                        "Obsidian_Vault_WebGL_Graph.html".to_string(),
                    ) {
                        Ok(v) => v,
                        Err(_) => return common::fallback(),
                    }
                }
                ExportArg::Path(p) => {
                    Value::String(pure_path_string(p))
                }
                ExportArg::None => unreachable!(),
            };
            let res = match export_graph_html(vault_marker, Some(target), false) {
                Ok(v) => v,
                Err(_) => return common::fallback(),
            };
            let stats = res.get("stats").cloned().unwrap_or_else(|| Value::Null);
            let wiki = stats.get("wikiNotes").and_then(Value::as_i64).unwrap_or(0);
            let edges = stats.get("totalEdges").and_then(Value::as_i64).unwrap_or(0);
            let out_path = res
                .get("output_path")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            println!(
                "✅ Exported WebGL Vault Graph ({wiki} wiki notes, {edges} links) -> {out_path}"
            );
            ExitCode::SUCCESS
        }
    }
}
