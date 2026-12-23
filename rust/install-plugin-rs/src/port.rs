//! The Rust port of `scripts/install_plugin.py`.
//!
//! The signatures mirror the source; after changing one, run `rust-anything
//! refresh` to regenerate the bindings. `rust-anything diff` checks behavior
//! against what the source recorded.
//!
//! `main` stays in Python (a command-line entry point). The private helpers
//! (`_cross_platform_hook_cmd` and the module constants) are ported beside the
//! public functions. `repo_root`, `target_plugin_dir` and `home_dir` are
//! `Path` arguments the source calls methods on directly: a recorded string
//! argument raises `AttributeError`, exactly as the original does; the success
//! paths are proven value-by-value by `kc_verify_install_plugin.py`, which
//! passes real `Path` objects through the bridge.
//!
//! The source imports `vault_hooks` inside `install_global_plugin` to report
//! and toggle hook state. The hook helpers are ported here, unchanged from
//! `rust/vault-hooks-rs/src/port.rs` (`resolve_user_config_dir`,
//! `get_hooks_status`, `set_hooks_state` and their private helpers): the two
//! crates are both PyO3 libraries and cannot link each other.

#![forbid(unsafe_code)]

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use kc_vault_shared::pypath::{
    marker_path, path_from_any, path_marker, pure_path_string, py_home_dir, py_resolve,
};
use kc_vault_shared::pystr::{py_json_ascii_string, py_truthy};
use kc_vault_shared::pytext::py_strip;
use serde_json::{Map, Value, json};

const GLOBAL_PLUGIN_REL: &str = ".agent/plugins/knowledge-compiler";
const LEGACY_HARNESS_KEY: &str = "antigravity_cli";
const SHARED_CLOUD_PREFIXES: [&str; 2] = ["/mnt/shared/cloud/", "/Volumes/shared/cloud/"];
/// `os.O_NOFOLLOW` on Linux (0o400000).
const O_NOFOLLOW: i32 = 0o400000;

const LOGO_SVG: &str = concat!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\" width=\"64\" height=\"64\" fill=\"none\">\n",
    "  <rect width=\"64\" height=\"64\" rx=\"14\" fill=\"#0B1120\"/>\n",
    "  <g stroke=\"#334155\" stroke-width=\"2\" stroke-linecap=\"round\">\n",
    "    <line x1=\"32\" y1=\"32\" x2=\"16\" y2=\"18\"/>\n",
    "    <line x1=\"32\" y1=\"32\" x2=\"48\" y2=\"18\"/>\n",
    "    <line x1=\"32\" y1=\"32\" x2=\"16\" y2=\"46\"/>\n",
    "    <line x1=\"32\" y1=\"32\" x2=\"48\" y2=\"46\"/>\n",
    "    <line x1=\"16\" y1=\"18\" x2=\"48\" y2=\"18\" stroke-dasharray=\"3 3\"/>\n",
    "    <line x1=\"16\" y1=\"46\" x2=\"48\" y2=\"46\" stroke-dasharray=\"3 3\"/>\n",
    "  </g>\n",
    "  <circle cx=\"16\" cy=\"18\" r=\"6\" fill=\"#4285F4\"/>\n",
    "  <circle cx=\"48\" cy=\"18\" r=\"6\" fill=\"#10B981\"/>\n",
    "  <circle cx=\"16\" cy=\"46\" r=\"6\" fill=\"#F59E0B\"/>\n",
    "  <circle cx=\"48\" cy=\"46\" r=\"6\" fill=\"#A855F7\"/>\n",
    "  <circle cx=\"32\" cy=\"32\" r=\"9\" fill=\"#38BDF8\" stroke=\"#0B1120\" stroke-width=\"2.5\"/>\n",
    "</svg>\n",
);

/// `_cross_platform_hook_cmd`.
fn cross_platform_hook_cmd(script_rel: &str) -> String {
    format!(
        "python3 -X utf8 -B {script_rel} || py -3 -X utf8 -B {script_rel} || python -X utf8 -B {script_rel} || exit 0"
    )
}

fn plugin_manifest() -> Value {
    let mut author = Map::new();
    author.insert("name".to_string(), json!("Google LLC"));
    let mut out = Map::new();
    out.insert(
        "$schema".to_string(),
        json!("https://agent-plugins.org/schemas/1.0.0/plugin.schema.json"),
    );
    out.insert("name".to_string(), json!("knowledge-compiler"));
    out.insert("displayName".to_string(), json!("Knowledge Compiler"));
    out.insert("version".to_string(), json!("1.3.2"));
    out.insert(
        "description".to_string(),
        json!(
            "Compile PDFs, slides, docs, and agent sessions into a local Open Knowledge Format (OKF v0.3) Markdown wiki with a 2D/3D WebGL graph and linter."
        ),
    );
    out.insert("category".to_string(), json!("productivity"));
    out.insert("logo".to_string(), json!("assets/logo.svg"));
    out.insert("author".to_string(), Value::Object(author));
    out.insert("license".to_string(), json!("Apache-2.0"));
    out.insert(
        "homepage".to_string(),
        json!("https://github.com/GoogleCloudPlatform/knowledge-compiler"),
    );
    out.insert(
        "repository".to_string(),
        json!("https://github.com/GoogleCloudPlatform/knowledge-compiler"),
    );
    out.insert(
        "keywords".to_string(),
        json!([
            "knowledge-compiler",
            "open-knowledge-format",
            "okf",
            "llm-wiki",
            "context-engineering",
            "knowledge-graph",
            "obsidian",
            "wikiskill",
            "agent-memory",
            "markdown",
            "google-cloud",
        ]),
    );
    out.insert(
        "suggestedPrompts".to_string(),
        json!([
            "Initialize an OKF v0.3 knowledge vault in ./vault and compile the current session into it",
            "Ingest a PDF, slide deck, or markdown folder into my knowledge vault and update index.md",
            "Audit my knowledge vault for broken wikilinks, frontmatter errors, and orphan notes",
        ]),
    );
    Value::Object(out)
}

fn command_entry(command: &str, timeout: i64) -> Value {
    let mut out = Map::new();
    out.insert("type".to_string(), json!("command"));
    out.insert("command".to_string(), json!(command));
    out.insert("timeout".to_string(), json!(timeout));
    Value::Object(out)
}

/// `REPO_HOOKS_CONFIG`.
fn repo_hooks_config() -> Value {
    let mut out = Map::new();
    let session_cmd = cross_platform_hook_cmd("scripts/hooks/session_sync.py");
    let mut session = Map::new();
    session.insert("enabled".to_string(), json!(false));
    session.insert(
        "SessionStart".to_string(),
        json!([command_entry(&session_cmd, 15)]),
    );
    session.insert(
        "PreInvocation".to_string(),
        json!([command_entry(&session_cmd, 15)]),
    );
    out.insert("vault-session-start".to_string(), Value::Object(session));

    let stop_cmd = cross_platform_hook_cmd("scripts/hooks/auto_sync_vault.py");
    let mut stop = Map::new();
    stop.insert("enabled".to_string(), json!(false));
    stop.insert("Stop".to_string(), json!([command_entry(&stop_cmd, 15)]));
    out.insert("vault-stop-hook".to_string(), Value::Object(stop));

    let log_cmd = cross_platform_hook_cmd("scripts/hooks/log_tool_failure.py");
    let mut post = Map::new();
    post.insert("matcher".to_string(), json!(".*"));
    post.insert("hooks".to_string(), json!([command_entry(&log_cmd, 10)]));
    let mut recorder = Map::new();
    recorder.insert("enabled".to_string(), json!(false));
    recorder.insert("PostToolUse".to_string(), json!([Value::Object(post)]));
    out.insert(
        "wikiskill-error-recorder".to_string(),
        Value::Object(recorder),
    );
    Value::Object(out)
}

/// `GLOBAL_HOOKS_CONFIG`.
fn global_hooks_config() -> Value {
    let session_cmd =
        format!("python3 -X utf8 -B ~/{GLOBAL_PLUGIN_REL}/scripts/hooks/session_sync.py || exit 0");
    let stop_cmd = format!(
        "python3 -X utf8 -B ~/{GLOBAL_PLUGIN_REL}/scripts/hooks/auto_sync_vault.py || exit 0"
    );
    let log_cmd = format!(
        "python3 -X utf8 -B ~/{GLOBAL_PLUGIN_REL}/scripts/hooks/log_tool_failure.py || exit 0"
    );
    let mut out = Map::new();
    let mut session = Map::new();
    session.insert("enabled".to_string(), json!(false));
    session.insert(
        "SessionStart".to_string(),
        json!([command_entry(&session_cmd, 15)]),
    );
    session.insert(
        "PreInvocation".to_string(),
        json!([command_entry(&session_cmd, 15)]),
    );
    out.insert("vault-session-start".to_string(), Value::Object(session));

    let mut stop = Map::new();
    stop.insert("enabled".to_string(), json!(false));
    stop.insert("Stop".to_string(), json!([command_entry(&stop_cmd, 15)]));
    out.insert("vault-stop-hook".to_string(), Value::Object(stop));

    let mut post = Map::new();
    post.insert("matcher".to_string(), json!(".*"));
    post.insert("hooks".to_string(), json!([command_entry(&log_cmd, 10)]));
    let mut recorder = Map::new();
    recorder.insert("enabled".to_string(), json!(false));
    recorder.insert("PostToolUse".to_string(), json!([Value::Object(post)]));
    out.insert(
        "wikiskill-error-recorder".to_string(),
        Value::Object(recorder),
    );
    Value::Object(out)
}

fn sidecar_manifest(description: &str) -> Value {
    let mut view = Map::new();
    view.insert("path".to_string(), json!("/"));
    view.insert(
        "entrypoint".to_string(),
        json!("SIDECAR_UI_ENTRYPOINT_AUX_PANE"),
    );
    view.insert("title".to_string(), json!("Vault WebGL Graph"));
    let mut ui_config = Map::new();
    ui_config.insert("display_name".to_string(), json!("Vault WebGL Graph"));
    ui_config.insert("views".to_string(), json!([Value::Object(view)]));
    let mut out = Map::new();
    out.insert("command".to_string(), json!("node"));
    out.insert("args".to_string(), json!(["launcher.mjs"]));
    out.insert("restart_policy".to_string(), json!("always"));
    out.insert("display_name".to_string(), json!("Knowledge Graph"));
    out.insert("description".to_string(), json!(description));
    out.insert("has_web_ui".to_string(), json!(true));
    out.insert("ui_config".to_string(), Value::Object(ui_config));
    Value::Object(out)
}

/// The embedded sidecar `server.py` both install paths write.
fn sidecar_server_code() -> String {
    [
        "#!/usr/bin/env python3\n",
        "# Copyright 2026 Google LLC\n",
        "#\n",
        "# Licensed under the Apache License, Version 2.0 (the \"License\");\n",
        "# you may not use this file except in compliance with the License.\n",
        "# You may obtain a copy of the License at\n",
        "#\n",
        "#     http://www.apache.org/licenses/LICENSE-2.0\n",
        "#\n",
        "# Unless required by applicable law or agreed to in writing, software\n",
        "# distributed under the License is distributed on an \"AS IS\" BASIS,\n",
        "# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n",
        "# See the License for the specific language governing permissions and\n",
        "# limitations under the License.\n",
        "\"\"\"UI Sidecar entrypoint for the Knowledge Compiler WebGL Graph Visualizer.\"\"\"\n",
        "from __future__ import annotations\n",
        "import os\n",
        "import sys\n",
        "from pathlib import Path\n\n",
        "_plugin_scripts = Path(os.path.abspath(__file__)).parents[2] / 'scripts'\n",
        "if _plugin_scripts.is_dir() and str(_plugin_scripts) not in sys.path:\n",
        "    sys.path.insert(0, str(_plugin_scripts))\n\n",
        "import vault_graph  # noqa: E402\n\n",
        "if __name__ == '__main__':\n",
        "    for _stream in (sys.stdout, sys.stderr):\n",
        "        if hasattr(_stream, 'reconfigure'):\n",
        "            try:\n",
        "                _stream.reconfigure(encoding='utf-8', errors='replace')\n",
        "            except Exception:\n",
        "                pass\n",
        "    port = int(os.environ.get('ANTIGRAVITY_SIDECAR_WEB_PORT', '8765'))\n",
        "    vault = vault_graph.resolve_default_vault(None)\n",
        "    vault_graph.serve_vault_graph(vault, port=port, sidecar_mode=True)\n",
    ]
    .concat()
}

// ---------------------------------------------------------------------------
// pathlib / shutil / json helpers
// ---------------------------------------------------------------------------

fn path_text(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

fn as_posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn os_error(errno: i32, path: &str) -> String {
    let (class, text) = match errno {
        2 => ("FileNotFoundError", "No such file or directory"),
        13 => ("PermissionError", "Permission denied"),
        17 => ("FileExistsError", "File exists"),
        20 => ("NotADirectoryError", "Not a directory"),
        21 => ("IsADirectoryError", "Is a directory"),
        28 => ("OSError", "No space left on device"),
        30 => ("OSError", "Read-only file system"),
        40 => ("OSError", "Too many levels of symbolic links"),
        _ => ("OSError", "I/O error"),
    };
    format!("{class}: [Errno {errno}] {text}: '{path}'")
}

fn io_error(err: &std::io::Error, path: &str) -> String {
    os_error(err.raw_os_error().unwrap_or(0), path)
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|md| md.file_type().is_symlink())
        .unwrap_or(false)
}

fn exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}

fn is_dir(path: &Path) -> bool {
    fs::metadata(path).map(|md| md.is_dir()).unwrap_or(false)
}

fn is_file(path: &Path) -> bool {
    fs::metadata(path).map(|md| md.is_file()).unwrap_or(false)
}

/// `value.<method>()` on a `Path`-annotated argument.
fn path_method(value: &Value, method: &str) -> Result<PathBuf, String> {
    match marker_path(value) {
        Some(path) => Ok(path),
        None => Err(format!(
            "AttributeError: '{}' object has no attribute '{}'",
            kc_vault_shared::pypath::py_type_name(value),
            method
        )),
    }
}

/// `Path(value)` where the source builds a Path from a `str` or `Path`.
fn path_of(value: &Value) -> Result<PathBuf, String> {
    path_from_any(value)
}

fn read_uid_line(field: usize) -> Option<u32> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    text.lines().find_map(|line| {
        line.strip_prefix("Uid:")
            .and_then(|rest| rest.split_whitespace().nth(field))
            .and_then(|s| s.parse::<u32>().ok())
    })
}

fn passwd_home_for_user(user: &str) -> Option<String> {
    let text = fs::read_to_string("/etc/passwd").ok()?;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() > 5 && fields[0] == user {
            return Some(fields[5].to_string());
        }
    }
    None
}

fn passwd_home_for_uid(uid: u32) -> Option<String> {
    let text = fs::read_to_string("/etc/passwd").ok()?;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() > 5 && fields[2].parse::<u32>().ok() == Some(uid) {
            return Some(fields[5].to_string());
        }
    }
    None
}

/// `Path(path).expanduser()`.
fn expanduser(path: &Path) -> Result<PathBuf, String> {
    let s = pure_path_string(&path.to_string_lossy());
    if !s.starts_with('~') {
        return Ok(PathBuf::from(s));
    }
    let (user, rest) = match s.find('/') {
        Some(index) => (s[1..index].to_string(), s[index..].to_string()),
        None => (s[1..].to_string(), String::new()),
    };
    if user.is_empty() {
        if let Ok(home) = std::env::var("HOME") {
            return Ok(PathBuf::from(format!("{home}{rest}")));
        }
        return match read_uid_line(0).and_then(passwd_home_for_uid) {
            Some(home) => Ok(PathBuf::from(format!("{home}{rest}"))),
            None => Err("RuntimeError: Could not determine home directory.".to_string()),
        };
    }
    match passwd_home_for_user(&user) {
        Some(home) => Ok(PathBuf::from(format!("{home}{rest}"))),
        None => Err("RuntimeError: Could not determine home directory.".to_string()),
    }
}

/// `(value or Path.home()).expanduser().resolve()`.
fn home_path(value: &Option<Value>) -> Result<PathBuf, String> {
    let base = match value {
        Some(item) if py_truthy(item) => path_method(item, "expanduser")?,
        _ => py_home_dir(),
    };
    Ok(py_resolve(&expanduser(&base)?))
}

fn path_join(left: &Path, right: &str) -> PathBuf {
    PathBuf::from(pure_path_string(&format!(
        "{}/{}",
        left.to_string_lossy(),
        right
    )))
}

fn join_segments(base: &Path, parts: &[&str]) -> PathBuf {
    let mut path = base.to_path_buf();
    for part in parts {
        path = path_join(&path, part);
    }
    path
}

fn random_token_hex() -> String {
    let mut bytes = [0u8; 4];
    if let Ok(mut file) = fs::File::open("/dev/urandom") {
        let mut rest = &mut bytes[..];
        while !rest.is_empty() {
            match std::io::Read::read(&mut file, rest) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let (_, tail) = rest.split_at_mut(n);
                    rest = tail;
                }
            }
        }
    }
    if bytes == [0u8; 4] {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        bytes = nanos.to_le_bytes();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// CPython `json.dumps(value, indent=2)` (`ensure_ascii=True`).
fn json_dumps_indent2(value: &Value) -> String {
    let mut out = String::new();
    write_pretty(value, 0, &mut out);
    out
}

fn write_pretty(value: &Value, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    let child_indent = "  ".repeat(depth + 1);
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(number) => {
            if let Some(value) = number.as_i64() {
                out.push_str(&value.to_string());
            } else if let Some(value) = number.as_u64() {
                out.push_str(&value.to_string());
            } else {
                out.push_str(&number.as_f64().unwrap_or(0.0).to_string());
            }
        }
        Value::String(text) => out.push_str(&py_json_ascii_string(text)),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&child_indent);
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            out.push_str(&indent);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (index, (key, item)) in map.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&child_indent);
                out.push_str(&py_json_ascii_string(key));
                out.push_str(": ");
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            out.push_str(&indent);
            out.push('}');
        }
    }
}

fn json_text(value: &Value) -> String {
    format!("{}\n", json_dumps_indent2(value))
}

/// `path.mkdir(parents=True, exist_ok=True)`.
fn mkdir_parents(path: &Path) -> Result<(), String> {
    if is_dir(path) {
        return Ok(());
    }
    if exists(path) {
        return Err(os_error(17, &path_text(path)));
    }
    fs::create_dir_all(path).map_err(|err| io_error(&err, &path_text(path)))
}

/// `shutil.copy2`: copy the bytes and the permission bits.
fn copy2(src: &Path, dst: &Path) -> Result<(), String> {
    fs::copy(src, dst)
        .map(|_| ())
        .map_err(|err| io_error(&err, &path_text(dst)))
}

/// `shutil.copytree(src, dst)` with the default `copy2`, no symlink following
/// difference: the source's trees hold no symlinks.
fn copytree(src: &Path, dst: &Path) -> Result<(), String> {
    mkdir_parents(dst)?;
    let entries = fs::read_dir(src).map_err(|err| io_error(&err, &path_text(src)))?;
    let mut names: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| io_error(&err, &path_text(src)))?;
        names.push(entry.path());
    }
    names.sort();
    for path in names {
        let name = match path.file_name() {
            Some(name) => name.to_string_lossy().to_string(),
            None => continue,
        };
        let target = path_join(dst, &name);
        if is_dir(&path) {
            copytree(&path, &target)?;
        } else {
            copy2(&path, &target)?;
        }
    }
    Ok(())
}

/// `shutil.rmtree(path)`.
fn rmtree(path: &Path) -> Result<(), String> {
    fs::remove_dir_all(path).map_err(|err| io_error(&err, &path_text(path)))
}

fn write_text(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text.as_bytes()).map_err(|err| io_error(&err, &path_text(path)))
}

fn chmod(path: &Path, mode: u32) -> Result<(), String> {
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .map_err(|err| io_error(&err, &path_text(path)))
}

/// `path.glob("*.py")`: the `.py` entries directly under `path`, hidden ones
/// included, in directory order.
fn glob_py(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".py") {
            out.push(entry.path());
        }
    }
    out
}

/// `sorted(path.iterdir())`.
fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    names.sort();
    names.iter().map(|name| path_join(dir, name)).collect()
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// exported functions
// ---------------------------------------------------------------------------

/// Port of `detect_installed_harnesses` (`scripts/install_plugin.py:188`).
///
/// `home_dir` defaults to `None` in the source.
pub fn detect_installed_harnesses(
    home_dir: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let home = home_path(&home_dir)?;

    let legacy_candidates = [
        path_join(&path_join(&home, ".gemini"), LEGACY_HARNESS_KEY),
        path_join(&home, &format!(".{LEGACY_HARNESS_KEY}")),
        path_join(&path_join(&home, ".config"), LEGACY_HARNESS_KEY),
        path_join(&home, &format!(".{LEGACY_HARNESS_KEY}-server")),
    ];
    let antigravity_candidates = [
        path_join(&path_join(&home, ".gemini"), "antigravity"),
        path_join(&home, ".antigravitycli"),
        join_segments(&home, &[".local", "bin", "agy"]),
    ];

    let legacy_found: Vec<String> = legacy_candidates
        .iter()
        .filter(|path| exists(path))
        .map(|path| path_text(path))
        .collect();
    let antigravity_found: Vec<String> = antigravity_candidates
        .iter()
        .filter(|path| exists(path))
        .map(|path| path_text(path))
        .collect();

    let mut out = Map::new();
    out.insert(
        LEGACY_HARNESS_KEY.to_string(),
        json!(!legacy_found.is_empty()),
    );
    out.insert(
        "antigravity".to_string(),
        json!(!antigravity_found.is_empty()),
    );
    out.insert(format!("{LEGACY_HARNESS_KEY}_paths"), json!(legacy_found));
    out.insert("antigravity_paths".to_string(), json!(antigravity_found));
    out.insert(
        "global_plugin_root".to_string(),
        json!(path_text(&path_join(&home, GLOBAL_PLUGIN_REL))),
    );
    Ok(Value::Object(out))
}

/// Port of `install_global_plugin` (`scripts/install_plugin.py:216`).
///
/// `repo_root`, `target_plugin_dir`, `home_dir`, `preserve_existing_hooks`,
/// `enable_hooks` and `disable_hooks` have defaults in the source.
pub fn install_global_plugin(
    repo_root: Option<serde_json::Value>,
    target_plugin_dir: Option<serde_json::Value>,
    home_dir: Option<serde_json::Value>,
    preserve_existing_hooks: bool,
    enable_hooks: Option<serde_json::Value>,
    disable_hooks: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let root = match &repo_root {
        Some(value) if py_truthy(value) => py_resolve(&path_method(value, "resolve")?),
        _ => {
            let script =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/install_plugin.py");
            let resolved = py_resolve(&script);
            let parent = resolved
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"));
            parent
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"))
        }
    };
    let detection = detect_installed_harnesses(home_dir.clone())?;
    let detection_map = match &detection {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };

    let plugin_dir = match &target_plugin_dir {
        Some(value) if py_truthy(value) => {
            py_resolve(&expanduser(&path_method(value, "expanduser")?)?)
        }
        _ => PathBuf::from(
            detection_map
                .get("global_plugin_root")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
    };

    mkdir_parents(&plugin_dir)?;
    mkdir_parents(&path_join(&plugin_dir, "logs"))?;

    // 1. plugin.json at the manifest locations `plugins.go` checks.
    let manifest_paths = [
        path_join(&plugin_dir, "plugin.json"),
        path_join(
            &path_join(&plugin_dir, ".antigravity-plugin"),
            "plugin.json",
        ),
        path_join(&path_join(&plugin_dir, ".gemini-plugin"), "plugin.json"),
    ];
    let manifest_json = json_text(&plugin_manifest());
    for path in &manifest_paths {
        if let Some(parent) = path.parent() {
            mkdir_parents(parent)?;
        }
        write_text(path, &manifest_json)?;
    }

    // 1b. assets/logo.svg (prefer the repo's animated crystal SVG).
    let assets_dir = path_join(&plugin_dir, "assets");
    mkdir_parents(&assets_dir)?;
    let repo_logo = path_join(&path_join(&root, "assets"), "logo.svg");
    let logo_dst = path_join(&assets_dir, "logo.svg");
    if is_file(&repo_logo) {
        copy2(&repo_logo, &logo_dst)?;
    } else {
        write_text(&logo_dst, LOGO_SVG)?;
    }

    // 2. hooks.json at the plugin root, preserving enabled flags.
    let hooks_path = path_join(&plugin_dir, "hooks.json");
    let mut hooks_cfg = global_hooks_config();
    if preserve_existing_hooks && is_file(&hooks_path) && !is_symlink(&hooks_path) {
        let carried = (|| -> Result<(), String> {
            let raw = fs::read_to_string(&hooks_path)
                .map_err(|e| io_error(&e, &path_text(&hooks_path)))?;
            let parsed: Value =
                serde_json::from_str(&raw).map_err(|_| "ValueError: invalid JSON".to_string())?;
            let Value::Object(prev) = parsed else {
                return Ok(());
            };
            let Value::Object(hooks_map) = &mut hooks_cfg else {
                return Ok(());
            };
            for (h_id, h_entry) in hooks_map.iter_mut() {
                let Some(prev_entry) = prev.get(h_id) else {
                    continue;
                };
                let Value::Object(prev_entry) = prev_entry else {
                    continue;
                };
                let Some(Value::Bool(prev_enabled)) = prev_entry.get("enabled") else {
                    continue;
                };
                if let Value::Object(entry) = h_entry {
                    entry.insert("enabled".to_string(), json!(prev_enabled));
                }
            }
            Ok(())
        })();
        let _ = carried;
    }
    write_text(&hooks_path, &json_text(&hooks_cfg))?;

    // 2b. STABILITY.md.
    let stability_src = path_join(&root, "STABILITY.md");
    if is_file(&stability_src) {
        copy2(&stability_src, &path_join(&plugin_dir, "STABILITY.md"))?;
    }

    // 3. rules/AGENTS.md.
    let rules_default = path_join(&path_join(&root, "rules"), "AGENTS.md");
    let rules_src = if is_file(&rules_default) {
        rules_default
    } else {
        path_join(
            &path_join(&path_join(&root, ".agents"), "rules"),
            "AGENTS.md",
        )
    };
    let rules_dst_dir = path_join(&plugin_dir, "rules");
    mkdir_parents(&rules_dst_dir)?;
    if is_file(&rules_src) {
        copy2(&rules_src, &path_join(&rules_dst_dir, "AGENTS.md"))?;
    }

    // 4. scripts/ and scripts/hooks/.
    let scripts_src = path_join(&root, "scripts");
    let scripts_dst = path_join(&plugin_dir, "scripts");
    mkdir_parents(&scripts_dst)?;
    mkdir_parents(&path_join(&scripts_dst, "hooks"))?;

    let mut copied_scripts: Vec<String> = Vec::new();
    for py_file in glob_py(&scripts_src) {
        let name = name_of(&py_file);
        let dst_file = path_join(&scripts_dst, &name);
        copy2(&py_file, &dst_file)?;
        chmod(&dst_file, 0o750)?;
        copied_scripts.push(name);
    }

    let hooks_src = path_join(&scripts_src, "hooks");
    if is_dir(&hooks_src) {
        for hook_file in glob_py(&hooks_src) {
            let name = name_of(&hook_file);
            let dst_hook = path_join(&path_join(&scripts_dst, "hooks"), &name);
            copy2(&hook_file, &dst_hook)?;
            chmod(&dst_hook, 0o750)?;
            copied_scripts.push(format!("hooks/{name}"));
        }
    }

    if is_file(&path_join(
        &path_join(&scripts_dst, "hooks"),
        "auto_sync_vault.py",
    )) {
        copy2(
            &path_join(&path_join(&scripts_dst, "hooks"), "auto_sync_vault.py"),
            &path_join(&scripts_dst, "on_stop_suggest_compounding.py"),
        )?;
    }
    if is_file(&path_join(
        &path_join(&scripts_dst, "hooks"),
        "log_tool_failure.py",
    )) {
        copy2(
            &path_join(&path_join(&scripts_dst, "hooks"), "log_tool_failure.py"),
            &path_join(&scripts_dst, "on_error_capture_wikiskill.py"),
        )?;
    }
    copied_scripts.sort();

    // 4b. Keep embedded skill scripts byte-for-byte in sync.
    let embedded_pairs = [
        (
            "extract_source.py",
            ".agents/skills/ingest/scripts/extract_source.py",
        ),
        (
            "analyze_trace.py",
            ".agents/skills/wikiskill/scripts/analyze_trace.py",
        ),
    ];
    for (src_name, rel_dst) in embedded_pairs {
        let src_p = path_join(&scripts_src, src_name);
        let mut dst_p = root.clone();
        for part in rel_dst.split('/') {
            dst_p = path_join(&dst_p, part);
        }
        let dst_parent = dst_p
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("/"));
        if is_file(&src_p) && is_dir(&dst_parent) {
            copy2(&src_p, &dst_p)?;
        }
    }

    // 5. skills/.
    let skills_agents = path_join(&path_join(&root, ".agents"), "skills");
    let skills_src = if is_dir(&skills_agents) {
        skills_agents.clone()
    } else {
        path_join(&root, "skills")
    };
    let skills_dst = path_join(&plugin_dir, "skills");
    mkdir_parents(&skills_dst)?;
    let mut copied_skills: Vec<String> = Vec::new();
    if is_dir(&skills_src) {
        for skill_folder in sorted_entries(&skills_src) {
            if !is_dir(&skill_folder) || !is_file(&path_join(&skill_folder, "SKILL.md")) {
                continue;
            }
            if name_of(&skill_folder) == "knowledge-compiler"
                && is_dir(&path_join(&skills_src, "ingest"))
            {
                continue;
            }
            let target_skill = path_join(&skills_dst, &name_of(&skill_folder));
            if exists(&target_skill) {
                rmtree(&target_skill)?;
            }
            copytree(&skill_folder, &target_skill)?;
            copied_skills.push(name_of(&skill_folder));
        }
    }

    // 5b. The bundled starter vault for the read-only graph preview.
    let starter_src = path_join(&path_join(&root, "examples"), "starter-vault");
    if is_dir(&starter_src) && !is_symlink(&starter_src) {
        let starter_dst = path_join(&path_join(&plugin_dir, "examples"), "starter-vault");
        if exists(&starter_dst) {
            rmtree(&starter_dst)?;
        }
        if let Some(parent) = starter_dst.parent() {
            mkdir_parents(parent)?;
        }
        copytree(&starter_src, &starter_dst)?;
    }

    // 6. The WebGL graph sidecar.
    let sidecar_manifest = sidecar_manifest(
        "Interactive 2D/3D graph of your Open Knowledge Format wiki with a 21-note sample preview, search, and Markdown reader (v1.3.2).",
    );
    let sidecar_code = sidecar_server_code();
    let sidecar_dir = join_segments(&plugin_dir, &["sidecars", "vault_graph"]);
    mkdir_parents(&sidecar_dir)?;
    let src_sidecar_dir = path_join(&path_join(&root, "sidecars"), "vault_graph");
    write_text(
        &path_join(&sidecar_dir, "sidecar.json"),
        &json_text(&sidecar_manifest),
    )?;
    let src_server_py = path_join(&src_sidecar_dir, "server.py");
    let srv_file = path_join(&sidecar_dir, "server.py");
    if is_file(&src_server_py) && py_resolve(&src_server_py) != py_resolve(&srv_file) {
        copy2(&src_server_py, &srv_file)?;
    } else {
        write_text(&srv_file, &sidecar_code)?;
    }
    chmod(&srv_file, 0o750)?;
    for sc_asset in ["launcher.mjs", "preload.js"] {
        let src_asset = path_join(&src_sidecar_dir, sc_asset);
        let dst_asset = path_join(&sidecar_dir, sc_asset);
        if is_file(&src_asset) && py_resolve(&src_asset) != py_resolve(&dst_asset) {
            copy2(&src_asset, &dst_asset)?;
        } else if sc_asset == "preload.js" && !is_file(&dst_asset) {
            write_text(&dst_asset, "window.sidecar = window.sidecar || {};\n")?;
        }
    }

    // The legacy standalone global sidecar copy would show up twice.
    let home_resolved = home_path(&home_dir)?;
    let legacy_sidecar_dir = join_segments(
        &home_resolved,
        &[".gemini", "config", "sidecars", "vault_graph"],
    );
    if exists(&legacy_sidecar_dir) && py_resolve(&legacy_sidecar_dir) != py_resolve(&sidecar_dir) {
        rmtree(&legacy_sidecar_dir)?;
    }

    // 7. Optional --enable-hooks / --disable-hooks through vault_hooks.
    let hooks_result: Value = if let Some(value) = enable_hooks.as_ref().filter(|v| py_truthy(v)) {
        let grp = match value {
            Value::String(text) => text.clone(),
            _ => "all".to_string(),
        };
        set_hooks_state(
            "enable",
            &grp,
            "auto",
            &Some(path_marker(&plugin_dir)),
            &None,
            &Some(path_marker(&home_resolved)),
            &None,
        )?
    } else if let Some(value) = disable_hooks.as_ref().filter(|v| py_truthy(v)) {
        let grp = match value {
            Value::String(text) => text.clone(),
            _ => "all".to_string(),
        };
        set_hooks_state(
            "disable",
            &grp,
            "auto",
            &Some(path_marker(&plugin_dir)),
            &None,
            &Some(path_marker(&home_resolved)),
            &None,
        )?
    } else {
        get_hooks_status(
            &Some(path_marker(&plugin_dir)),
            &None,
            &Some(path_marker(&home_resolved)),
            &None,
        )?
    };

    let mut out = Map::new();
    out.insert("success".to_string(), json!(true));
    out.insert("plugin_dir".to_string(), json!(path_text(&plugin_dir)));
    out.insert("detection".to_string(), detection);
    out.insert("copied_scripts".to_string(), json!(copied_scripts));
    out.insert("copied_skills".to_string(), json!(copied_skills));
    out.insert("hooks_status".to_string(), hooks_result);
    Ok(Value::Object(out))
}

/// Port of `sync_repo_marketplace_bundle` (`scripts/install_plugin.py:517`).
///
/// `repo_root` defaults to `None` in the source.
pub fn sync_repo_marketplace_bundle(
    repo_root: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let root = match &repo_root {
        Some(value) if py_truthy(value) => py_resolve(&path_method(value, "resolve")?),
        _ => {
            let script =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/install_plugin.py");
            let resolved = py_resolve(&script);
            let parent = resolved
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"));
            parent
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"))
        }
    };

    // 1. Root plugin.json, hooks.json and .agents/hooks.json.
    write_text(
        &path_join(&root, "plugin.json"),
        &json_text(&plugin_manifest()),
    )?;
    let repo_hooks = repo_hooks_config();
    let hooks_json = json_text(&repo_hooks);
    write_text(&path_join(&root, "hooks.json"), &hooks_json)?;
    if is_dir(&path_join(&root, ".agents")) {
        write_text(
            &path_join(&path_join(&root, ".agents"), "hooks.json"),
            &hooks_json,
        )?;
    }

    // 2. assets/logo.svg.
    let assets_dir = path_join(&root, "assets");
    mkdir_parents(&assets_dir)?;
    if !is_file(&path_join(&assets_dir, "logo.svg")) {
        write_text(&path_join(&assets_dir, "logo.svg"), LOGO_SVG)?;
    }

    // 3. sidecars/vault_graph/.
    let manifest = sidecar_manifest(
        "Interactive 2D/3D graph of your Open Knowledge Format wiki with a 21-note sample preview, search, and Markdown reader (v1.3.2).",
    );
    let sc_dir = path_join(&path_join(&root, "sidecars"), "vault_graph");
    mkdir_parents(&sc_dir)?;
    write_text(&path_join(&sc_dir, "sidecar.json"), &json_text(&manifest))?;
    let sc_srv = path_join(&sc_dir, "server.py");
    write_text(&sc_srv, &sidecar_server_code())?;
    chmod(&sc_srv, 0o750)?;

    // 4. Root skills/ from .agents/skills/.
    let skills_src = path_join(&path_join(&root, ".agents"), "skills");
    let skills_dst = path_join(&root, "skills");
    mkdir_parents(&skills_dst)?;
    let mut synced_skills: Vec<String> = Vec::new();
    if is_dir(&skills_src) {
        for skill_folder in sorted_entries(&skills_src) {
            if !is_dir(&skill_folder) || !is_file(&path_join(&skill_folder, "SKILL.md")) {
                continue;
            }
            if name_of(&skill_folder) == "knowledge-compiler"
                && is_dir(&path_join(&skills_src, "ingest"))
            {
                continue;
            }
            let target_skill = path_join(&skills_dst, &name_of(&skill_folder));
            if exists(&target_skill) {
                rmtree(&target_skill)?;
            }
            copytree(&skill_folder, &target_skill)?;
            synced_skills.push(name_of(&skill_folder));
        }
    }

    let mut out = Map::new();
    out.insert("root".to_string(), json!(path_text(&root)));
    out.insert("synced_skills".to_string(), json!(synced_skills));
    Ok(Value::Object(out))
}

// ---------------------------------------------------------------------------
// vault_hooks (ported from rust/vault-hooks-rs/src/port.rs)
// ---------------------------------------------------------------------------

struct HookDef {
    id: &'static str,
    script: &'static str,
    events: &'static [&'static str],
    timeout: i64,
    user_key: &'static str,
    group: &'static str,
}

const HOOK_DEFS: [HookDef; 3] = [
    HookDef {
        id: "vault-session-start",
        script: "session_sync.py",
        events: &["SessionStart", "PreInvocation"],
        timeout: 15,
        user_key: "kc-user-session-start",
        group: "sync",
    },
    HookDef {
        id: "vault-stop-hook",
        script: "auto_sync_vault.py",
        events: &["Stop"],
        timeout: 15,
        user_key: "kc-user-stop-hook",
        group: "sync",
    },
    HookDef {
        id: "wikiskill-error-recorder",
        script: "log_tool_failure.py",
        events: &["PostToolUse"],
        timeout: 10,
        user_key: "kc-user-wikiskill-recorder",
        group: "wikiskill",
    },
];

const HOOK_GROUPS: [(&str, &[&str]); 3] = [
    (
        "all",
        &[
            "vault-session-start",
            "vault-stop-hook",
            "wikiskill-error-recorder",
        ],
    ),
    ("sync", &["vault-session-start", "vault-stop-hook"]),
    ("wikiskill", &["wikiskill-error-recorder"]),
];

fn hook_def(id: &str) -> &'static HookDef {
    HOOK_DEFS
        .iter()
        .find(|def| def.id == id)
        .unwrap_or(&HOOK_DEFS[0])
}

fn group_ids(group: &str) -> Option<&'static [&'static str]> {
    HOOK_GROUPS
        .iter()
        .find(|(name, _)| *name == group)
        .map(|(_, ids)| *ids)
}

fn access_writable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if read_uid_line(0) == Some(0) {
        return true;
    }
    metadata.permissions().mode() & 0o222 != 0
}

fn resolve_user_config_dir_path(
    config_dir: &Option<Value>,
    home_dir: &Option<Value>,
) -> Result<PathBuf, String> {
    if let Some(value) = config_dir.clone().filter(py_truthy) {
        let p = path_of(&value)?;
        return Ok(py_resolve(&expanduser(&p)?));
    }
    let env_cfg = std::env::var("KC_HOOKS_CONFIG_DIR").unwrap_or_default();
    let env_cfg = py_strip(&env_cfg);
    if !env_cfg.is_empty() {
        let p = PathBuf::from(pure_path_string(env_cfg));
        return Ok(py_resolve(&expanduser(&p)?));
    }
    let home = home_path(home_dir)?;
    let gemini_cfg = path_join(&path_join(&home, ".gemini"), "config");
    if is_dir(&gemini_cfg) && !is_symlink(&gemini_cfg) {
        return Ok(gemini_cfg);
    }
    Ok(path_join(&home, ".agents"))
}

fn is_writable_hooks_target(hooks_path: &Path) -> bool {
    let parent = match hooks_path.parent() {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from("/"),
    };
    let resolved_parent = as_posix(&py_resolve(&parent));
    if SHARED_CLOUD_PREFIXES
        .iter()
        .any(|prefix| resolved_parent.starts_with(prefix))
    {
        return false;
    }
    if !is_dir(&parent) || is_symlink(&parent) || is_symlink(hooks_path) {
        return false;
    }
    if exists(hooks_path) && !access_writable(hooks_path) {
        return false;
    }
    let probe = path_join(
        &parent,
        &format!(
            ".kc_hook_probe_{}_{}.tmp",
            std::process::id(),
            random_token_hex()
        ),
    );
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(O_NOFOLLOW);
    if options.open(&probe).is_err() {
        return false;
    }
    if fs::remove_file(&probe).is_err() {
        return false;
    }
    true
}

fn load_json_dict(path: &Path) -> Result<Map<String, Value>, String> {
    if is_symlink(path) {
        return Err(format!(
            "OSError: Refusing symlinked hooks file: {}",
            path_text(path)
        ));
    }
    if !exists(path) {
        return Ok(Map::new());
    }
    let raw = fs::read_to_string(path).map_err(|err| io_error(&err, &path_text(path)))?;
    let raw = py_strip(&raw);
    if raw.is_empty() {
        return Ok(Map::new());
    }
    let parsed: Value = serde_json::from_str(raw)
        .map_err(|_| "ValueError: Expecting value: line 1 column 1 (char 0)".to_string())?;
    match parsed {
        Value::Object(map) => Ok(map),
        _ => Err(format!(
            "ValueError: Expected JSON object in {}",
            path_text(path)
        )),
    }
}

fn atomic_write_json(target: &Path, data: &Map<String, Value>) -> Result<(), String> {
    if is_symlink(target) || is_symlink(target.parent().unwrap_or(Path::new("/"))) {
        return Err(format!(
            "OSError: Refusing symlink target for hooks file: {}",
            path_text(target)
        ));
    }
    let parent = match target.parent() {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from("/"),
    };
    mkdir_parents(&parent)?;
    if is_symlink(&parent) {
        return Err(format!(
            "OSError: Refusing symlink parent directory: {}",
            path_text(&parent)
        ));
    }
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let tmp_path = path_join(
        &parent,
        &format!(
            ".{}.{}.{}.tmp",
            name,
            std::process::id(),
            random_token_hex()
        ),
    );
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create_new(true)
        .mode(0o644)
        .custom_flags(O_NOFOLLOW);
    let mut file = options
        .open(&tmp_path)
        .map_err(|err| io_error(&err, &path_text(&tmp_path)))?;
    let payload = format!("{}\n", json_dumps_indent2(&Value::Object(data.clone())));
    let result = (|| -> Result<(), String> {
        file.write_all(payload.as_bytes())
            .map_err(|err| io_error(&err, &path_text(&tmp_path)))?;
        file.flush()
            .map_err(|err| io_error(&err, &path_text(&tmp_path)))?;
        file.sync_all()
            .map_err(|err| io_error(&err, &path_text(&tmp_path)))?;
        drop(file);
        fs::rename(&tmp_path, target).map_err(|err| io_error(&err, &path_text(target)))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    result
}

fn build_hook_entry(
    hook_id: &str,
    enabled: bool,
    plugin_dir: Option<&Path>,
    workspace_relative: bool,
) -> Value {
    let spec = hook_def(hook_id);
    let script_name = spec.script;
    let cmd = if workspace_relative {
        format!(
            "python3 -X utf8 -B scripts/hooks/{script_name} || py -3 -X utf8 -B scripts/hooks/{script_name} || python -X utf8 -B scripts/hooks/{script_name} || exit 0"
        )
    } else {
        let base = plugin_dir.unwrap_or(Path::new(""));
        let script_path = path_join(
            &path_join(&path_join(base, "scripts"), "hooks"),
            script_name,
        );
        let script_resolved = py_resolve(&script_path);
        format!(
            "python3 -X utf8 -B \"{}\" || exit 0",
            as_posix(&script_resolved)
        )
    };
    let mut entry = Map::new();
    entry.insert("enabled".to_string(), Value::Bool(enabled));
    if spec.events.len() == 1 && spec.events[0] == "PostToolUse" {
        let inner = command_entry(&cmd, spec.timeout);
        entry.insert(
            "PostToolUse".to_string(),
            json!([{ "matcher": ".*", "hooks": [inner] }]),
        );
    } else {
        for event in spec.events {
            let inner = command_entry(&cmd, spec.timeout);
            entry.insert((*event).to_string(), json!([inner]));
        }
    }
    Value::Object(entry)
}

fn entry_enabled(entry: Option<&Value>) -> bool {
    match entry {
        Some(Value::Object(map)) => map.get("enabled").map(py_truthy).unwrap_or(false),
        _ => false,
    }
}

fn strip_error_class(message: &str) -> String {
    match message.split_once(": ") {
        Some((
            "OSError" | "ValueError" | "FileExistsError" | "FileNotFoundError" | "PermissionError"
            | "NotADirectoryError" | "IsADirectoryError" | "UnicodeError",
            text,
        )) => text.to_string(),
        _ => message.to_string(),
    }
}

fn error_result(message: &str) -> Value {
    let mut out = Map::new();
    out.insert("success".to_string(), json!(false));
    out.insert("error".to_string(), json!(message));
    Value::Object(out)
}

fn get_hooks_status_map(
    plugin_dir: &Option<Value>,
    config_dir: &Option<Value>,
    home_dir: &Option<Value>,
    vault_dir: &Option<Value>,
) -> Result<Map<String, Value>, String> {
    let p_dir = match plugin_dir {
        Some(value) if py_truthy(value) => {
            py_resolve(&expanduser(&path_method(value, "expanduser")?)?)
        }
        _ => {
            let script =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/install_plugin.py");
            let resolved = py_resolve(&script);
            let parent = resolved
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"));
            parent
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"))
        }
    };
    let u_dir = resolve_user_config_dir_path(config_dir, home_dir)?;
    let plugin_hooks_file = path_join(&p_dir, "hooks.json");
    let user_hooks_file = path_join(&u_dir, "hooks.json");

    let plugin_data = if is_file(&plugin_hooks_file) && !is_symlink(&plugin_hooks_file) {
        load_json_dict(&plugin_hooks_file).unwrap_or_default()
    } else {
        Map::new()
    };
    let user_data = if is_file(&user_hooks_file) && !is_symlink(&user_hooks_file) {
        load_json_dict(&user_hooks_file).unwrap_or_default()
    } else {
        Map::new()
    };

    let mut workspace_hooks_file: Option<PathBuf> = None;
    let mut workspace_data = Map::new();
    if let Some(value) = vault_dir {
        let v_dir = py_resolve(&expanduser(&path_of(value)?)?);
        let hooks_file = path_join(&path_join(&v_dir, ".agents"), "hooks.json");
        if is_file(&hooks_file) && !is_symlink(&hooks_file) {
            workspace_data = load_json_dict(&hooks_file).unwrap_or_default();
        }
        workspace_hooks_file = Some(hooks_file);
    }

    let is_readonly = !is_writable_hooks_target(&plugin_hooks_file);

    let mut hooks_report = Map::new();
    for spec in &HOOK_DEFS {
        let p_entry = plugin_data.get(spec.id);
        let u_entry = user_data.get(spec.user_key);
        let w_entry = workspace_data.get(spec.id);
        let p_enabled = entry_enabled(p_entry);
        let u_enabled = entry_enabled(u_entry);
        let w_enabled = entry_enabled(w_entry);
        let effective_enabled = p_enabled || u_enabled || w_enabled;
        let active_scope = if u_enabled {
            "user"
        } else if p_enabled {
            "plugin"
        } else if w_enabled {
            "workspace"
        } else {
            "disabled"
        };
        let mut info = Map::new();
        info.insert("group".to_string(), json!(spec.group));
        info.insert("user_mirror_key".to_string(), json!(spec.user_key));
        info.insert("effective_enabled".to_string(), json!(effective_enabled));
        info.insert("plugin_enabled".to_string(), json!(p_enabled));
        info.insert("user_mirror_enabled".to_string(), json!(u_enabled));
        info.insert("workspace_enabled".to_string(), json!(w_enabled));
        info.insert("active_scope".to_string(), json!(active_scope));
        hooks_report.insert(spec.id.to_string(), Value::Object(info));
    }

    let mut report = Map::new();
    report.insert("success".to_string(), json!(true));
    report.insert("plugin_dir".to_string(), json!(path_text(&p_dir)));
    report.insert(
        "plugin_hooks_file".to_string(),
        json!(path_text(&plugin_hooks_file)),
    );
    report.insert("is_readonly_plugin".to_string(), json!(is_readonly));
    report.insert(
        "user_hooks_file".to_string(),
        json!(path_text(&user_hooks_file)),
    );
    report.insert(
        "workspace_hooks_file".to_string(),
        match &workspace_hooks_file {
            Some(path) => json!(path_text(path)),
            None => Value::Null,
        },
    );
    report.insert("hooks".to_string(), Value::Object(hooks_report));
    Ok(report)
}

fn get_hooks_status(
    plugin_dir: &Option<Value>,
    config_dir: &Option<Value>,
    home_dir: &Option<Value>,
    vault_dir: &Option<Value>,
) -> Result<Value, String> {
    Ok(Value::Object(get_hooks_status_map(
        plugin_dir, config_dir, home_dir, vault_dir,
    )?))
}

fn set_hooks_state(
    action: &str,
    hooks_group: &str,
    scope: &str,
    plugin_dir: &Option<Value>,
    config_dir: &Option<Value>,
    home_dir: &Option<Value>,
    vault_dir: &Option<Value>,
) -> Result<Value, String> {
    if action != "enable" && action != "disable" {
        return Ok(error_result(&format!("Unsupported action: {action}")));
    }
    let Some(selected_ids) = group_ids(hooks_group) else {
        return Ok(error_result(&format!("Unknown hook group: {hooks_group}")));
    };
    if !["auto", "plugin", "user", "workspace"].contains(&scope) {
        return Ok(error_result(&format!("Unknown scope: {scope}")));
    }
    let enable_flag = action == "enable";
    let p_dir = match plugin_dir {
        Some(value) if py_truthy(value) => {
            py_resolve(&expanduser(&path_method(value, "expanduser")?)?)
        }
        _ => {
            let script =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/install_plugin.py");
            let resolved = py_resolve(&script);
            let parent = resolved
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"));
            parent
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"))
        }
    };
    let u_dir = resolve_user_config_dir_path(config_dir, home_dir)?;
    let plugin_hooks_file = path_join(&p_dir, "hooks.json");
    let user_hooks_file = path_join(&u_dir, "hooks.json");
    let is_writable_plugin = is_writable_hooks_target(&plugin_hooks_file);

    if scope == "plugin" && !is_writable_plugin {
        let mut out = Map::new();
        out.insert("success".to_string(), json!(false));
        out.insert(
            "error".to_string(),
            json!(format!(
                "Plugin hooks.json is read-only ({}). Re-run with --scope auto or --scope user to manage hooks in user config.",
                path_text(&plugin_hooks_file)
            )),
        );
        out.insert(
            "plugin_hooks_file".to_string(),
            json!(path_text(&plugin_hooks_file)),
        );
        out.insert("is_readonly_plugin".to_string(), json!(true));
        return Ok(Value::Object(out));
    }

    if scope == "workspace" {
        let Some(vault_value) = vault_dir.clone() else {
            return Ok(error_result(
                "--vault is required when using --scope workspace.",
            ));
        };
        let v_dir = py_resolve(&expanduser(&path_of(&vault_value)?)?);
        if !is_dir(&v_dir) || is_symlink(&v_dir) {
            return Ok(error_result(&format!(
                "Invalid vault directory: {}",
                path_text(&v_dir)
            )));
        }
        let ws_hooks_file = path_join(&path_join(&v_dir, ".agents"), "hooks.json");
        if is_symlink(&ws_hooks_file) {
            return Ok(error_result(&format!(
                "Refusing symlinked hooks file: {}",
                path_text(&ws_hooks_file)
            )));
        }
        let write_result = (|| -> Result<(), String> {
            let mut ws_data = load_json_dict(&ws_hooks_file)?;
            for hook_id in selected_ids {
                let updated = match ws_data.get(*hook_id) {
                    Some(Value::Object(existing)) => {
                        let mut copy = existing.clone();
                        copy.insert("enabled".to_string(), json!(enable_flag));
                        Value::Object(copy)
                    }
                    _ => build_hook_entry(hook_id, enable_flag, None, true),
                };
                ws_data.insert((*hook_id).to_string(), updated);
            }
            atomic_write_json(&ws_hooks_file, &ws_data)
        })();
        if let Err(message) = write_result {
            return Ok(error_result(&strip_error_class(&message)));
        }
        let mut status = get_hooks_status_map(
            &Some(path_marker(&p_dir)),
            &Some(path_marker(&u_dir)),
            home_dir,
            &Some(path_marker(&v_dir)),
        )?;
        status.insert("applied_scope".to_string(), json!("workspace"));
        status.insert("action".to_string(), json!(action));
        status.insert(
            "selected_hooks".to_string(),
            json!(selected_ids.iter().collect::<Vec<_>>()),
        );
        return Ok(Value::Object(status));
    }

    let effective_scope = if scope == "auto" {
        if is_writable_plugin { "plugin" } else { "user" }
    } else {
        scope
    };

    if effective_scope == "plugin" {
        let write_result = (|| -> Result<(), String> {
            let mut p_data = load_json_dict(&plugin_hooks_file)?;
            for hook_id in selected_ids {
                let updated = match p_data.get(*hook_id) {
                    Some(Value::Object(existing)) => {
                        let mut copy = existing.clone();
                        copy.insert("enabled".to_string(), json!(enable_flag));
                        Value::Object(copy)
                    }
                    _ => build_hook_entry(hook_id, enable_flag, Some(&p_dir), false),
                };
                p_data.insert((*hook_id).to_string(), updated);
            }
            atomic_write_json(&plugin_hooks_file, &p_data)?;
            if exists(&user_hooks_file) && !is_symlink(&user_hooks_file) {
                let mut u_data = load_json_dict(&user_hooks_file)?;
                let mut removed = false;
                for hook_id in selected_ids {
                    let u_key = hook_def(hook_id).user_key;
                    if u_data.remove(u_key).is_some() {
                        removed = true;
                    }
                }
                if removed {
                    atomic_write_json(&user_hooks_file, &u_data)?;
                }
            }
            Ok(())
        })();
        if let Err(message) = write_result {
            return Ok(error_result(&strip_error_class(&message)));
        }
    } else {
        let write_result = (|| -> Result<(), String> {
            let mut u_data = load_json_dict(&user_hooks_file)?;
            let mut changed = false;
            if enable_flag {
                for hook_id in selected_ids {
                    let u_key = hook_def(hook_id).user_key;
                    u_data.insert(
                        u_key.to_string(),
                        build_hook_entry(hook_id, true, Some(&p_dir), false),
                    );
                    changed = true;
                }
            } else {
                for hook_id in selected_ids {
                    let u_key = hook_def(hook_id).user_key;
                    if u_data.remove(u_key).is_some() {
                        changed = true;
                    }
                }
            }
            if changed || !exists(&user_hooks_file) {
                atomic_write_json(&user_hooks_file, &u_data)?;
            }
            Ok(())
        })();
        if let Err(message) = write_result {
            return Ok(error_result(&strip_error_class(&message)));
        }
    }

    let mut status = get_hooks_status_map(
        &Some(path_marker(&p_dir)),
        &Some(path_marker(&u_dir)),
        home_dir,
        vault_dir,
    )?;
    status.insert("applied_scope".to_string(), json!(effective_scope));
    status.insert("action".to_string(), json!(action));
    status.insert(
        "selected_hooks".to_string(),
        json!(selected_ids.iter().collect::<Vec<_>>()),
    );
    Ok(Value::Object(status))
}
