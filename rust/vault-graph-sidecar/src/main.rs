//! Native port of the `sidecars/vault_graph/server.py` UI sidecar entrypoint.
//!
//! Reads `ANTIGRAVITY_SIDECAR_WEB_PORT` (default 8765), resolves the default
//! vault the way `vault_graph.resolve_default_vault(None)` does, and serves the
//! graph visualizer through `vault-graph-rs` on 127.0.0.1 in sidecar mode.

mod server;

use std::path::{Path, PathBuf};

use serde_json::Value;
use vault_graph_rs::port::{expanduser, find_vault_root, path_exists};

fn init_default_vault(path: &Path) -> Result<(), String> {
    let target = Value::String(path.to_string_lossy().into_owned());
    let _ = init_vault_rs::port::init_vault(target, false, false, true, false)?;
    Ok(())
}

/// Port of `resolve_default_vault(None)` (`scripts/vault_graph.py:9390`).
fn resolve_default_vault() -> Result<PathBuf, String> {
    for key in ["KC_VAULT_PATH", "OBSIDIAN_VAULT_PATH"] {
        if let Ok(v) = std::env::var(key)
            && !v.is_empty()
        {
            let p = expanduser(&v);
            if !path_exists(&p) {
                init_default_vault(&p)?;
            }
            return Ok(find_vault_root(&p));
        }
    }
    for cand in ["~/knowledge-vault", "~/ObsidianVault"] {
        let p = expanduser(cand);
        if path_exists(&p) {
            return Ok(find_vault_root(&p));
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let resolved_cwd = find_vault_root(&cwd);
    if path_exists(&cwd.join("GEMINI.md")) || cwd.join("wiki").is_dir() {
        return Ok(resolved_cwd);
    }
    let default_vault = expanduser("~/ObsidianVault");
    init_default_vault(&default_vault)?;
    Ok(find_vault_root(&default_vault))
}

fn main() {
    let mut port: i64 = std::env::var("ANTIGRAVITY_SIDECAR_WEB_PORT")
        .ok()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or(8765);
    let mut vault_arg: Option<PathBuf> = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse::<i64>().unwrap_or(port);
                i += 1;
            }
            "--vault" if i + 1 < args.len() => {
                vault_arg = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    let vault_root = match vault_arg {
        Some(p) => find_vault_root(&p),
        None => match resolve_default_vault() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("vault-graph-sidecar: {e}");
                std::process::exit(1);
            }
        },
    };
    if let Err(e) = server::serve_vault_graph(vault_root, port, true, "127.0.0.1") {
        eprintln!("vault-graph-sidecar: {e}");
        std::process::exit(1);
    }
}
