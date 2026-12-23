//! The Rust port of `scripts/vault_hooks.py`.
//!
//! The signatures mirror the source; after changing one, run `rust-anything
//! refresh` to regenerate the bindings. `rust-anything diff` checks behavior
//! against what the source recorded.
//!
//! `main` stays in Python (a command-line entry point). The private helpers
//! (`_is_writable_hooks_target`, `_load_json_dict`, `_atomic_write_json`,
//! `_build_hook_entry`) are ported beside the public functions. A `Path`
//! argument arrives as `{"$path": "..."}`; a recorded case passes a plain
//! string, which the source turns into a `Path` with `Path(value)`, so the
//! port accepts both and raises the same `TypeError` for anything else.
//!
//! `record-env.sh` rebuilds the fixture tree under a synthetic HOME before
//! every record, diff and gate run: `set_hooks_state` rewrites `hooks.json`
//! in place, so the fixture bytes are the recorded state.

#![forbid(unsafe_code)]

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use kc_vault_shared::pypath::{
    path_from_any, path_marker, pure_path_string, py_home_dir, py_resolve,
};
use kc_vault_shared::pystr::py_truthy;
use kc_vault_shared::pytext::py_strip;
use serde_json::{Map, Value, json};

const SHARED_CLOUD_PREFIXES: [&str; 2] = ["/mnt/shared/cloud/", "/Volumes/shared/cloud/"];

/// `os.O_NOFOLLOW` on Linux (0o400000).
const O_NOFOLLOW: i32 = 0o400000;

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

/// `HOOK_GROUPS`, in the source's order.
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

/// `str(path)` for a `pathlib.Path`.
fn path_text(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// `Path.as_posix()`.
fn as_posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// `Path.is_symlink()`: `lstat`, false on any OS error.
fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|md| md.file_type().is_symlink())
        .unwrap_or(false)
}

/// `p.exists()`: follows symlinks, false on any OS error.
fn exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}

/// `p.is_dir()`: follows symlinks, false on any OS error.
fn is_dir(path: &Path) -> bool {
    fs::metadata(path).map(|md| md.is_dir()).unwrap_or(false)
}

/// `p.is_file()`: follows symlinks, false on any OS error.
fn is_file(path: &Path) -> bool {
    fs::metadata(path).map(|md| md.is_file()).unwrap_or(false)
}

/// Python's `OSError` text: `<Class>: [Errno N] <text>: '<path>'`.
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

fn read_uid_line(field: usize) -> Option<u32> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    text.lines().find_map(|line| {
        line.strip_prefix("Uid:")
            .and_then(|rest| rest.split_whitespace().nth(field))
            .and_then(|s| s.parse::<u32>().ok())
    })
}

/// `pwd.getpwnam(user).pw_dir`.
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

/// `pwd.getpwuid(os.getuid()).pw_dir`.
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

/// `Path(path).expanduser()`: `~` is `$HOME`, `~user` is the password entry;
/// an unknown user or a missing `$HOME` leaves the path alone, except that
/// `~` without `$HOME` raises `RuntimeError` like `os.path.expanduser`.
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
        let uid = read_uid_line(0);
        return match uid.and_then(passwd_home_for_uid) {
            Some(home) => Ok(PathBuf::from(format!("{home}{rest}"))),
            None => Err("RuntimeError: Could not determine home directory.".to_string()),
        };
    }
    match passwd_home_for_user(&user) {
        Some(home) => Ok(PathBuf::from(format!("{home}{rest}"))),
        // `pathlib` raises when `os.path.expanduser` leaves the `~user`
        // segment unresolved: an unknown user lands here.
        None => Err("RuntimeError: Could not determine home directory.".to_string()),
    }
}

/// `Path(value)`: a `Path` marker stays a path, a string becomes one.
fn path_of(value: &Value) -> Result<PathBuf, String> {
    path_from_any(value)
}

/// `os.access(path, os.W_OK)`: root passes the permission bits; other uids
/// need a write bit on the file.
fn access_writable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if read_uid_line(0) == Some(0) {
        return true;
    }
    metadata.permissions().mode() & 0o222 != 0
}

fn random_token_hex() -> String {
    // `secrets.token_hex(4)`: eight random hex digits, only ever used inside
    // a temporary file name that the source deletes again.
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

fn path_join(left: &Path, right: &str) -> PathBuf {
    PathBuf::from(pure_path_string(&format!(
        "{}/{}",
        left.to_string_lossy(),
        right
    )))
}

fn resolve_plugin_dir_path(plugin_dir: &Option<Value>) -> Result<PathBuf, String> {
    if let Some(value) = plugin_dir {
        let p = path_of(value)?;
        return Ok(py_resolve(&expanduser(&p)?));
    }
    let env_dir = std::env::var("KC_PLUGIN_DIR").unwrap_or_default();
    let env_dir = py_strip(&env_dir);
    if !env_dir.is_empty() {
        let p = PathBuf::from(pure_path_string(env_dir));
        return Ok(py_resolve(&expanduser(&p)?));
    }
    // `Path(__file__).resolve().parent.parent`: scripts/vault_hooks.py.
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/vault_hooks.py");
    let resolved = py_resolve(&script);
    let parent = match resolved.parent() {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from("/"),
    };
    Ok(match parent.parent() {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from("/"),
    })
}

fn resolve_user_config_dir_path(
    config_dir: &Option<Value>,
    home_dir: &Option<Value>,
) -> Result<PathBuf, String> {
    if let Some(value) = config_dir {
        let p = path_of(value)?;
        return Ok(py_resolve(&expanduser(&p)?));
    }
    let env_cfg = std::env::var("KC_HOOKS_CONFIG_DIR").unwrap_or_default();
    let env_cfg = py_strip(&env_cfg);
    if !env_cfg.is_empty() {
        let p = PathBuf::from(pure_path_string(env_cfg));
        return Ok(py_resolve(&expanduser(&p)?));
    }
    let home = match home_dir {
        Some(value) => {
            let p = path_of(value)?;
            py_resolve(&expanduser(&p)?)
        }
        None => {
            let p = py_home_dir();
            py_resolve(&expanduser(&p)?)
        }
    };
    let gemini_cfg = path_join(&path_join(&home, ".gemini"), "config");
    if is_dir(&gemini_cfg) && !is_symlink(&gemini_cfg) {
        return Ok(gemini_cfg);
    }
    Ok(path_join(&home, ".agents"))
}

/// `_is_writable_hooks_target`.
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

/// `json.loads` failure text, matching CPython's message for the shapes a
/// hooks file can have.
fn py_json_decode_error(text: &str) -> String {
    let bytes: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < bytes.len() && matches!(bytes[index], ' ' | '\t' | '\n' | '\r') {
        index += 1;
    }
    if index >= bytes.len() {
        return "Expecting value: line 1 column 1 (char 0)".to_string();
    }
    let first = bytes[index];
    let position = |idx: usize| -> String {
        let mut line = 1;
        let mut column = 1;
        for (n, ch) in bytes.iter().enumerate() {
            if n == idx {
                break;
            }
            if *ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        format!("line {line} column {column} (char {idx})")
    };
    if first == '{' {
        let mut next = index + 1;
        while next < bytes.len() && matches!(bytes[next], ' ' | '\t' | '\n' | '\r') {
            next += 1;
        }
        if next >= bytes.len() || bytes[next] != '"' && bytes[next] != '}' {
            return format!(
                "Expecting property name enclosed in double quotes: {}",
                position(next)
            );
        }
        return format!(
            "Expecting property name enclosed in double quotes: {}",
            position(index + 1)
        );
    }
    if first == '['
        || first == '"'
        || first == '-'
        || first.is_ascii_digit()
        || matches!(first, 't' | 'f' | 'n')
    {
        return format!("Expecting ',' delimiter: {}", position(index + 1));
    }
    format!("Expecting value: {}", position(index))
}

/// `_load_json_dict`.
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
    let parsed: Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(_) => return Err(format!("ValueError: {}", py_json_decode_error(raw))),
    };
    match parsed {
        Value::Object(map) => Ok(map),
        _ => Err(format!(
            "ValueError: Expected JSON object in {}",
            path_text(path)
        )),
    }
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
        Value::String(text) => out.push_str(&kc_vault_shared::pystr::py_json_ascii_string(text)),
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
                out.push_str(&kc_vault_shared::pystr::py_json_ascii_string(key));
                out.push_str(": ");
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            out.push_str(&indent);
            out.push('}');
        }
    }
}

/// `Path.mkdir(parents=True, exist_ok=True)`.
fn mkdir_parents(path: &Path) -> Result<(), String> {
    if is_dir(path) {
        return Ok(());
    }
    if exists(path) {
        return Err(os_error(17, &path_text(path)));
    }
    fs::create_dir_all(path).map_err(|err| io_error(&err, &path_text(path)))
}

/// `_atomic_write_json`.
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

/// `_build_hook_entry`.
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
        let inner = json!({
            "type": "command",
            "command": cmd,
            "timeout": spec.timeout,
        });
        entry.insert(
            "PostToolUse".to_string(),
            json!([{ "matcher": ".*", "hooks": [inner] }]),
        );
    } else {
        for event in spec.events {
            let inner = json!({
                "type": "command",
                "command": cmd,
                "timeout": spec.timeout,
            });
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

/// Port of `resolve_plugin_dir` (`scripts/vault_hooks.py:59`).
///
/// `plugin_dir` defaults to `None` in the source.
pub fn resolve_plugin_dir(
    plugin_dir: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let path = resolve_plugin_dir_path(&plugin_dir)?;
    Ok(path_marker(&path))
}

/// Port of `resolve_user_config_dir` (`scripts/vault_hooks.py:69`).
///
/// `config_dir` and `home_dir` default to `None` in the source.
pub fn resolve_user_config_dir(
    config_dir: Option<serde_json::Value>,
    home_dir: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let path = resolve_user_config_dir_path(&config_dir, &home_dir)?;
    Ok(path_marker(&path))
}

fn get_hooks_status_paths(
    plugin_dir: &Option<Value>,
    config_dir: &Option<Value>,
    home_dir: &Option<Value>,
    vault_dir: &Option<Value>,
) -> Result<Map<String, Value>, String> {
    let p_dir = resolve_plugin_dir_path(plugin_dir)?;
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

/// Port of `get_hooks_status` (`scripts/vault_hooks.py:216`).
///
/// `plugin_dir`, `config_dir`, `home_dir` and `vault_dir` default to `None`.
pub fn get_hooks_status(
    plugin_dir: Option<serde_json::Value>,
    config_dir: Option<serde_json::Value>,
    home_dir: Option<serde_json::Value>,
    vault_dir: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Ok(Value::Object(get_hooks_status_paths(
        &plugin_dir,
        &config_dir,
        &home_dir,
        &vault_dir,
    )?))
}

fn error_result(message: &str) -> Value {
    let mut out = Map::new();
    out.insert("success".to_string(), json!(false));
    out.insert("error".to_string(), json!(message));
    Value::Object(out)
}

/// Port of `set_hooks_state` (`scripts/vault_hooks.py:297`).
///
/// `hooks_group`, `scope`, `plugin_dir`, `config_dir`, `home_dir` and
/// `vault_dir` have defaults in the source.
pub fn set_hooks_state(
    action: String,
    hooks_group: String,
    scope: String,
    plugin_dir: Option<serde_json::Value>,
    config_dir: Option<serde_json::Value>,
    home_dir: Option<serde_json::Value>,
    vault_dir: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    if action != "enable" && action != "disable" {
        return Ok(error_result(&format!("Unsupported action: {action}")));
    }
    let Some(selected_ids) = group_ids(&hooks_group) else {
        return Ok(error_result(&format!("Unknown hook group: {hooks_group}")));
    };
    if !["auto", "plugin", "user", "workspace"].contains(&scope.as_str()) {
        return Ok(error_result(&format!("Unknown scope: {scope}")));
    }
    let enable_flag = action == "enable";
    let p_dir = resolve_plugin_dir_path(&plugin_dir)?;
    let u_dir = resolve_user_config_dir_path(&config_dir, &home_dir)?;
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
        match write_result {
            Ok(()) => {}
            Err(message) => {
                let text = strip_error_class(&message);
                return Ok(error_result(&text));
            }
        }
        let mut status = get_hooks_status_paths(
            &Some(path_marker(&p_dir)),
            &Some(path_marker(&u_dir)),
            &home_dir,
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
        scope.as_str()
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

    let mut status = get_hooks_status_paths(
        &Some(path_marker(&p_dir)),
        &Some(path_marker(&u_dir)),
        &home_dir,
        &vault_dir,
    )?;
    status.insert("applied_scope".to_string(), json!(effective_scope));
    status.insert("action".to_string(), json!(action));
    status.insert(
        "selected_hooks".to_string(),
        json!(selected_ids.iter().collect::<Vec<_>>()),
    );
    Ok(Value::Object(status))
}

/// The source returns the exception text: `str(exc)` keeps the message and
/// drops the class the port carries in its `"Class: text"` encoding.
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
