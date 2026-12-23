//! Shared helpers for the `vault_lint.py` port: Python path/string semantics,
//! file reads and atomic writes, URL quoting and YAML emission.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fancy_regex::Regex;
use kc_vault_shared::pypath::{
    marker_path, path_from_any, pure_path_string, py_expanduser, py_home_dir, py_normpath,
    py_parts, py_path_name, py_resolve, py_type_name,
};
use kc_vault_shared::pystr::{py_float_repr, py_repr_str, py_str};
use kc_vault_shared::pytext::{is_py_space, py_splitlines, py_strip};
use serde_json::{Map, Value};

pub const IGNORED_DIR_NAMES: [&str; 6] = [
    ".obsidian",
    ".git",
    "__pycache__",
    ".venv",
    ".agents",
    ".gemini",
];

pub fn is_ignored_dir(name: &str) -> bool {
    IGNORED_DIR_NAMES.contains(&name)
}

pub fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("re.error: {e}"))
}

pub fn rx_ci(pattern: &str) -> Result<Regex, String> {
    fancy_regex::RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .map_err(|e| format!("re.error: {e}"))
}

pub fn split_first(s: &str, re: &Regex) -> String {
    re.split(s)
        .next()
        .and_then(|r| r.ok())
        .map(str::to_string)
        .unwrap_or_else(|| s.to_string())
}

pub fn strip(s: &str) -> String {
    py_strip(s).to_string()
}

pub fn strip_ws(s: &str) -> String {
    py_strip(s).to_string()
}

pub fn py_lower(s: &str) -> String {
    s.to_lowercase()
}

pub fn py_upper(s: &str) -> String {
    s.to_uppercase()
}

pub fn starts_with_any(s: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|p| s.starts_with(p))
}

pub fn ends_with_any(s: &str, suffixes: &[&str]) -> bool {
    suffixes.iter().any(|p| s.ends_with(p))
}

pub fn remove_suffix<'a>(s: &'a str, suffix: &str) -> &'a str {
    s.strip_suffix(suffix).unwrap_or(s)
}

pub fn rstrip_crnl(s: &str) -> &str {
    s.trim_end_matches(['\r', '\n'])
}

/// Python `str.splitlines(keepends=True)` over the common line boundaries.
pub fn splitlines_keepends(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < cs.len() {
        let ch = cs[i];
        let is_break = matches!(
            ch,
            '\n' | '\r'
                | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            let mut end = i + 1;
            if ch == '\r' && i + 1 < cs.len() && cs[i + 1] == '\n' {
                end = i + 2;
            }
            out.push(cs[start..end].iter().collect());
            start = end;
            i = end;
        } else {
            i += 1;
        }
    }
    if start < cs.len() {
        out.push(cs[start..].iter().collect());
    }
    out
}

pub fn splitlines(s: &str) -> Vec<String> {
    py_splitlines(s)
}

/// Python `len()` of a string: code points, not bytes.
pub fn clen(s: &str) -> usize {
    s.chars().count()
}

pub fn sub_chars(s: &str, start: usize, end: usize) -> String {
    s.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

pub fn value_str(v: &Value) -> String {
    if let Some(p) = marker_path(v) {
        return p.to_string_lossy().to_string();
    }
    py_str(v)
}

pub fn py_repr(v: &Value) -> String {
    if let Some(p) = marker_path(v) {
        return format!("PosixPath('{}')", p.to_string_lossy());
    }
    py_repr_str(&py_str(v))
}

pub fn py_repr_str_of(s: &str) -> String {
    py_repr_str(s)
}

pub fn py_float_of(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::Bool(b) if *b => 1.0,
        _ => 0.0,
    }
}

pub fn is_dict(v: &Value) -> bool {
    matches!(v, Value::Object(o) if o.get("$num").is_none() && o.get("$path").is_none())
}

pub fn as_dict(v: &Value) -> Option<&Map<String, Value>> {
    match v {
        Value::Object(o) if o.get("$num").is_none() && o.get("$path").is_none() => Some(o),
        _ => None,
    }
}

pub fn get(v: &Map<String, Value>, key: &str) -> Value {
    v.get(key).cloned().unwrap_or(Value::Null)
}

pub fn str_or_empty(v: &Value) -> String {
    if truthy(v) {
        value_str(v)
    } else {
        String::new()
    }
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub fn py_path(v: &Value) -> Result<PathBuf, String> {
    path_from_any(v)
}

pub fn path_exists(p: &Path) -> bool {
    fs::metadata(p).is_ok()
}

pub fn path_is_file(p: &Path) -> bool {
    fs::metadata(p).map(|m| m.is_file()).unwrap_or(false)
}

pub fn path_is_dir(p: &Path) -> bool {
    fs::metadata(p).map(|m| m.is_dir()).unwrap_or(false)
}

pub fn path_is_symlink(p: &Path) -> bool {
    fs::symlink_metadata(p)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

pub fn resolve(p: &Path) -> PathBuf {
    py_resolve(p)
}

pub fn join_path(p: &Path, rel: &str) -> PathBuf {
    if rel.starts_with('/') {
        PathBuf::from(pure_path_string(rel))
    } else {
        PathBuf::from(pure_path_string(&format!(
            "{}/{}",
            p.to_string_lossy(),
            rel
        )))
    }
}

pub fn join_pathbuf(p: &Path, rel: &Path) -> PathBuf {
    join_path(p, &rel.to_string_lossy())
}

pub fn path_str(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

pub fn as_posix(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

pub fn path_name(p: &Path) -> String {
    py_path_name(&p.to_string_lossy())
}

pub fn path_stem(p: &Path) -> String {
    let name = path_name(p);
    stem_of_name(&name)
}

pub fn stem_of_name(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => name[..i].to_string(),
        _ => name.to_string(),
    }
}

pub fn path_suffix_lower(p: &Path) -> String {
    let name = path_name(p);
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => name[i..].to_lowercase(),
        _ => String::new(),
    }
}

pub fn relative_to(path: &Path, base: &Path) -> Option<String> {
    let p = pure_path_string(&path.to_string_lossy());
    let b = pure_path_string(&base.to_string_lossy());
    let p_parts: Vec<&str> = p.split('/').filter(|s| !s.is_empty()).collect();
    let b_parts: Vec<&str> = b.split('/').filter(|s| !s.is_empty()).collect();
    if p.starts_with('/') != b.starts_with('/') {
        return None;
    }
    if p_parts.len() < b_parts.len() {
        return None;
    }
    if p_parts[..b_parts.len()] != b_parts[..] {
        return None;
    }
    let rest = &p_parts[b_parts.len()..];
    if rest.is_empty() {
        Some(".".to_string())
    } else {
        Some(rest.join("/"))
    }
}

pub fn relative_to_path(path: &Path, base: &Path) -> Option<PathBuf> {
    relative_to(path, base).map(PathBuf::from)
}

pub fn path_parent(p: &Path) -> PathBuf {
    let s = pure_path_string(&p.to_string_lossy());
    let trimmed = s.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(0) => PathBuf::from("/"),
        Some(i) => PathBuf::from(&trimmed[..i]),
        None => PathBuf::from("."),
    }
}

pub fn read_bytes(p: &Path) -> Result<Vec<u8>, String> {
    fs::read(p).map_err(|e| format!("OSError: {e}"))
}

pub fn decode_ignore(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        match std::str::from_utf8(&bytes[i..]) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                if valid > 0 {
                    if let Ok(s) = std::str::from_utf8(&bytes[i..i + valid]) {
                        out.push_str(s);
                    }
                    i += valid;
                }
                i += e.error_len().unwrap_or(1);
            }
        }
    }
    out
}

pub fn read_text_ignore(p: &Path) -> Result<String, String> {
    let bytes = read_bytes(p)?;
    Ok(decode_ignore(&bytes))
}

pub fn read_text_replace(p: &Path) -> Result<String, String> {
    let bytes = read_bytes(p)?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

/// `_read_text_preserve_eol`: `(text, is_valid_utf8)`.
pub fn read_text_preserve_eol(p: &Path) -> Result<(String, bool), String> {
    let bytes = read_bytes(p)?;
    match std::str::from_utf8(&bytes) {
        Ok(s) => Ok((s.to_string(), true)),
        Err(_) => Ok((decode_ignore(&bytes), false)),
    }
}

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn atomic_write_text(target: &Path, content: &str) -> Result<(), String> {
    let orig_mode = fs::metadata(target)
        .ok()
        .map(|m| m.permissions().mode() & 0o7777);
    let parent = target.parent().unwrap_or(Path::new("."));
    let name = target
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let n = TMP_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp = parent.join(format!(".{}.{}.{}.tmp", name, std::process::id(), n));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(content.as_bytes())?;
        f.flush()?;
        f.sync_all()?;
        if let Some(mode) = orig_mode {
            fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))?;
        }
        fs::rename(&tmp, target)?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("OSError: {e}"));
    }
    Ok(())
}

pub fn mkdir_p(p: &Path) -> Result<(), String> {
    fs::create_dir_all(p).map_err(|e| format!("OSError: {e}"))
}

pub fn unlink(p: &Path) -> Result<(), String> {
    fs::remove_file(p).map_err(|e| format!("OSError: {e}"))
}

pub fn cwd() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn home() -> PathBuf {
    py_home_dir()
}

pub fn expanduser(p: &Path) -> PathBuf {
    py_expanduser(p)
}

pub fn normpath(s: &str) -> String {
    py_normpath(s)
}

pub fn parts_of(p: &Path) -> Vec<String> {
    py_parts(&p.to_string_lossy())
}

/// Python `sorted(paths, key=lambda p: p.name.lower())`.
pub fn sort_paths_by_name_lower(paths: &mut [PathBuf]) {
    paths.sort_by(|a, b| {
        path_name(a)
            .to_lowercase()
            .cmp(&path_name(b).to_lowercase())
    });
}

/// `os.walk(root, followlinks=False)` with sorted dirs/files, pruning ignored
/// and symlinked directories.
pub fn walk(root: &Path) -> Vec<(PathBuf, Vec<String>)> {
    let mut out = Vec::new();
    walk_into(root, &mut out);
    out
}

fn walk_into(root: &Path, out: &mut Vec<(PathBuf, Vec<String>)>) {
    let mut dirs: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    let rd = match fs::read_dir(root) {
        Ok(rd) => rd,
        Err(_) => {
            out.push((root.to_path_buf(), files));
            return;
        }
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let is_dir = fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
        if is_dir {
            if !is_ignored_dir(&name) && !path_is_symlink(&path) {
                dirs.push(name);
            }
        } else {
            files.push(name);
        }
    }
    dirs.sort();
    files.sort();
    out.push((root.to_path_buf(), files));
    for d in dirs {
        walk_into(&root.join(d), out);
    }
}

pub fn list_dir(p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(p)
        .map(|rd| rd.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    out.sort_by(|a, b| {
        path_name(a)
            .to_lowercase()
            .cmp(&path_name(b).to_lowercase())
    });
    out
}

pub fn glob_md_sorted(p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(p) {
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".md") && path_is_file(&path) && !path_is_symlink(&path) {
                out.push(path);
            }
        }
    }
    out.sort_by(|a, b| {
        path_name(a)
            .to_lowercase()
            .cmp(&path_name(b).to_lowercase())
    });
    out
}

// ---- urllib.parse ----

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn quote(s: &str, safe: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        let c = b as char;
        let unreserved = b.is_ascii_alphanumeric()
            || c == '_'
            || c == '.'
            || c == '-'
            || c == '~'
            || safe.contains(c);
        if unreserved {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub fn quote_plus_default(s: &str) -> String {
    quote(s, "/")
}

pub fn unquote(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(a), Some(b)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((a << 4) | b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

// ---- posixpath ----

pub fn posix_dirname(p: &str) -> String {
    match p.rfind('/') {
        Some(i) => p[..i].to_string(),
        None => String::new(),
    }
}

pub fn posix_basename(p: &str) -> String {
    match p.rfind('/') {
        Some(i) => p[i + 1..].to_string(),
        None => p.to_string(),
    }
}

pub fn posix_join(a: &str, b: &str) -> String {
    if b.starts_with('/') {
        b.to_string()
    } else if a.is_empty() || a.ends_with('/') {
        format!("{a}{b}")
    } else {
        format!("{a}/{b}")
    }
}

pub fn posix_relpath(path: &str, start: &str) -> String {
    let path = normpath(path);
    let start = normpath(start);
    if path == start {
        return ".".to_string();
    }
    let path_abs = path.starts_with('/');
    let start_abs = start.starts_with('/');
    if path_abs != start_abs {
        return path;
    }
    let path_parts: Vec<&str> = path
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    let start_parts: Vec<&str> = start
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    let mut i = 0usize;
    while i < path_parts.len() && i < start_parts.len() && path_parts[i] == start_parts[i] {
        i += 1;
    }
    let mut rel: Vec<String> = Vec::new();
    for _ in i..start_parts.len() {
        rel.push("..".to_string());
    }
    for p in &path_parts[i..] {
        rel.push((*p).to_string());
    }
    if rel.is_empty() {
        ".".to_string()
    } else {
        rel.join("/")
    }
}

pub fn re_escape_literal(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('\\');
            out.push(ch);
        }
    }
    out
}

// ---- YAML emission (mirrors okf's surgical formatter) ----

pub fn is_block_scalar_header(s: &str) -> bool {
    let cs: Vec<char> = s.chars().collect();
    if cs.is_empty() || (cs[0] != '|' && cs[0] != '>') {
        return false;
    }
    let rest: String = cs[1..].iter().collect();
    let chars: Vec<char> = rest.chars().collect();
    if chars.is_empty() {
        return true;
    }
    // [-+][1-9]? | [1-9][-+]* | [0-9]*
    if (chars[0] == '-' || chars[0] == '+') && chars.len() <= 2 {
        return chars.len() == 1 || (chars[1] >= '1' && chars[1] <= '9');
    }
    if chars[0] >= '1' && chars[0] <= '9' {
        let mut ok = true;
        for c in chars.iter().skip(1) {
            if *c != '-' && *c != '+' {
                ok = false;
            }
        }
        return ok;
    }
    chars.iter().all(|c| c.is_ascii_digit())
}

pub fn escape_double_quoted_yaml_str(s: &str) -> String {
    let mut out = Vec::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push("\\\\".to_string()),
            '"' => out.push("\\\"".to_string()),
            '\n' => out.push("\\n".to_string()),
            '\r' => out.push("\\r".to_string()),
            '\t' => out.push("\\t".to_string()),
            '\0' => out.push("\\0".to_string()),
            '\u{85}' => out.push("\\x85".to_string()),
            '\u{2028}' => out.push("\\u2028".to_string()),
            '\u{2029}' => out.push("\\u2029".to_string()),
            c if (c as u32) < 32 || (c as u32) == 0x7f => {
                out.push(format!("\\x{:02x}", c as u32));
            }
            c => out.push(c.to_string()),
        }
    }
    out.concat()
}

fn yaml_scalar(val: &Value) -> String {
    if matches!(val, Value::Null) {
        return "null".to_string();
    }
    if let Value::Bool(b) = val {
        return if *b { "true" } else { "false" }.to_string();
    }
    if let Value::Number(n) = val {
        if n.is_f64() {
            return py_float_repr(n.as_f64().unwrap_or(0.0));
        }
        return n.to_string();
    }
    let s = value_str(val);
    let low = s.to_lowercase();
    let special = |c: char| {
        matches!(
            c,
            ':' | '#'
                | '['
                | ']'
                | '{'
                | '}'
                | ','
                | '"'
                | '\''
                | '\n'
                | '\r'
                | '\t'
                | '\\'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) || (c as u32) < 32
            || (c as u32) == 0x7f
    };
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    if i < cs.len() && (cs[i] == '+' || cs[i] == '-') {
        i += 1;
    }
    let numeric_start = i < cs.len() && cs[i].is_ascii_digit();
    let needs_quotes = s.is_empty()
        || s.chars().any(special)
        || starts_with_any(
            &s,
            &[
                " ", "\t", "-", "&", "*", "?", "|", ">", "!", "%", "@", "`", ".", "+", "=",
            ],
        )
        || ends_with_any(&s, &[" ", "\t"])
        || numeric_start
        || matches!(
            low.as_str(),
            "null"
                | "~"
                | "true"
                | "false"
                | "yes"
                | "no"
                | "on"
                | "off"
                | "y"
                | "n"
                | ".inf"
                | "+.inf"
                | "-.inf"
                | ".nan"
                | "="
                | "<<"
        );
    if needs_quotes {
        format!("\"{}\"", escape_double_quoted_yaml_str(&s))
    } else {
        s
    }
}

pub fn format_yaml_value(val: &Value) -> String {
    if let Some(map) = as_dict(val) {
        if map.is_empty() {
            return "{}".to_string();
        }
        let pairs: Vec<String> = map
            .iter()
            .map(|(dk, dv)| {
                format!(
                    "{}: {}",
                    yaml_scalar(&Value::String(dk.clone())),
                    format_yaml_value(dv)
                )
            })
            .collect();
        return format!("{{ {} }}", pairs.join(", "));
    }
    if let Value::Array(items) = val {
        if items.is_empty() {
            return "[]".to_string();
        }
        let parts: Vec<String> = items.iter().map(format_yaml_value).collect();
        return format!("[{}]", parts.join(", "));
    }
    yaml_scalar(val)
}

pub fn format_yaml_scalar(val: &Value) -> String {
    yaml_scalar(val)
}

fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ').count()
}

pub fn replace_top_level_key_block(
    yaml_text: &str,
    key: &str,
    replacement_block: &str,
    nl: &str,
) -> String {
    let mut lines = splitlines(yaml_text);
    let mut start_line: Option<usize> = None;
    let mut end_line = lines.len();

    let mut in_block_scalar = false;
    let mut block_parent_indent = 0usize;
    let mut block_base_indent: Option<usize> = None;

    for i in 0..lines.len() {
        let line = lines[i].clone();
        if in_block_scalar {
            if strip(&line).is_empty() {
                continue;
            }
            let sp = leading_spaces(&line);
            if sp > block_parent_indent
                && (block_base_indent.is_none() || sp >= block_base_indent.unwrap_or(0))
            {
                if block_base_indent.is_none() {
                    block_base_indent = Some(sp);
                }
                continue;
            }
            in_block_scalar = false;
            block_base_indent = None;
        }
        let cleaned = okf_rs::port::yaml::strip_inline_comment(&line);
        if cleaned.contains(':') {
            let after_c = strip(cleaned.split_once(':').map(|(_, b)| b).unwrap_or(""));
            if is_block_scalar_header(&after_c) {
                in_block_scalar = true;
                block_parent_indent = leading_spaces(&line);
                let digit = okf_rs::port::yaml::extract_block_header_indent_digit(&after_c);
                block_base_indent = digit.map(|d| block_parent_indent + d);
            }
        }
        let colon_idx = okf_rs::port::fallback::matches_top_level_key(&line, key);
        if colon_idx >= 0 {
            start_line = Some(i);
            let ci = colon_idx as usize;
            let after = strip(&sub_chars(&cleaned, ci + 1, clen(&cleaned)));
            let mut flow_balance: i32 = 0;
            if after.starts_with('[') || after.starts_with('{') {
                flow_balance = okf_rs::port::yaml::flow_bracket_balance(&after)
                    .map(|v| v as i32)
                    .unwrap_or(0);
            }
            let mut j = i + 1;
            while j < lines.len() {
                let j_line = lines[j].clone();
                let j_stripped = strip(&j_line);
                if flow_balance > 0 {
                    let joined: Vec<String> = lines[i..=j]
                        .iter()
                        .map(|ln| okf_rs::port::yaml::strip_inline_comment(ln))
                        .collect();
                    flow_balance = okf_rs::port::yaml::flow_bracket_balance(&joined.join(" "))
                        .map(|v| v as i32)
                        .unwrap_or(0);
                    j += 1;
                    continue;
                }
                if j_stripped.is_empty() || j_stripped.starts_with('#') {
                    if j_stripped.starts_with('#') && !starts_with_any(&j_line, &[" ", "\t"]) {
                        break;
                    }
                    let mut k = j + 1;
                    while k < lines.len() && strip(&lines[k]).is_empty() {
                        k += 1;
                    }
                    if k < lines.len()
                        && (starts_with_any(&lines[k], &[" ", "\t"])
                            || strip(&lines[k]) == "-"
                            || strip(&lines[k]).starts_with("- "))
                    {
                        j += 1;
                        continue;
                    }
                    break;
                }
                if starts_with_any(&j_line, &[" ", "\t"])
                    || j_stripped == "-"
                    || j_stripped.starts_with("- ")
                {
                    j += 1;
                    continue;
                }
                break;
            }
            end_line = j;
            break;
        }
    }

    let repl_lines = splitlines(replacement_block);
    let new_lines: Vec<String> = if let Some(start) = start_line {
        let mut n: Vec<String> = lines[..start].to_vec();
        n.extend(repl_lines);
        n.extend(lines[end_line..].iter().cloned());
        n
    } else {
        while lines.last().is_some_and(|l| strip(l).is_empty()) {
            lines.pop();
        }
        lines.extend(repl_lines);
        lines
    };
    new_lines.join(nl)
}

/// `_FRONTMATTER_RE.match(text)` → `(nl, yaml_or_none, close_nl, body)`.
pub fn frontmatter_match(text: &str) -> Option<(String, Option<String>, String, String)> {
    let re =
        rx("\\A---[ \\t]*(\\r?\\n)(?:([\\s\\S]*?)\\r?\\n)?---[ \\t]*(\\r?\\n|\\z)([\\s\\S]*)\\z")
            .ok()?;
    let caps = re.captures(text).ok().flatten()?;
    let g = |i: usize| caps.get(i).map(|m| m.as_str().to_string());
    let g1 = g(1)?;
    let g2 = caps.get(2).map(|m| m.as_str().to_string());
    let g3 = g(3).unwrap_or_default();
    let g4 = g(4).unwrap_or_default();
    Some((g1, g2, g3, g4))
}

pub fn parse_okf_version_tuple(val: Option<Value>) -> Option<Vec<u64>> {
    okf_rs::port::fallback::parse_okf_version_tuple(&val)
}

/// `_parse_version_tuple` (plain digits in a version string).
pub fn parse_digit_version_tuple(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if !cur.is_empty() {
            out.push(cur.parse::<u64>().unwrap_or(0));
            cur.clear();
        }
    }
    if !cur.is_empty() {
        out.push(cur.parse::<u64>().unwrap_or(0));
    }
    if out.is_empty() {
        out.push(0);
    }
    out
}

/// `str(value)` for a plain string parameter; Python `str(None)` is "None".
pub fn string_of_opt(v: &Option<String>) -> Option<String> {
    v.clone()
}

pub fn non_ascii_islower(s: &str) -> bool {
    s.to_lowercase() != s && !s.to_uppercase().eq(&s.to_lowercase())
}

pub fn py_isdigit_char(c: char) -> bool {
    c.is_ascii_digit()
}

pub fn json_map(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

pub fn string_list(items: Vec<String>) -> Value {
    Value::Array(items.into_iter().map(Value::String).collect())
}

pub fn empty_map() -> HashMap<String, String> {
    HashMap::new()
}

pub fn fmt_value_repr(v: &Value) -> String {
    if let Some(p) = marker_path(v) {
        return format!("PosixPath('{}')", p.to_string_lossy());
    }
    py_str(v)
}

pub fn py_type_name_of(v: &Value) -> String {
    if marker_path(v).is_some() {
        return "PosixPath".to_string();
    }
    py_type_name(v)
}

pub fn truthiness_str(v: &Value) -> bool {
    truthy(v)
}

pub fn is_py_space_char(c: char) -> bool {
    is_py_space(c)
}

pub fn format_yaml_plain(s: &str) -> String {
    format_yaml_scalar(&Value::String(s.to_string()))
}
