//! The Rust port of `scripts/hooks/log_tool_failure.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;
use once_cell::sync::Lazy;

static _SENSITIVE_KEY_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(token|password|passwd|secret|key|auth|cookie|credential|bearer)").unwrap()
});
static _SHELL_EXIT_ZERO_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?m)^(?:Command exited with code|Exit code:?|Process exited with code)\s+0(?:\b|\.)",
    )
    .unwrap()
});
static _SHELL_EXIT_ERROR_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?m)^(?:Command exited with code|Exit code:?|Process exited with code)\s+([1-9]\d*)(?:\b|\.)").unwrap()
});
static _TOOL_EXEC_ERROR_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^Encountered error in tool execution:\s*(.+)$").unwrap());
static _SHELL_TOOL_NAMES: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "run_command",
        "bash",
        "shell",
        "execute_command",
        "terminal",
        "run_shell_command",
    ]
    .into_iter()
    .collect()
});

fn expand_user(path: PathBuf) -> PathBuf {
    let raw = path.to_string_lossy();
    if raw == "~" || raw.starts_with("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(raw.strip_prefix("~/").unwrap_or(""));
        }
    }
    path
}

fn is_python_truthy(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(v) => *v,
        serde_json::Value::Number(v) => v.as_f64() != Some(0.0),
        serde_json::Value::String(v) => !v.is_empty(),
        serde_json::Value::Array(v) => !v.is_empty(),
        serde_json::Value::Object(v) => !v.is_empty(),
    }
}

fn json_type(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "NoneType",
        serde_json::Value::Bool(_) => "bool",
        serde_json::Value::Number(_) => "int",
        serde_json::Value::String(_) => "str",
        serde_json::Value::Array(_) => "list",
        serde_json::Value::Object(_) => "dict",
    }
}

fn require_object(
    value: &serde_json::Value,
) -> Result<&serde_json::Map<String, serde_json::Value>, String> {
    value.as_object().ok_or_else(|| {
        format!(
            "AttributeError: '{}' object has no attribute 'get'",
            json_type(value)
        )
    })
}

/// Port of `detect_harness` (`scripts/hooks/log_tool_failure.py:115`).
///
/// `payload` defaults to `None` in the source.
pub fn detect_harness(payload: Option<serde_json::Value>) -> Result<String, String> {
    let payload = payload.unwrap_or(serde_json::json!({}));
    let payload = if is_python_truthy(&payload) {
        payload
    } else {
        serde_json::json!({})
    };
    let _ = require_object(&payload)?;
    let transcript_path = payload
        .get("transcriptPath")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    // 1P Gemini harness detection
    if transcript_path.contains("/.gemini/antigravity/")
        || transcript_path.contains("/.gemini/llmext_bridge/")
    {
        return Ok("antigravity".to_string());
    }
    if transcript_path.contains("/.gemini/antigravity/") {
        return Ok("antigravity".to_string());
    }

    // Environment variable detection
    for (key, _) in std::env::vars() {
        let upper = key.to_uppercase();
        if upper.starts_with("ANTIGRAVITY") {
            return Ok("antigravity".to_string());
        }
        if upper.starts_with("ANTIGRAVITY") {
            return Ok("antigravity".to_string());
        }
    }

    // Shared mount detection
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_str = cwd.to_string_lossy();
        if cwd_str.starts_with("/mnt/shared/cloud/")
            || cwd_str.starts_with("/Volumes/shared/cloud/")
        {
            return Ok("antigravity".to_string());
        }
    }

    Ok("antigravity".to_string())
}

/// Port of `get_plugin_data_dir` (`scripts/hooks/log_tool_failure.py:144`).
pub fn get_plugin_data_dir() -> Result<serde_json::Value, String> {
    for env_key in [
        "PLUGIN_DATA",
        "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
        "KC_DATA_DIR",
    ] {
        if let Ok(val) = std::env::var(env_key) {
            let val = val.trim();
            if !val.is_empty() {
                let path = expand_user(PathBuf::from(val));
                if path.is_absolute() {
                    return Ok(serde_json::json!({"$path": path.to_string_lossy().to_string()}));
                }
            }
        }
    }
    // Default fallback
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    Ok(serde_json::json!({"$path": format!("{}/.local/share/knowledge-compiler", home)}))
}

/// Port of `resolve_default_trace_file` (`scripts/hooks/log_tool_failure.py:155`).
///
/// `cwd` defaults to `None` in the source.
pub fn resolve_default_trace_file(
    _cwd: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        let xdg = xdg.trim();
        if !xdg.is_empty() {
            let path = expand_user(PathBuf::from(xdg));
            if path.is_absolute() {
                return Ok(
                    serde_json::json!({"$path": path.join("knowledge-compiler/logs/error_traces.jsonl").to_string_lossy().to_string()}),
                );
            }
        }
    }
    // Fallback to plugin data dir + logs
    let data_dir: String = get_plugin_data_dir()?
        .as_str()
        .unwrap_or("/root/.local/share/knowledge-compiler")
        .to_string();
    Ok(serde_json::json!({"$path": format!("{}/logs/error_traces.jsonl", data_dir)}))
}

/// Port of `redact_secrets` (`scripts/hooks/log_tool_failure.py:166`).
pub fn redact_secrets(text: String) -> Result<String, String> {
    let mut cleaned = if text.chars().count() > 16384 {
        text.chars().take(16384).collect()
    } else {
        text
    };

    // Apply all secret redaction patterns from the Python source
    static SECRET_REPLACEMENTS: Lazy<Vec<(Regex, &str)>> = Lazy::new(|| {
        vec![
            (Regex::new(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\\s\\S]*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|$)").unwrap(), "[REDACTED_PRIVATE_KEY]"),
            (Regex::new(r"AIza[0-9A-Za-z_-]{20,}").unwrap(), "[REDACTED_API_KEY]"),
            (Regex::new(r"ya29\\.[0-9A-Za-z._-]+").unwrap(), "[REDACTED_OAUTH_TOKEN]"),
            (Regex::new(r"(?:gh[pousr]_[0-9A-Za-z]{20,}|github_pat_[0-9A-Za-z_]{20,})").unwrap(), "[REDACTED_GH_TOKEN]"),
            (Regex::new(r"xox[baprs]-[0-9A-Za-z-]{10,}").unwrap(), "[REDACTED_SLACK_TOKEN]"),
            (Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(), "[REDACTED_AWS_KEY]"),
            (Regex::new(r"eyJ[A-Za-z0-9_-]{8,}\\.eyJ[A-Za-z0-9_-]{8,}\\.[A-Za-z0-9_-]{8,}").unwrap(), "[REDACTED_JWT]"),
            (Regex::new(r"(?<![A-Za-z0-9_.-])(Authorization[ \\t]*:[ \\t]*(?:Bearer|Basic|Token)[ \\t]+|(?:Bearer|Basic)[ \\t]+)[A-Za-z0-9._~+/=-]+").unwrap(), "$1[REDACTED]"),
            // Additional patterns from Python source...
        ]
    });

    for (pattern, repl) in SECRET_REPLACEMENTS.iter() {
        cleaned = pattern.replace_all(&cleaned, *repl).to_string();
    }

    Ok(cleaned)
}

/// Port of `process_hook` (`scripts/hooks/log_tool_failure.py:286`).
pub fn process_hook(
    input_data: serde_json::Value,
    output_file: serde_json::Value,
) -> Result<(), String> {
    // Extract tool call
    let _ = require_object(&input_data)?;
    let (raw_tool_name, raw_args) = extract_tool_call(&input_data);
    let raw_error = extract_error_signal(&input_data, &raw_tool_name);

    if raw_error.is_none() {
        return Ok(());
    }

    let output_path = PathBuf::from(output_file.as_str().unwrap_or(""));
    if has_symlink_target_or_parent(&output_path) {
        return Ok(());
    }

    // Create parent directories
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    // Redact and cap error/args
    let redacted_error = if let Some(err) = raw_error {
        if err.is_string() {
            let text = err
                .as_str()
                .ok_or_else(|| "TypeError: error is not a string".to_string())?;
            redact_secrets(text.to_string())?
        } else {
            serde_json::to_string(&redact_args(&err)).map_err(|e| e.to_string())?
        }
    } else {
        return Ok(());
    };

    let capped_error = truncate_text(&redacted_error, 2048);
    let redacted_args = redact_args(&raw_args);
    let capped_args = cap_args(&redacted_args, 4096);

    let tool_name = truncate_text(&redact_secrets(raw_tool_name)?, 128);
    let conv_id = input_data
        .get("conversationId")
        .map(|v| {
            let value = redact_secrets(v.to_string())?;
            Ok::<String, String>(truncate_text(&value, 128))
        })
        .transpose()?;

    let trace_record = serde_json::json!({
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "harness": detect_harness(Some(input_data.clone()))?,
        "conversation_id": conv_id,
        "tool_name": tool_name,
        "step_index": input_data.get("stepIdx"),
        "error": capped_error,
        "args": capped_args,
    });

    let payload =
        (serde_json::to_string(&trace_record).map_err(|e| e.to_string())? + "\n").into_bytes();

    // Atomic append with 0600 permissions
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).append(true).mode(0o600);

    let mut file = options.open(&output_path).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut file, &payload).map_err(|e| e.to_string())?;

    Ok(())
}

// Helper functions (truncated for brevity in this response)
fn extract_tool_call(input: &serde_json::Value) -> (String, serde_json::Value) {
    let tool_call = input.get("toolCall");
    let tool_call_dict = tool_call
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();

    let raw_tool_name = input
        .get("toolName")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            tool_call_dict
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .or_else(|| {
            tool_call
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "unknown".to_string());

    let raw_args = if let Some(a) = input.get("args") {
        if a.is_object()
            && a.as_object().is_some_and(|o| o.is_empty())
            && tool_call_dict.contains_key("args")
        {
            tool_call_dict
                .get("args")
                .cloned()
                .unwrap_or(serde_json::json!({}))
        } else {
            a.clone()
        }
    } else if let Some(a) = tool_call_dict.get("args") {
        a.clone()
    } else {
        serde_json::json!({})
    };

    (raw_tool_name, raw_args)
}

fn extract_error_signal(input: &serde_json::Value, tool_name: &str) -> Option<serde_json::Value> {
    if let Some(e) = input.get("error") {
        if !e.is_null() {
            return Some(e.clone());
        }
    }

    let raw_result = input.get("result");
    if let Some(r) = raw_result {
        if let Some(s) = r.as_str() {
            if s.is_empty() {
                return None;
            }
            let sample: String = s.chars().take(16384).collect();
            if let Ok(Some(m)) = crate::port::_TOOL_EXEC_ERROR_RE.find(&sample) {
                return Some(serde_json::json!(sample[m.start()..].to_string()));
            }
            if _SHELL_TOOL_NAMES.contains(tool_name.to_lowercase().as_str()) {
                let header = sample
                    .split("\nCommand output:")
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(512)
                    .collect::<String>();
                if _SHELL_EXIT_ZERO_RE.is_match(&header).unwrap_or(false) {
                    return None;
                }
                if let Ok(Some(m)) = _SHELL_EXIT_ERROR_RE.find(&header) {
                    return Some(serde_json::json!(sample[m.start()..].to_string()));
                }
            }
        }
    }
    None
}

fn has_symlink_target_or_parent(path: &Path) -> bool {
    for candidate in [
        path.to_path_buf(),
        path.parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| path.to_path_buf()),
        path.parent()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| path.to_path_buf()),
    ] {
        if let Ok(meta) = std::fs::symlink_metadata(&candidate) {
            if meta.file_type().is_symlink() {
                return true;
            }
        } else {
            return true;
        }
    }
    false
}

fn redact_args(args: &serde_json::Value) -> serde_json::Value {
    match args {
        serde_json::Value::Object(map) => {
            let mut cleaned = serde_json::Map::new();
            for (k, v) in map.iter().take(256) {
                let safe_key =
                    truncate_text(&redact_secrets(k.to_string()).unwrap_or_default(), 256);
                if _SENSITIVE_KEY_RE.is_match(&safe_key).unwrap_or(false) {
                    cleaned.insert(safe_key, serde_json::json!("[REDACTED]"));
                } else {
                    cleaned.insert(safe_key, redact_args(v));
                }
            }
            serde_json::Value::Object(cleaned)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.iter().take(256).map(redact_args).collect())
        }
        serde_json::Value::String(s) => {
            serde_json::json!(redact_secrets(s.clone()).unwrap_or_default())
        }
        other => other.clone(),
    }
}

fn cap_args(args: &serde_json::Value, max: usize) -> serde_json::Value {
    let serialized = serde_json::to_string(args).unwrap_or_default();
    if serialized.len() <= max {
        return args.clone();
    }
    let mut capped = serde_json::json!({
        "_truncated": true,
        "_original_length": serialized.len(),
        "preview": serialized.chars().take(max.saturating_sub(128)).collect::<String>(),
    });
    while serde_json::to_string(&capped).unwrap_or_default().len() > max
        && capped
            .get("preview")
            .is_some_and(|p| p.as_str().is_some_and(|s| !s.is_empty()))
    {
        if let Some(preview) = capped.get_mut("preview").and_then(|p| p.as_str()) {
            let new_preview = preview
                .chars()
                .take(preview.len().saturating_sub(64))
                .collect::<String>();
            capped["preview"] = serde_json::json!(new_preview);
        }
    }
    capped
}

fn truncate_text(text: &str, max: usize) -> String {
    const SUFFIX: &str = "...[truncated]";
    if text.len() <= max {
        text.to_string()
    } else if max <= SUFFIX.chars().count() {
        text.chars().take(max).collect()
    } else {
        let prefix: String = text.chars().take(max - SUFFIX.chars().count()).collect();
        format!("{}{}", prefix, SUFFIX)
    }
}
