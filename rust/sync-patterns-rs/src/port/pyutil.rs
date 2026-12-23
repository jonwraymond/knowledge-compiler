//! Python-shaped helpers shared by the `sync_patterns.py` port.
//!
//! `splitlines`, `strip`, `stem`, `relative_to`, `unquote`, `sha256` and the
//! `OSError` text follow CPython's behavior so the recorded corpus compares
//! strings, tuple shapes and error messages directly.

use std::path::{Path, PathBuf};

use kc_vault_shared::pypath::{py_expanduser, py_resolve};
use kc_vault_shared::pytext::{py_splitlines, py_strip};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub fn splitlines(s: &str) -> Vec<String> {
    py_splitlines(s)
}

pub fn trim(s: &str) -> &str {
    py_strip(s)
}

pub fn char_count(s: &str) -> usize {
    s.chars().count()
}

pub fn char_slice(s: &str, start: usize, end: usize) -> String {
    s.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

/// `PurePosixPath(name).stem`.
pub fn py_stem(name: &str) -> String {
    if name == "." || name == ".." {
        return name.to_string();
    }
    if name.ends_with('.') {
        return name.to_string();
    }
    match name.rfind('.') {
        Some(0) | None => name.to_string(),
        Some(i) => name[..i].to_string(),
    }
}

/// `PurePosixPath(path).name`.
pub fn py_name(path: &Path) -> String {
    kc_vault_shared::pypath::py_path_name(&path.to_string_lossy())
}

/// `PurePosixPath(path).stem`.
pub fn path_stem(path: &Path) -> String {
    py_stem(&py_name(path))
}

/// `Path(value).expanduser().resolve()`.
pub fn expanded_resolved(path: &Path) -> PathBuf {
    py_resolve(&py_expanduser(path))
}

/// Python `str(Path)` (normalized POSIX text on this platform).
pub fn path_str(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// `Path(value)` for a bridge value that is a `str` or a `Path` marker.
pub fn value_path(value: &Value) -> Result<PathBuf, String> {
    kc_vault_shared::pypath::path_from_any(value)
}

/// `str(value)` where a `Path` marker prints as its path.
pub fn value_str(value: &Value) -> String {
    kc_vault_shared::pypath::value_string(value)
}

/// A `Path` receiver for `value.<method>()` where the source assumes a `Path`.
/// A non-Path value raises the same `AttributeError` Python does.
pub fn require_path_attr(value: &Value, method: &str) -> Result<PathBuf, String> {
    match kc_vault_shared::pypath::marker_path(value) {
        Some(p) => Ok(p),
        None => Err(format!(
            "AttributeError: '{}' object has no attribute '{method}'",
            kc_vault_shared::pypath::py_type_name(value)
        )),
    }
}

/// A `Path` receiver for `value / right` where the source assumes a `Path`.
/// A non-Path value raises the same `TypeError` Python does.
pub fn require_path_div(value: &Value, right: &str) -> Result<PathBuf, String> {
    match kc_vault_shared::pypath::marker_path(value) {
        Some(p) => Ok(p.join(right)),
        None => Err(format!(
            "TypeError: unsupported operand type(s) for /: '{}' and 'str'",
            kc_vault_shared::pypath::py_type_name(value)
        )),
    }
}

/// A `Path` receiver for `value / right` that keeps the receiver itself.
pub fn require_path_operator(value: &Value) -> Result<PathBuf, String> {
    match kc_vault_shared::pypath::marker_path(value) {
        Some(p) => Ok(p),
        None => Err(format!(
            "TypeError: unsupported operand type(s) for /: '{}' and 'str'",
            kc_vault_shared::pypath::py_type_name(value)
        )),
    }
}

/// `Path.relative_to(root)` (lexical, pure-path comparison).
pub fn relative_to(path: &Path, root: &Path) -> Result<String, String> {
    let p = kc_vault_shared::pypath::pure_path_string(&path.to_string_lossy());
    let r = kc_vault_shared::pypath::pure_path_string(&root.to_string_lossy());
    let p_abs = p.starts_with('/');
    let r_abs = r.starts_with('/');
    if p_abs == r_abs {
        let pp: Vec<&str> = p.split('/').filter(|c| !c.is_empty()).collect();
        let rp: Vec<&str> = r.split('/').filter(|c| !c.is_empty()).collect();
        if rp.len() <= pp.len() && pp[..rp.len()] == rp[..] {
            let tail = &pp[rp.len()..];
            if tail.is_empty() {
                return Ok(".".to_string());
            }
            return Ok(tail.join("/"));
        }
    }
    Err(format!(
        "ValueError: '{}' is not in the subpath of '{}' OR one path is relative and the other is absolute.",
        p, r
    ))
}

/// `str(value).strip()`
pub fn is_dir(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false)
}

pub fn is_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file())
        .unwrap_or(false)
}

pub fn exists(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}

fn errno_phrase(errno: i32) -> &'static str {
    match errno {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        5 => "Input/output error",
        13 => "Permission denied",
        17 => "File exists",
        20 => "Not a directory",
        21 => "Is a directory",
        22 => "Invalid argument",
        28 => "No space left on device",
        30 => "Read-only file system",
        36 => "File name too long",
        39 => "Directory not empty",
        40 => "Too many levels of symbolic links",
        _ => "Unknown error",
    }
}

/// Python's `str(OSError)` with the exception class prefix rust-anything records.
pub fn os_err(path: &Path, e: &std::io::Error) -> String {
    let errno = e.raw_os_error().unwrap_or(0);
    let class = match errno {
        2 => "FileNotFoundError",
        13 | 1 => "PermissionError",
        17 => "FileExistsError",
        20 => "NotADirectoryError",
        21 => "IsADirectoryError",
        _ => "OSError",
    };
    format!(
        "{}: [Errno {}] {}: '{}'",
        class,
        errno,
        errno_phrase(errno),
        path.to_string_lossy()
    )
}

pub fn create_dir_all(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| os_err(path, &e))
}

pub fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| os_err(path, &e))
}

pub fn read_text_strict(path: &Path) -> Result<String, String> {
    let bytes = read_bytes(path)?;
    match String::from_utf8(bytes) {
        Ok(s) => Ok(s),
        Err(e) => {
            let utf8 = e.utf8_error();
            let upto = utf8.valid_up_to();
            let byte = e.as_bytes().get(upto).copied().unwrap_or(0);
            Err(format!(
                "UnicodeDecodeError: 'utf-8' codec can't decode byte 0x{:02x} in position {}: invalid start byte",
                byte, upto
            ))
        }
    }
}

pub fn read_text_ignore(path: &Path) -> Result<String, String> {
    let bytes = read_bytes(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn write_text(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text.as_bytes()).map_err(|e| os_err(path, &e))
}

/// `urllib.parse.unquote` (UTF-8, `errors="replace"`).
pub fn unquote(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut bytes: Vec<u8> = Vec::new();
    let mut i = 0;
    let n = chars.len();
    while i < n {
        if chars[i] == '%' && i + 2 < n {
            let hi = chars[i + 1].to_digit(16);
            let lo = chars[i + 2].to_digit(16);
            if let (Some(h), Some(l)) = (hi, lo) {
                bytes.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        let mut buf = [0u8; 4];
        bytes.extend(chars[i].encode_utf8(&mut buf).as_bytes());
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

pub fn sha_prefix(text: &str, len: usize) -> String {
    let hex = sha256_hex(text.as_bytes());
    hex.chars().take(len).collect()
}

/// `re.escape` for a literal phrase.
pub fn re_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('\\');
            out.push(ch);
        }
    }
    out
}

/// Files directly inside `dir` matching `*.md`, sorted by path string.
pub fn glob_md_sorted(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .file_name()
                .map(|n| n.to_string_lossy().ends_with(".md"))
                .unwrap_or(false)
                && is_file(&path)
            {
                files.push(path);
            }
        }
    }
    files.sort_by_key(|p| p.to_string_lossy().to_string());
    files
}

/// Every `*.md` under `dir` recursively (`Path.glob("*.md")` / `rglob`), in
/// directory order.
pub fn rglob_md(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file()
                && path
                    .file_name()
                    .map(|n| n.to_string_lossy().ends_with(".md"))
                    .unwrap_or(false)
            {
                files.push(path);
            }
        }
    }
    files
}

/// Python truthiness of a JSON value.
pub fn truthy(value: &Value) -> bool {
    kc_vault_shared::pystr::py_truthy(value)
}

/// Python `str(value)` for JSON scalars.
pub fn py_str(value: &Value) -> String {
    kc_vault_shared::pystr::py_str(value)
}

/// Python `repr(str)`.
pub fn py_repr_str(text: &str) -> String {
    kc_vault_shared::pystr::py_repr_str(text)
}

/// Python's `json.dumps(ensure_ascii=True)` key used to sort set elements.
pub fn json_sort_key(text: &str) -> String {
    kc_vault_shared::pystr::py_json_ascii_string(text)
}

/// A `{"$tuple": [...]}` marker.
pub fn tuple_value(items: Vec<Value>) -> Value {
    let mut obj = Map::new();
    obj.insert("$tuple".to_string(), Value::Array(items));
    Value::Object(obj)
}
