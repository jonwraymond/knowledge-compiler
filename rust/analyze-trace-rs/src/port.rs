//! The Rust port of `skills/wikiskill/scripts/analyze_trace.py`.
//!
//! The signatures mirror the source; after changing one, run `rust-anything refresh`
//! to regenerate the bindings. `rust-anything diff` checks behavior against what the
//! source recorded.
//!
//! `main` stays in Python (a command-line entry point). The private helpers
//! (`redact`, `_is_user_correction`, `_normalize_signature`, `_slugify`,
//! `_build_candidate_proposals`, `_format_proposals_markdown`,
//! `_resolve_default_error_log`, `_resolve_proposal_dir`,
//! `_atomic_write_private_file`, `_load_error_traces`) are ported here.
//!
//! `src/pyconv.rs`, the Python shim and `src/lib.rs`'s `error` carry the same
//! path-marker additions as the vault crates, plus `SystemExit` for `sys.exit`.

#![forbid(unsafe_code)]

use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use kc_vault_shared::pypath::{
    is_file, path_from_any, py_abspath, py_expanduser, py_normpath, py_parts, py_path_name,
    py_resolve, py_type_name, value_string,
};
use kc_vault_shared::pystr::{py_float_repr, py_json_ascii_string, py_str, py_truthy};
use kc_vault_shared::pytext::{py_rstrip, py_strip};
use pyo3::prelude::*;
use serde_json::{Value, json};

const PROTECTED_FILENAMES: [&str; 4] = ["skill.md", "agents.md", "gemini.md", "claude.md"];
const O_NOFOLLOW: i32 = 0o400000;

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

fn io_error(e: &std::io::Error, path: &Path) -> String {
    os_error(e.raw_os_error().unwrap_or(0), &path.to_string_lossy())
}

fn take_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn path_exists(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}

fn path_is_dir(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false)
}

fn path_is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

fn path_parent(path: &Path) -> PathBuf {
    let s = kc_vault_shared::pypath::pure_path_string(&path.to_string_lossy());
    if s == "/" {
        return PathBuf::from("/");
    }
    if let Some((head, _)) = s.rsplit_once('/') {
        if head.is_empty() {
            PathBuf::from("/")
        } else {
            PathBuf::from(head)
        }
    } else {
        PathBuf::from(".")
    }
}

fn is_within(path: &Path, ancestor: &Path) -> bool {
    let p = py_normpath(&path.to_string_lossy());
    let a = py_normpath(&ancestor.to_string_lossy());
    if a == "/" {
        return p.starts_with('/');
    }
    p == a || p.starts_with(&format!("{a}/"))
}

// --- redaction ------------------------------------------------------------

static FALLBACK_SECRET_RES: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    vec![
        (
            Regex::new(r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----").expect("regex"),
            "[REDACTED_PRIVATE_KEY]",
        ),
        (
            Regex::new(r"\bAIza[0-9A-Za-z_-]{20,}\b").expect("regex"),
            "[REDACTED_API_KEY]",
        ),
        (
            Regex::new(r"\bya29\.[0-9A-Za-z._-]+\b").expect("regex"),
            "[REDACTED_OAUTH_TOKEN]",
        ),
        (
            Regex::new(r"\b(?:gh[pousr]|github_pat)_[A-Za-z0-9_]{20,}\b").expect("regex"),
            "[REDACTED_TOKEN]",
        ),
        (
            Regex::new(r"\bxox[baprs]-[A-Za-z0-9-]+\b").expect("regex"),
            "[REDACTED_TOKEN]",
        ),
        (
            Regex::new(r"\bAKIA[0-9A-Z]{16}\b").expect("regex"),
            "[REDACTED_AWS_KEY]",
        ),
        (
            Regex::new(r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]+\b").expect("regex"),
            "[REDACTED_JWT]",
        ),
        (
            Regex::new(r"(?i)\b(Bearer)\s+[A-Za-z0-9._+/=-]{8,}").expect("regex"),
            "${1} [REDACTED_TOKEN]",
        ),
        (
            Regex::new(r"(?i)\b(Basic)\s+[A-Za-z0-9+/=]{8,}").expect("regex"),
            "${1} [REDACTED_TOKEN]",
        ),
        (
            Regex::new(r#"(?i)\b([A-Z0-9_]*(?:TOKEN|SECRET|PASSWORD|PASSWD|API_KEY|ACCESS_KEY|CREDENTIAL)[A-Z0-9_]*)\s*=\s*(['"]?)[^\s'";]+(\2)"#).expect("regex"),
            "${1}=${2}[REDACTED]${3}",
        ),
        (
            Regex::new(r#"(?i)\b((?:token|secret|password|passwd|api[_-]?key|access[_-]?key|credential)\s*[:=]\s*)(['"]?)[^\s'";,]+(\2)"#).expect("regex"),
            "${1}${2}[REDACTED]${3}",
        ),
    ]
});

static CORRECTION_RES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"\bfailed\b",
        r"\berror\b",
        r"\bwrong\b",
        r"\bdoesn['’]?t\s+work\b",
        r"\bdidn['’]?t\s+work\b",
        r"\bnot\s+working\b",
        r"\bdon['’]?t\s+see\b",
        r"\binstead\b",
        r"\bincorrect\b",
        r"\bstop\s+doing\b",
        r"\bnever\s+(?:do|use|run|write)\b",
        r"\bno,\s+(?:don['’]?t|do\s+not|use|try|stop|that['’]?s|that\s+is|it['’]?s|it\s+is)\b",
    ]
    .iter()
    .map(|p| Regex::new(&format!("(?i){p}")).expect("regex"))
    .collect()
});

static DIGITS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d+\b").expect("regex"));
static ARG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"([\"'`])[^\"'`]{1,120}\1"#).expect("regex"));
static SPACES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("regex"));
static SLUG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9]+").expect("regex"));

/// The hook redactor, when `hooks.log_tool_failure` is importable from the
/// caller's `sys.path` (the source tries that import, then `scripts.hooks...`).
fn hook_redact_secrets(text: &str) -> Option<String> {
    Python::attach(|py| {
        for name in ["hooks.log_tool_failure", "scripts.hooks.log_tool_failure"] {
            if let Ok(module) = py.import(name)
                && let Ok(func) = module.getattr("redact_secrets")
            {
                return match func.call1((text,)) {
                    Ok(out) => out.extract::<String>().ok(),
                    Err(_) => Some(text.to_string()),
                };
            }
        }
        None
    })
}

/// `_redact_proposal_text(text)`.
fn redact_proposal_text(text: &str) -> String {
    // Without the hook importable the source only runs its fallback patterns
    // (and does not apply the hook's length cap).
    let mut redacted = match hook_redact_secrets(text) {
        Some(value) => value,
        None => text.to_string(),
    };
    for (pat, repl) in FALLBACK_SECRET_RES.iter() {
        redacted = pat.replace_all(&redacted, *repl).to_string();
    }
    redacted
}

/// `_is_user_correction(text)`.
fn is_user_correction(text: &str) -> bool {
    CORRECTION_RES
        .iter()
        .any(|pat| pat.is_match(text).unwrap_or(false))
}

/// `_normalize_signature(text)`.
fn normalize_signature(text: &str) -> String {
    let clean = py_strip(&redact_proposal_text(text)).to_string();
    let clean = DIGITS_RE.replace_all(&clean, "<N>").to_string();
    let clean = ARG_RE.replace_all(&clean, "<ARG>").to_string();
    let clean = SPACES_RE.replace_all(&clean, " ").to_string();
    let clean = py_strip(&clean).to_lowercase();
    take_chars(&clean, 120)
}

/// `_slugify(text)`.
fn slugify(text: &str) -> String {
    let slug = SLUG_RE.replace_all(&text.to_lowercase(), "-").to_string();
    let slug = slug.trim_matches('-').to_string();
    let short = take_chars(&slug, 40);
    if short.is_empty() {
        "guardrail".to_string()
    } else {
        short
    }
}

// --- default paths --------------------------------------------------------

fn env_raw(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

fn sorted_child_dirs(root: &Path) -> Vec<PathBuf> {
    let mut children: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            children.push(entry.path());
        }
    }
    children.sort_by_key(|p| {
        py_parts(&p.to_string_lossy())
            .iter()
            .map(|part| part.to_lowercase())
            .collect::<Vec<_>>()
    });
    children
}

/// `_resolve_default_error_log()`.
fn resolve_default_error_log() -> Result<Option<PathBuf>, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let xdg_state = py_strip(&env_raw("XDG_STATE_HOME")).to_string();
    if !xdg_state.is_empty() {
        candidates.push(
            py_expanduser(Path::new(&xdg_state))
                .join("knowledge-compiler")
                .join("logs")
                .join("error_traces.jsonl"),
        );
    }
    for env_key in [
        "PLUGIN_DATA",
        "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
        "KC_DATA_DIR",
    ] {
        let val = py_strip(&env_raw(env_key)).to_string();
        if !val.is_empty() {
            candidates.push(
                py_expanduser(Path::new(&val))
                    .join("logs")
                    .join("error_traces.jsonl"),
            );
        }
    }
    let gemini_root = py_expanduser(Path::new("~/.gemini"));
    if path_is_dir(&gemini_root) {
        let mut discovered: Vec<PathBuf> = Vec::new();
        for child in sorted_child_dirs(&gemini_root) {
            if !path_is_dir(&child) || path_is_symlink(&child) {
                continue;
            }
            let cand = child
                .join("plugin_data")
                .join("knowledge-compiler")
                .join("logs")
                .join("error_traces.jsonl");
            if is_file(&cand) && !path_is_symlink(&cand) {
                discovered.push(cand);
            }
        }
        let mut keyed: Vec<(f64, String, PathBuf)> = Vec::new();
        for p in discovered {
            let mtime = std::fs::metadata(&p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            keyed.push((mtime, p.to_string_lossy().to_string(), p));
        }
        keyed.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.1.cmp(&a.1))
        });
        candidates.extend(keyed.into_iter().map(|(_, _, p)| p));
    }
    candidates.push(
        py_expanduser(Path::new("~/.local/share/knowledge-compiler"))
            .join("logs")
            .join("error_traces.jsonl"),
    );
    candidates.push(
        py_expanduser(Path::new("~/.local/state/knowledge-compiler"))
            .join("logs")
            .join("error_traces.jsonl"),
    );
    for cand in candidates {
        if is_file(&cand) {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

/// `_resolve_proposal_dir(proposal_dir)`.
fn resolve_proposal_dir(proposal_dir: Option<&Value>) -> Result<PathBuf, String> {
    let raw_target: PathBuf = if let Some(value) = proposal_dir {
        py_expanduser(&path_from_any(value)?)
    } else {
        let xdg_state = py_strip(&env_raw("XDG_STATE_HOME")).to_string();
        let mut plugin_data = env_raw("PLUGIN_DATA");
        if plugin_data.is_empty() {
            plugin_data = env_raw("ANTIGRAVITY_EXECUTABLE_DATA_DIR");
        }
        if plugin_data.is_empty() {
            plugin_data = env_raw("KC_DATA_DIR");
        }
        let plugin_data = py_strip(&plugin_data).to_string();
        if !xdg_state.is_empty() {
            py_expanduser(Path::new(&xdg_state))
                .join("knowledge-compiler")
                .join("proposals")
        } else if !plugin_data.is_empty() {
            py_expanduser(Path::new(&plugin_data)).join("proposals")
        } else {
            py_expanduser(Path::new("~/.local/share/knowledge-compiler")).join("proposals")
        }
    };
    let raw_str = raw_target.to_string_lossy().to_string();
    if PROTECTED_FILENAMES.contains(&py_path_name(&raw_str).to_lowercase().as_str()) {
        return Err(format!(
            "ValueError: Refusing protected instruction path for proposal output: {raw_str}"
        ));
    }
    if path_is_symlink(&raw_target) {
        return Err(format!(
            "ValueError: Refusing symlinked proposal directory: {raw_str}"
        ));
    }
    for part in py_parts(&raw_str) {
        if part.to_lowercase() == "wiki" {
            return Err(format!(
                "ValueError: Refusing proposal directory inside wiki subtree: {raw_str}"
            ));
        }
    }

    let abs_target = PathBuf::from(py_abspath(&raw_str));
    let resolved_target = py_resolve(&abs_target);

    let mut cur = abs_target.clone();
    loop {
        let parent = path_parent(&cur);
        if cur == parent {
            break;
        }
        if path_is_symlink(&cur) {
            return Err(format!(
                "ValueError: Refusing symlinked ancestor in proposal path: {}",
                cur.to_string_lossy()
            ));
        }
        if path_is_dir(&cur.join("wiki")) && is_file(&cur.join("index.md")) {
            return Err(format!(
                "ValueError: Refusing proposal directory inside vault root '{}': {raw_str}",
                cur.to_string_lossy()
            ));
        }
        cur = parent;
    }

    for env_v in ["OBSIDIAN_VAULT_PATH", "KC_VAULT_PATH"] {
        let v_raw = py_strip(&env_raw(env_v)).to_string();
        if !v_raw.is_empty() {
            let v_resolved = py_resolve(&py_expanduser(Path::new(&v_raw)));
            if is_within(&resolved_target, &v_resolved) {
                return Err(format!(
                    "ValueError: Refusing proposal directory inside ${env_v} ('{}'): {raw_str}",
                    v_resolved.to_string_lossy()
                ));
            }
        }
    }

    if !path_exists(&abs_target) {
        std::fs::create_dir_all(&abs_target).map_err(|e| io_error(&e, &abs_target))?;
    } else if !path_is_dir(&abs_target) {
        return Err(os_error(17, &abs_target.to_string_lossy()));
    }
    std::fs::set_permissions(&abs_target, std::fs::Permissions::from_mode(0o700))
        .map_err(|e| io_error(&e, &abs_target))?;
    Ok(abs_target)
}

// --- private atomic write ------------------------------------------------

fn token_hex4() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seed = nanos ^ ((std::process::id() as u128) << 32);
    let mut state = seed as u64;
    let mut out = String::new();
    for _ in 0..8 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let nibble = (state >> 60) as u32 & 0xf;
        out.push(char::from_digit(nibble, 16).unwrap_or('0'));
    }
    out
}

/// `_atomic_write_private_file(target, content)`.
fn atomic_write_private_file(target: &Path, content: &str) -> Result<(), String> {
    let parent = path_parent(target);
    if path_is_symlink(target) || path_is_symlink(&parent) {
        return Err(format!(
            "ValueError: Refusing symlink proposal target: {}",
            target.to_string_lossy()
        ));
    }
    let name = py_path_name(&target.to_string_lossy());
    let tmp_path = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        token_hex4()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(O_NOFOLLOW)
        .mode(0o600)
        .open(&tmp_path)
        .map_err(|e| io_error(&e, &tmp_path))?;
    let result = (|| -> Result<(), String> {
        std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| io_error(&e, &tmp_path))?;
        file.write_all(content.as_bytes())
            .map_err(|e| io_error(&e, &tmp_path))?;
        file.flush().map_err(|e| io_error(&e, &tmp_path))?;
        file.sync_all().map_err(|e| io_error(&e, &tmp_path))?;
        drop(file);
        std::fs::rename(&tmp_path, target).map_err(|e| io_error(&e, target))?;
        std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| io_error(&e, target))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    result
}

// --- trace loading --------------------------------------------------------

/// Python text mode's universal newlines.
fn universal_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            lines.push(text[start..i].to_string());
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 1;
            }
            i += 1;
            start = i;
        } else if bytes[i] == b'\n' {
            lines.push(text[start..i].to_string());
            i += 1;
            start = i;
        } else {
            i += 1;
        }
    }
    if start < bytes.len() {
        lines.push(text[start..].to_string());
    }
    lines
}

fn read_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| io_error(&e, path))?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

/// `_load_error_traces(err_path)`.
fn load_error_traces(err_path: &Path) -> Result<Vec<Value>, String> {
    let text = read_text(err_path)?;
    let mut records: Vec<Value> = Vec::new();
    for (idx, raw_line) in universal_lines(&text).iter().enumerate() {
        let line = py_strip(raw_line).to_string();
        if line.is_empty() {
            continue;
        }
        let rec: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let Value::Object(map) = &rec else {
            continue;
        };
        let raw_tool = map.get("tool_name").cloned().unwrap_or(json!("unknown"));
        let norm_tool = if matches!(raw_tool, Value::Object(_)) {
            let name = raw_tool.get("name").cloned().unwrap_or(Value::Null);
            let chosen = if py_truthy(&name) {
                name
            } else {
                json!("unknown")
            };
            py_str(&chosen)
        } else if py_truthy(&raw_tool) {
            py_str(&raw_tool)
        } else {
            "unknown".to_string()
        };
        let error_value = map.get("error").cloned().unwrap_or(json!(""));
        let error_text = redact_proposal_text(&take_chars(&py_str(&error_value), 300));
        records.push(json!({
            "line": idx + 1,
            "timestamp": map.get("timestamp").cloned().unwrap_or(json!("")),
            "harness": map.get("harness").cloned().unwrap_or(json!("")),
            "tool_name": norm_tool,
            "step_index": map.get("step_index").cloned().unwrap_or(Value::Null),
            "conversation_id": map.get("conversation_id").cloned().unwrap_or(Value::Null),
            "error": error_text,
        }));
    }
    Ok(records)
}

// --- proposals ------------------------------------------------------------

fn record_str(rec: &Value, key: &str) -> String {
    match rec.get(key) {
        Some(v) if py_truthy(v) => py_str(v),
        _ => String::new(),
    }
}

/// `_build_candidate_proposals(errors, error_traces, corrections)`.
fn build_candidate_proposals(
    errors: &[Value],
    error_traces: &[Value],
    corrections: &[Value],
) -> Vec<Value> {
    let mut err_clusters: Vec<(String, Value)> = Vec::new();
    let bump = |clusters: &mut Vec<(String, Value)>, key: String, tool: String, sample: String| {
        let idx = match clusters.iter().position(|(k, _)| *k == key) {
            Some(i) => i,
            None => {
                clusters.push((
                    key.clone(),
                    json!({"tool": tool, "samples": [], "count": 0}),
                ));
                clusters.len() - 1
            }
        };
        let bucket = &mut clusters[idx].1;
        let count = bucket.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
        if let Some(obj) = bucket.as_object_mut() {
            obj.insert("count".to_string(), json!(count));
            if let Some(Value::Array(samples)) = obj.get_mut("samples")
                && samples.len() < 5
            {
                samples.push(Value::String(sample));
            }
        }
    };

    for err in error_traces {
        let tool_raw = record_str(err, "tool_name");
        let tool_trimmed = py_strip(&tool_raw).to_string();
        let tool = if tool_trimmed.is_empty() {
            "tool".to_string()
        } else {
            tool_trimmed
        };
        let raw_msg = redact_proposal_text(&record_str(err, "error"));
        let sig = format!("{}::{}", tool.to_lowercase(), normalize_signature(&raw_msg));
        let sample = format!("[{tool}] {}", take_chars(&raw_msg, 200));
        bump(&mut err_clusters, sig, tool, sample);
    }

    for err in errors {
        let raw_msg = redact_proposal_text(&record_str(err, "summary"));
        let sig = format!("transcript::{}", normalize_signature(&raw_msg));
        let sample = take_chars(&raw_msg, 200);
        bump(&mut err_clusters, sig, "transcript".to_string(), sample);
    }

    let mut corr_clusters: Vec<(String, Vec<String>)> = Vec::new();
    for corr in corrections {
        let raw_c = redact_proposal_text(&record_str(corr, "content"));
        let sig = normalize_signature(&raw_c);
        let idx = match corr_clusters.iter().position(|(k, _)| *k == sig) {
            Some(i) => i,
            None => {
                corr_clusters.push((sig.clone(), Vec::new()));
                corr_clusters.len() - 1
            }
        };
        if corr_clusters[idx].1.len() < 5 {
            corr_clusters[idx].1.push(take_chars(&raw_c, 200));
        }
    }

    let mut proposals: Vec<Value> = Vec::new();
    let mut idx = 1i64;

    let mut sorted_err = err_clusters;
    sorted_err.sort_by(|a, b| {
        let ac = a.1.get("count").and_then(Value::as_i64).unwrap_or(0);
        let bc = b.1.get("count").and_then(Value::as_i64).unwrap_or(0);
        bc.cmp(&ac).then(a.0.cmp(&b.0))
    });
    for (_sig, bucket) in sorted_err.iter().take(10) {
        let tool_lbl = bucket
            .get("tool")
            .map(py_str)
            .unwrap_or_else(|| "tool".to_string());
        let samples: Vec<Value> = bucket
            .get("samples")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let sample_line = match samples.first() {
            Some(v) => py_str(v),
            None => tool_lbl.clone(),
        };
        let guardrail = format!(
            "Before calling `{tool_lbl}`, validate inputs and pre-check error conditions (observed trigger: {}).",
            take_chars(&sample_line, 140)
        );
        let diff_preview = format!(
            "--- baseline/SKILL.md\n+++ candidate/SKILL.md\n@@ -0,0 +1,2 @@\n+### Guardrail: `{tool_lbl}`\n+- {guardrail}\n"
        );
        let count = bucket.get("count").cloned().unwrap_or(json!(0));
        proposals.push(json!({
            "proposal_id": format!("prop-{idx:03}-{}", slugify(&tool_lbl)),
            "category": "tool-error-guardrail",
            "trigger_count": count,
            "evidence": samples,
            "proposed_guardrail": guardrail,
            "diff_preview": diff_preview,
        }));
        idx += 1;
    }

    let mut sorted_corr = corr_clusters;
    sorted_corr.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    for (sig, samples) in sorted_corr.iter().take(10) {
        let sample_line = match samples.first() {
            Some(s) => s.clone(),
            None => sig.clone(),
        };
        let guardrail = format!(
            "Enforce user-specified workflow constraint derived from explicit feedback: {}",
            take_chars(&sample_line, 160)
        );
        let diff_preview = format!(
            "--- baseline/SKILL.md\n+++ candidate/SKILL.md\n@@ -0,0 +1,2 @@\n+### Guardrail: User Correction\n+- {guardrail}\n"
        );
        let evidence: Vec<Value> = samples.iter().cloned().map(Value::String).collect();
        proposals.push(json!({
            "proposal_id": format!("prop-{idx:03}-user-correction"),
            "category": "user-correction-directive",
            "trigger_count": samples.len(),
            "evidence": evidence,
            "proposed_guardrail": guardrail,
            "diff_preview": diff_preview,
        }));
        idx += 1;
    }

    proposals
}

/// `_format_proposals_markdown(proposals)`.
fn format_proposals_markdown(proposals: &[Value]) -> String {
    let mut lines: Vec<String> = vec![
        "# WikiSkill Diff-Only Evolution Proposals".to_string(),
        String::new(),
        "Review and evaluate with `vault-wikiskill-eval` before editing any `SKILL.md` manually."
            .to_string(),
        String::new(),
    ];
    if proposals.is_empty() {
        lines.push("_No recurring tool errors or explicit user corrections detected._".to_string());
        return lines.join("\n") + "\n";
    }
    for prop in proposals {
        let prop_id = prop.get("proposal_id").map(py_str).unwrap_or_default();
        let category = prop.get("category").map(py_str).unwrap_or_default();
        let count = prop.get("trigger_count").map(py_str).unwrap_or_default();
        let guardrail = prop
            .get("proposed_guardrail")
            .map(py_str)
            .unwrap_or_default();
        lines.push(format!("## {prop_id} (`{category}`, count={count})"));
        lines.push(format!("- **Proposed Guardrail**: {guardrail}"));
        lines.push("- **Evidence**:".to_string());
        if let Some(Value::Array(evidence)) = prop.get("evidence") {
            for ev in evidence {
                lines.push(format!("  - `{}`", py_str(ev)));
            }
        }
        lines.push(String::new());
        lines.push("```diff".to_string());
        let preview = prop.get("diff_preview").map(py_str).unwrap_or_default();
        lines.push(py_rstrip(&preview).to_string());
        lines.push("```".to_string());
        lines.push(String::new());
    }
    lines.join("\n")
}

/// CPython `json.dumps(value, indent=2)` (`ensure_ascii=True`).
fn json_dumps_indent2(value: &Value, level: usize) -> String {
    let pad = "  ".repeat(level);
    let inner_pad = "  ".repeat(level + 1);
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                if n.is_f64() {
                    py_float_repr(i as f64)
                } else {
                    i.to_string()
                }
            } else if let Some(u) = n.as_u64() {
                if n.is_f64() {
                    py_float_repr(u as f64)
                } else {
                    u.to_string()
                }
            } else {
                py_float_repr(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::String(s) => py_json_ascii_string(s),
        Value::Array(items) => {
            if items.is_empty() {
                return "[]".to_string();
            }
            let parts: Vec<String> = items
                .iter()
                .map(|item| format!("{inner_pad}{}", json_dumps_indent2(item, level + 1)))
                .collect();
            format!("[\n{}\n{pad}]", parts.join(",\n"))
        }
        Value::Object(map) => {
            if map.is_empty() {
                return "{}".to_string();
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| {
                    format!(
                        "{inner_pad}{}: {}",
                        py_json_ascii_string(k),
                        json_dumps_indent2(v, level + 1)
                    )
                })
                .collect();
            format!("{{\n{}\n{pad}}}", parts.join(",\n"))
        }
    }
}

// --- public API -----------------------------------------------------------

/// Port of `analyze_transcript` (`skills/wikiskill/scripts/analyze_trace.py:435`).
///
/// `transcript_path` defaults to `None` in the source.
///
/// `error_log_path` defaults to `None` in the source.
///
/// `propose` defaults to `False` in the source.
///
/// `proposal_dir` defaults to `None` in the source.
pub fn analyze_transcript(
    transcript_path: Option<serde_json::Value>,
    error_log_path: Option<serde_json::Value>,
    propose: bool,
    proposal_dir: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let mut errors: Vec<Value> = Vec::new();
    let mut corrections: Vec<Value> = Vec::new();
    let mut step_count: i64 = 0;
    let mut resolved_transcript: Option<String> = None;

    if let Some(raw_path) = transcript_path.as_ref() {
        let path = path_from_any(raw_path)?;
        if !path_exists(&path) {
            eprintln!("Error: Transcript not found at {}", value_string(raw_path));
            return Err("SystemExit: 1".to_string());
        }
        resolved_transcript = Some(path.to_string_lossy().to_string());
        let text = read_text(&path)?;
        for (idx, raw_line) in universal_lines(&text).iter().enumerate() {
            let line_num = (idx + 1) as i64;
            let line = py_strip(raw_line).to_string();
            if line.is_empty() {
                continue;
            }
            let entry: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let Value::Object(map) = &entry else {
                continue;
            };
            step_count += 1;
            let step_type = map.get("type").cloned().unwrap_or(json!(""));
            let status = map.get("status").cloned().unwrap_or(json!(""));
            let content = map.get("content").cloned().unwrap_or(json!(""));
            let raw_content = py_str(&content);

            if status.as_str() == Some("ERROR")
                || raw_content.contains("Encountered error in tool execution")
            {
                errors.push(json!({
                    "step_index": map.get("step_index").cloned().unwrap_or(json!(line_num)),
                    "created_at": map.get("created_at").cloned().unwrap_or(json!("")),
                    "summary": redact_proposal_text(&take_chars(&raw_content, 300)),
                }));
            }

            if step_type.as_str() == Some("USER_INPUT") {
                let source = map.get("source").cloned();
                let source_ok = match &source {
                    None | Some(Value::Null) => true,
                    Some(v) => v.as_str() == Some("USER_EXPLICIT"),
                };
                if source_ok
                    && !raw_content.contains("<SYSTEM_MESSAGE>")
                    && is_user_correction(&raw_content)
                {
                    let source_value = match &source {
                        Some(v) if py_truthy(v) => v.clone(),
                        _ => json!("USER_EXPLICIT"),
                    };
                    corrections.push(json!({
                        "step_index": map.get("step_index").cloned().unwrap_or(json!(line_num)),
                        "source": source_value,
                        "content": redact_proposal_text(&take_chars(&raw_content, 300)),
                    }));
                }
            }

            let tool_calls = map.get("tool_calls").cloned().unwrap_or(Value::Null);
            if py_truthy(&tool_calls) {
                match &tool_calls {
                    Value::Array(items) => {
                        for tc in items {
                            if tc.is_object() {
                                // only tracked for the unused `tool_calls` list
                            }
                        }
                    }
                    Value::Object(_) | Value::String(_) => {}
                    other => {
                        return Err(format!(
                            "TypeError: '{}' object is not iterable",
                            py_type_name(other)
                        ));
                    }
                }
            }
        }
    }

    let explicit_error_log = error_log_path.is_some();
    let mut error_traces: Vec<Value> = Vec::new();
    let mut resolved_error_log: Option<String> = None;

    if let Some(raw_err) = error_log_path.as_ref() {
        let err_path = py_expanduser(&path_from_any(raw_err)?);
        if !path_exists(&err_path) {
            eprintln!("Error: Error log not found at {}", value_string(raw_err));
            return Err("SystemExit: 1".to_string());
        }
        resolved_error_log = Some(err_path.to_string_lossy().to_string());
        error_traces = load_error_traces(&err_path)?;
    } else if let Some(default_err) = resolve_default_error_log()? {
        resolved_error_log = Some(default_err.to_string_lossy().to_string());
        error_traces = load_error_traces(&default_err)?;
    }

    let transcript_error_count = errors.len() as i64;
    let error_trace_count = error_traces.len() as i64;
    let total_tool_errors = if explicit_error_log || transcript_path.is_none() {
        transcript_error_count + error_trace_count
    } else {
        transcript_error_count
    };

    let mut report = json!({
        "transcript_file": resolved_transcript.clone().map(Value::String).unwrap_or(Value::Null),
        "error_log_file": resolved_error_log.clone().map(Value::String).unwrap_or(Value::Null),
        "total_steps": step_count,
        "tool_error_count": total_tool_errors,
        "transcript_error_count": transcript_error_count,
        "error_trace_count": error_trace_count,
        "user_correction_count": corrections.len() as i64,
        "errors": errors.clone(),
        "error_traces": error_traces.clone(),
        "corrections": corrections.clone(),
    });

    if propose {
        let out_dir = resolve_proposal_dir(proposal_dir.as_ref())?;
        let proposals = build_candidate_proposals(&errors, &error_traces, &corrections);
        let json_file = out_dir.join("latest_proposals.json");
        let md_file = out_dir.join("latest_proposals.md");
        let payload = json!({
            "transcript_file": resolved_transcript.clone().map(Value::String).unwrap_or(Value::Null),
            "error_log_file": resolved_error_log.clone().map(Value::String).unwrap_or(Value::Null),
            "proposals": proposals.clone(),
        });
        let json_text = format!("{}\n", json_dumps_indent2(&payload, 0));
        atomic_write_private_file(&json_file, &json_text)?;
        atomic_write_private_file(&md_file, &format_proposals_markdown(&proposals))?;
        if let Some(obj) = report.as_object_mut() {
            obj.insert("proposals".to_string(), Value::Array(proposals));
            obj.insert(
                "proposal_file".to_string(),
                Value::String(json_file.to_string_lossy().to_string()),
            );
            obj.insert(
                "proposal_markdown_file".to_string(),
                Value::String(md_file.to_string_lossy().to_string()),
            );
        }
    }

    Ok(report)
}
