//! Shared helpers for the front-door glue: Python-compatible JSON output and argv access.

use std::ffi::OsString;

use serde_json::Value;

/// Error out when a unit cannot handle its invocation (fallback path is removed
/// after `app lift`; this should not be reachable in the recorded corpus).
pub fn fallback() -> std::process::ExitCode {
    eprintln!("knowledge-compiler: unhandled command or internal error");
    std::process::ExitCode::from(1)
}

/// Arguments after the command name.
pub fn after_command() -> Vec<OsString> {
    std::env::args_os().skip(2).collect()
}

pub fn os_str(value: &OsString) -> String {
    value.to_string_lossy().into_owned()
}

fn escape_string(s: &str, ensure_ascii: bool) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || (ensure_ascii && (c as u32) > 0x7e) => {
                let cp = c as u32;
                if cp > 0xffff {
                    let v = cp - 0x10000;
                    out.push_str(&format!(
                        "\\u{:04x}\\u{:04x}",
                        0xd800 + (v >> 10),
                        0xdc00 + (v & 0x3ff)
                    ));
                } else {
                    out.push_str(&format!("\\u{:04x}", cp));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn number_str(n: &serde_json::Number) -> String {
    if n.is_i64() || n.is_u64() {
        return n.to_string();
    }
    let f = n.as_f64().unwrap_or(0.0);
    if f.is_nan() {
        return "NaN".to_string();
    }
    if f.is_infinite() {
        return if f < 0.0 {
            "-Infinity".to_string()
        } else {
            "Infinity".to_string()
        };
    }
    let mut s = format!("{}", f);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    s
}

fn write_value(
    out: &mut String,
    value: &Value,
    ensure_ascii: bool,
    indent: Option<usize>,
    level: usize,
) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => out.push_str(&number_str(n)),
        Value::String(s) => out.push_str(&escape_string(s, ensure_ascii)),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                match indent {
                    Some(width) => {
                        out.push('\n');
                        out.push_str(&" ".repeat(width * (level + 1)));
                    }
                    None => {
                        if i > 0 {
                            out.push(' ');
                        }
                    }
                }
                write_value(out, item, ensure_ascii, indent, level + 1);
            }
            if let Some(width) = indent {
                out.push('\n');
                out.push_str(&" ".repeat(width * level));
            }
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, (key, val)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                match indent {
                    Some(width) => {
                        out.push('\n');
                        out.push_str(&" ".repeat(width * (level + 1)));
                    }
                    None => {
                        if i > 0 {
                            out.push(' ');
                        }
                    }
                }
                out.push_str(&escape_string(key, ensure_ascii));
                out.push_str(": ");
                write_value(out, val, ensure_ascii, indent, level + 1);
            }
            if let Some(width) = indent {
                out.push('\n');
                out.push_str(&" ".repeat(width * level));
            }
            out.push('}');
        }
    }
}

/// Same output as Python's `json.dumps(value, indent=indent, ensure_ascii=ensure_ascii)`.
pub fn py_json_dumps(value: &Value, ensure_ascii: bool, indent: Option<usize>) -> String {
    let mut out = String::new();
    write_value(&mut out, value, ensure_ascii, indent, 0);
    out
}

/// Python `Path.expanduser()` for `~` and `~/...`.
pub fn expanduser(path: &str) -> String {
    if path == "~" {
        if let Ok(home) = std::env::var("HOME") {
            return home;
        }
        return path.to_string();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return format!("{}/{}", home.trim_end_matches('/'), rest);
        }
    }
    path.to_string()
}

fn lexical_clean(path: &std::path::Path) -> std::path::PathBuf {
    use std::path::Component;
    let mut out = std::path::PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Python `Path(p).expanduser().resolve()` for paths that may not exist.
pub fn py_resolve_path(raw: &str) -> std::path::PathBuf {
    let expanded = expanduser(raw);
    let path = std::path::Path::new(&expanded);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    std::fs::canonicalize(&absolute).unwrap_or_else(|_| lexical_clean(&absolute))
}

/// Python `int(text)` for decimal/underscored integers, clamping to i64 for very large values.
pub fn parse_py_int(text: &str) -> Option<i64> {
    let cleaned = text.trim().replace('_', "");
    if cleaned.is_empty() {
        return None;
    }
    if let Ok(v) = cleaned.parse::<i64>() {
        return Some(v);
    }
    // Values outside i64 are left to the Python fallback.
    None
}

/// Python `int(text)` for decimal integers, clamping values outside i64 to the nearest bound.
/// Returns `None` only when the text is not an integer literal (e.g. a float or exponent).
pub fn parse_py_int_saturating(text: &str) -> Option<i64> {
    let cleaned = text.trim().replace('_', "");
    if cleaned.is_empty() {
        return None;
    }
    if let Ok(v) = cleaned.parse::<i64>() {
        return Some(v);
    }
    let (negative, digits) = match cleaned.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, cleaned.strip_prefix('+').unwrap_or(&cleaned)),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(if negative { i64::MIN } else { i64::MAX })
}

/// Python `Path.is_dir()` and `(path / "wiki").is_dir()`.
pub fn vault_is_valid(root: &std::path::Path) -> bool {
    root.is_dir() && root.join("wiki").is_dir()
}

/// Strip leading/trailing whitespace like Python `str.strip()`.
pub fn strip(text: &str) -> &str {
    text.trim()
}

fn is_py_printable(c: char) -> bool {
    let cp = c as u32;
    if c == ' ' {
        return true;
    }
    if cp < 0x20 || (0x7f..=0x9f).contains(&cp) {
        return false;
    }
    matches!(
        cp,
        0xa0 | 0xad | 0x1680 | 0x180e
            | 0x2000..=0x200f
            | 0x2028..=0x202f
            | 0x205f..=0x206f
            | 0x3000
            | 0x600..=0x605
            | 0x61c
            | 0x6dd
            | 0x70f
            | 0xfeff
            | 0xfff9..=0xfffb
            | 0x1d173..=0x1d17a
            | 0xe0001
            | 0xe0020..=0xe007f
    ) == false
}

/// Python `repr()` of a string.
pub fn py_repr_str(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if !is_py_printable(c) => {
                let cp = c as u32;
                if cp < 0x100 {
                    out.push_str(&format!("\\x{cp:02x}"));
                } else if cp < 0x10000 {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    out.push_str(&format!("\\U{cp:08x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// A path marker (`{"$path": ...}`) as the port crates' ABI expects for `Path` values.
pub fn path_marker(path: &str) -> Value {
    serde_json::json!({"$path": path})
}
