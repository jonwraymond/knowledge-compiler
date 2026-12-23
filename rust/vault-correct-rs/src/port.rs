//! The Rust port of `scripts/vault_correct.py`.
//!
//! Tri-state vault correction: authoritative body update, restatement
//! refactoring into a wikilink, historical preservation, SHA-256 CAS and
//! atomic writes. OKF frontmatter helpers come from `okf-rs::port` and path
//! helpers from `kc-vault-shared`. Python's `re` patterns use lookaround,
//! backreferences and `re.MULTILINE`, so the port uses `fancy-regex`; PUA
//! sentinel masking reproduces the source's protected-span mechanism.
//!
//! `main` and `CASConflictError` stay in Python; the shadow module re-exports
//! the original.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use fancy_regex::{Captures, Regex, RegexBuilder};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use kc_vault_shared::pypath::{
    marker_path, path_from_any, path_marker, py_expanduser, py_parts, py_resolve, py_type_name,
};
use kc_vault_shared::pytext::{py_lstrip, py_strip};

const RESERVED_FILENAMES: [&str; 8] = [
    "gemini.md",
    "agents.md",
    "claude.md",
    "skill.md",
    "hooks.json",
    "plugin.json",
    "index.md",
    "purpose.md",
];
const RESERVED_DIRS: [&str; 8] = [
    ".git",
    ".obsidian",
    ".agents",
    ".gemini",
    "rules",
    "skills",
    "__pycache__",
    ".venv",
];
const HISTORICAL_DIRS: [&str; 6] = ["raw", "archive", "meetings", "1-1", "journal", "incidents"];
const HISTORICAL_STATUSES: [&str; 5] =
    ["superseded", "archived", "completed", "deprecated", "done"];

fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("ValueError: {e}"))
}

fn rxm(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .multi_line(true)
        .build()
        .map_err(|e| format!("ValueError: {e}"))
}

fn rxi(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .map_err(|e| format!("ValueError: {e}"))
}

fn regex_replace(
    re: &Regex,
    text: &str,
    mut rep: impl FnMut(&Captures<'_, str>) -> String,
) -> String {
    re.replace_all(text, |caps: &Captures<'_, str>| rep(caps))
        .into_owned()
}

fn group<S: fancy_regex::Input + ?Sized>(caps: &Captures<'_, S>, idx: usize) -> String
where
    for<'a> S::Match<'a>: Into<&'a str>,
{
    caps.get(idx)
        .map(|m| m.into().to_string())
        .unwrap_or_default()
}

fn trim(s: &str) -> &str {
    py_strip(s)
}

fn rstrip_crlf(s: &str) -> &str {
    s.trim_end_matches(['\r', '\n'])
}

fn char_count(s: &str) -> usize {
    s.chars().count()
}

fn char_slice(s: &str, start: usize, end: usize) -> String {
    s.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => {
            if let Some(inner) = o.get("$set").and_then(Value::as_array) {
                return !inner.is_empty();
            }
            !o.is_empty()
        }
    }
}

fn require_str(value: &Value, method: &str) -> Result<String, String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute '{method}'",
            py_type_name(other)
        )),
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(arr) => {
            let inner: Vec<String> = arr.iter().map(py_repr).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Object(o) => {
            let inner: Vec<String> = o
                .iter()
                .map(|(k, v)| format!("{}: {}", py_repr(&Value::String(k.clone())), py_repr(v)))
                .collect();
            format!("{{{}}}", inner.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_str(other),
    }
}

fn re_escape(text: &str) -> String {
    let special = "()[]{}?*+-|^$\\.&~# \t\n\r\x0b\x0c";
    let mut out = String::new();
    for ch in text.chars() {
        if special.contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn is_dir(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false)
}

fn is_file(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.is_file()).unwrap_or(false)
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

fn path_exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}

fn pure_path(path: &Path) -> String {
    kc_vault_shared::pypath::pure_path_string(&path.to_string_lossy())
}

fn is_relative_to(path: &Path, root: &Path) -> bool {
    let pp = py_parts(&pure_path(path));
    let rp = py_parts(&pure_path(root));
    rp.len() <= pp.len() && pp[..rp.len()] == rp[..]
}

fn relative_parts(path: &Path, root: &Path) -> Option<Vec<String>> {
    let pp = py_parts(&pure_path(path));
    let rp = py_parts(&pure_path(root));
    if rp.len() <= pp.len() && pp[..rp.len()] == rp[..] {
        Some(pp[rp.len()..].to_vec())
    } else {
        None
    }
}

fn relative_display(path: &Path, root: &Path) -> Option<String> {
    let tail = relative_parts(path, root)?;
    if tail.is_empty() {
        Some(".".to_string())
    } else {
        Some(tail.join("/"))
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn py_stem(name: &str) -> String {
    if name == "." || name == ".." || name.ends_with('.') {
        return name.to_string();
    }
    match name.rfind('.') {
        Some(0) | None => name.to_string(),
        Some(i) => name[..i].to_string(),
    }
}

fn path_stem(path: &Path) -> String {
    py_stem(&file_name(path))
}

fn require_path_attr(value: &Value, method: &str) -> Result<PathBuf, String> {
    match marker_path(value) {
        Some(p) => Ok(p),
        None => Err(format!(
            "AttributeError: '{}' object has no attribute '{method}'",
            py_type_name(value)
        )),
    }
}

/// `Path(value)` (`os.fspath` error text).
fn path_fspath(value: &Value) -> Result<PathBuf, String> {
    if let Some(p) = marker_path(value) {
        return Ok(p);
    }
    match value {
        Value::String(s) => Ok(PathBuf::from(s)),
        other => Err(format!(
            "TypeError: expected str, bytes or os.PathLike object, not {}",
            py_type_name(other)
        )),
    }
}

fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| os_err(path, &e))
}

fn read_text_ignore(path: &Path) -> Result<String, String> {
    let bytes = read_bytes(path)?;
    let mut out = String::new();
    let mut rest: &[u8] = &bytes;
    while !rest.is_empty() {
        match std::str::from_utf8(rest) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(err) => {
                let valid = err.valid_up_to();
                if valid > 0 {
                    out.push_str(std::str::from_utf8(&rest[..valid]).unwrap_or(""));
                }
                match err.error_len() {
                    Some(n) => rest = &rest[valid + n..],
                    None => break,
                }
            }
        }
    }
    Ok(out)
}

fn os_err(path: &Path, err: &std::io::Error) -> String {
    let errno = err.raw_os_error().unwrap_or(0);
    let class = match errno {
        2 => "FileNotFoundError",
        13 | 1 => "PermissionError",
        17 => "FileExistsError",
        20 => "NotADirectoryError",
        21 => "IsADirectoryError",
        _ => "OSError",
    };
    format!(
        "{class}: [Errno {errno}] {}: '{}'",
        err.kind(),
        path.display()
    )
}

fn split_lines_keepends(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        let mut end = i + 1;
        if ch == '\r' {
            if i + 1 < chars.len() && chars[i + 1] == '\n' {
                end = i + 2;
            }
        } else if matches!(
            ch,
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            end = i + 1;
        } else {
            i += 1;
            continue;
        }
        out.push(chars[start..end].iter().collect());
        start = end;
        i = end;
    }
    if start < chars.len() {
        out.push(chars[start..].iter().collect());
    }
    out
}

fn split_line_ending(line: &str) -> (String, String) {
    if let Some(stripped) = line.strip_suffix("\r\n") {
        (stripped.to_string(), "\r\n".to_string())
    } else if let Some(stripped) = line.strip_suffix('\n') {
        (stripped.to_string(), "\n".to_string())
    } else {
        (line.to_string(), String::new())
    }
}

fn line_indent_width(line: &str) -> usize {
    let mut width = 0usize;
    for ch in line.chars() {
        if ch == ' ' {
            width += 1;
        } else if ch == '\t' {
            width += 4 - (width % 4);
        } else {
            break;
        }
    }
    width
}

fn expandtabs4(s: &str) -> String {
    let mut out = String::new();
    let mut col = 0usize;
    for ch in s.chars() {
        if ch == '\t' {
            let n = 4 - (col % 4);
            for _ in 0..n {
                out.push(' ');
            }
            col += n;
        } else {
            out.push(ch);
            if ch == '\n' || ch == '\r' {
                col = 0;
            } else {
                col += 1;
            }
        }
    }
    out
}

fn has_symlink_component(file_path: &Path, vault_root: &Path) -> bool {
    let resolved_root = py_resolve(vault_root);
    let Some(rel_parts) = relative_parts(file_path, vault_root) else {
        return true;
    };
    let mut curr = vault_root.to_path_buf();
    for part in rel_parts {
        curr = curr.join(part);
        if is_symlink(&curr) {
            return true;
        }
    }
    let resolved_file = py_resolve(file_path);
    !is_relative_to(&resolved_file, &resolved_root)
}

// --- date -----------------------------------------------------------------

/// UTC `%Y-%m-%d` for `datetime.now(timezone.utc)`.
fn today_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

// --- frontmatter ----------------------------------------------------------

fn frontmatter_re() -> Result<Regex, String> {
    rx(r"^---[ \t]*(\r?\n)(?:([\s\S]*?)\r?\n)?---[ \t]*(\r?\n|\z)([\s\S]*)\z")
}

/// Python `_split_frontmatter`: `(fm_prefix, yaml_text, body)`.
fn split_frontmatter(content: &str) -> Result<(String, Option<String>, String), String> {
    let bom = if content.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let text = &content[bom.len()..];
    if !text.starts_with("---") {
        return Ok((String::new(), None, content.to_string()));
    }
    let re = frontmatter_re()?;
    let Ok(Some(caps)) = re.captures(text) else {
        return Ok((String::new(), None, content.to_string()));
    };
    let yaml_text = Some(group(&caps, 2));
    let body = group(&caps, 4);
    let start4 = caps.get(4).map(|m| m.start()).unwrap_or(0);
    let fm_prefix = format!("{bom}{}", &text[..start4]);
    Ok((fm_prefix, yaml_text, body))
}

/// Port of `find_vault_root` (`scripts/vault_correct.py:167`).
///
/// `start_path` defaults to `None` in the source.
pub fn find_vault_root(start_path: Option<Value>) -> Result<Value, String> {
    if let Some(v) = &start_path
        && !matches!(v, Value::Null)
    {
        let p = path_from_any(v)?;
        return Ok(path_marker(&py_resolve(&py_expanduser(&p))));
    }
    let cwd = std::env::current_dir()
        .map(|p| py_resolve(&p))
        .unwrap_or_else(|_| PathBuf::from("/"));
    let mut chain: Vec<PathBuf> = vec![cwd.clone()];
    let mut parent = cwd.clone();
    while let Some(p) = parent.parent() {
        if p == parent {
            break;
        }
        chain.push(p.to_path_buf());
        parent = p.to_path_buf();
    }
    for p in &chain {
        if path_exists(&p.join("GEMINI.md"))
            || path_exists(&p.join("wiki"))
            || path_exists(&p.join("raw"))
        {
            return Ok(path_marker(&py_resolve(p)));
        }
    }
    let vault_env = std::env::var("OBSIDIAN_VAULT_PATH")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            std::env::var("KC_VAULT_PATH")
                .ok()
                .filter(|s| !s.is_empty())
        });
    let default_vault = match &vault_env {
        Some(env) => py_resolve(&py_expanduser(Path::new(env))),
        None => {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
            py_resolve(&Path::new(&home).join("ObsidianVault"))
        }
    };
    if is_dir(&default_vault.join("wiki")) {
        return Ok(path_marker(&default_vault));
    }
    Ok(path_marker(&cwd))
}

/// Port of `parse_frontmatter` (`scripts/vault_correct.py:193`).
pub fn parse_frontmatter(content: Value) -> Result<Value, String> {
    let content = require_str(&content, "startswith")?;
    let (_fm_prefix, fm_text, body) = split_frontmatter(&content)?;
    let Some(fm_text) = fm_text else {
        return Ok(json!({"$tuple": [{}, content]}));
    };
    if trim(&fm_text).is_empty() {
        return Ok(json!({"$tuple": [{}, body]}));
    }
    let fm = okf_rs::port::parse_frontmatter(fm_text, false, true)?;
    Ok(json!({"$tuple": [fm, body]}))
}

/// Port of `update_frontmatter_date` (`scripts/vault_correct.py:203`).
///
/// `new_date` defaults to `None` in the source.
pub fn update_frontmatter_date(content: Value, new_date: Option<String>) -> Result<String, String> {
    let content = require_str(&content, "startswith")?;
    let new_date = new_date.unwrap_or_else(today_utc);

    let bom = if content.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let text = &content[bom.len()..];
    if !text.starts_with("---") {
        return Ok(content);
    }
    let re = frontmatter_re()?;
    let Ok(Some(caps)) = re.captures(text) else {
        return Ok(content);
    };
    let nl = group(&caps, 1);
    let fm_text = group(&caps, 2);
    let close_nl = group(&caps, 3);
    let body = group(&caps, 4);

    let updated_re = rxm(r"^updated:[ \t]*[^\r\n]*(?=\r?$)")?;
    let new_fm = if updated_re.is_match(&fm_text).unwrap_or(false) {
        match updated_re.find(&fm_text) {
            Ok(Some(m)) => {
                let updated_line = format!("updated: {new_date}");
                format!(
                    "{}{}{}",
                    &fm_text[..m.start()],
                    updated_line,
                    &fm_text[m.end()..]
                )
            }
            _ => fm_text.clone(),
        }
    } else if !trim(&fm_text).is_empty() {
        format!(
            "{}updated: {new_date}",
            rstrip_crlf(&fm_text).to_string() + &nl
        )
    } else {
        format!("updated: {new_date}")
    };

    Ok(format!("{bom}---{nl}{new_fm}{nl}---{close_nl}{body}"))
}

// --- reserved / historical ------------------------------------------------

fn is_reserved_inner(file_path: &Path, vault_root: &Path) -> Result<(bool, String), String> {
    if has_symlink_component(file_path, vault_root) {
        return Ok((
            true,
            "Symlink or out-of-vault path excluded from mutation".to_string(),
        ));
    }
    let Some(rel_parts) = relative_parts(file_path, vault_root) else {
        return Ok((true, "Path escapes vault root".to_string()));
    };
    let parts_lower: Vec<String> = rel_parts.iter().map(|p| p.to_lowercase()).collect();
    if parts_lower.is_empty() {
        return Ok((true, "Invalid empty relative path".to_string()));
    }
    for dir_part in &parts_lower[..parts_lower.len() - 1] {
        if RESERVED_DIRS.contains(&dir_part.as_str()) {
            return Ok((true, format!("Located in reserved directory '{dir_part}/'")));
        }
    }
    let last = parts_lower.last().cloned().unwrap_or_default();
    if RESERVED_FILENAMES.contains(&last.as_str()) {
        let rel = relative_display(file_path, vault_root).unwrap_or_default();
        return Ok((
            true,
            format!("Reserved instruction/config/index file '{rel}'"),
        ));
    }
    Ok((false, String::new()))
}

fn is_reserved_values(file_path: &Value, vault_root: &Value) -> Result<(bool, String), String> {
    let root = require_path_attr(vault_root, "resolve")?;
    let fp = require_path_attr(file_path, "relative_to")?;
    is_reserved_inner(&fp, &root)
}

/// Port of `is_reserved_or_instruction_path` (`scripts/vault_correct.py:238`).
pub fn is_reserved_or_instruction_path(
    file_path: Value,
    vault_root: Value,
) -> Result<Value, String> {
    let (reserved, reason) = is_reserved_values(&file_path, &vault_root)?;
    Ok(json!({"$tuple": [reserved, reason]}))
}

fn is_historical_inner(
    file_path: &Path,
    vault_root: &Path,
    frontmatter: &Value,
) -> Result<(bool, String), String> {
    if has_symlink_component(file_path, vault_root) {
        return Ok((true, "Symlink path excluded from mutation".to_string()));
    }
    let Some(rel_parts) = relative_parts(file_path, vault_root) else {
        return Ok((true, "Path escapes vault root".to_string()));
    };
    let rel_posix = rel_parts.join("/");
    let rel_lower = rel_posix.to_lowercase();
    let parts_lower: Vec<String> = rel_parts.iter().map(|p| p.to_lowercase()).collect();

    if rel_lower == "log.md" {
        return Ok((true, "Operations audit log is immutable ledger".to_string()));
    }
    if rel_lower == "wiki/skill-impact.md" {
        return Ok((
            true,
            "Skill impact ledger wiki/skill-impact.md is immutable ledger".to_string(),
        ));
    }
    for dir_part in &parts_lower[..parts_lower.len().saturating_sub(1)] {
        if HISTORICAL_DIRS.contains(&dir_part.as_str()) {
            return Ok((true, format!("Located in record directory '{dir_part}/'")));
        }
    }
    if parts_lower.len() >= 2 && parts_lower[0] == "wiki" && parts_lower[1] == "sources" {
        return Ok((
            true,
            "Source summaries in wiki/sources/ represent historical ingest snapshots".to_string(),
        ));
    }
    let stem = path_stem(file_path);
    let date_re = rx(r"\b\d{4}-\d{2}-\d{2}\b")?;
    let month_re = rx(r"\(\d{4}-\d{2}\)")?;
    if date_re.is_match(&stem).unwrap_or(false) || month_re.is_match(&stem).unwrap_or(false) {
        return Ok((
            true,
            format!("Filename contains explicit date provenance '{stem}'"),
        ));
    }
    let status = match frontmatter {
        Value::Object(o) => match o.get("status") {
            Some(v) => py_str(v).to_lowercase().trim().to_string(),
            None => String::new(),
        },
        other => {
            // `frontmatter.get(...)` on a non-dict.
            let _ = other;
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'get'",
                py_type_name(frontmatter)
            ));
        }
    };
    if HISTORICAL_STATUSES.contains(&status.as_str()) {
        return Ok((true, format!("Frontmatter status is '{status}'")));
    }
    Ok((false, String::new()))
}

/// Port of `is_historical_note` (`scripts/vault_correct.py:264`).
pub fn is_historical_note(
    file_path: Value,
    vault_root: Value,
    frontmatter: Value,
) -> Result<Value, String> {
    let root = require_path_attr(&vault_root, "resolve")?;
    let fp = require_path_attr(&file_path, "relative_to")?;
    let (hist, reason) = is_historical_inner(&fp, &root, &frontmatter)?;
    Ok(json!({"$tuple": [hist, reason]}))
}

// --- candidate discovery --------------------------------------------------

fn walk_markdown(root: &Path, excluded_dirs: &HashSet<String>, follow_check: bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    fn visit(dir: &Path, excluded: &HashSet<String>, follow_check: bool, out: &mut Vec<PathBuf>) {
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return,
        };
        let mut dirnames: Vec<String> = Vec::new();
        let mut filenames: Vec<String> = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            if is_dir(&path) {
                dirnames.push(name);
            } else {
                filenames.push(name);
            }
        }
        dirnames.sort();
        filenames.sort();
        for f in filenames {
            if f.ends_with(".md") {
                out.push(dir.join(&f));
            }
        }
        for d in dirnames {
            if excluded.contains(&d.to_lowercase()) {
                continue;
            }
            let d_path = dir.join(&d);
            if follow_check && is_symlink(&d_path) {
                continue;
            }
            if is_dir(&d_path) {
                visit(&d_path, excluded, follow_check, out);
            }
        }
    }
    visit(root, excluded_dirs, follow_check, &mut out);
    out
}

fn iter_terms(value: &Value) -> Result<Vec<String>, String> {
    match value {
        Value::Array(arr) => Ok(arr
            .iter()
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => py_str(other),
            })
            .collect()),
        Value::String(s) => Ok(s.chars().map(|c| c.to_string()).collect()),
        Value::Object(o) => {
            if let Some(Value::Array(arr)) = o.get("$tuple") {
                Ok(arr
                    .iter()
                    .map(|v| match v {
                        Value::String(s) => s.clone(),
                        other => py_str(other),
                    })
                    .collect())
            } else {
                Err(format!(
                    "TypeError: '{}' object is not iterable",
                    py_type_name(value)
                ))
            }
        }
        other => Err(format!(
            "TypeError: '{}' object is not iterable",
            py_type_name(other)
        )),
    }
}

/// Port of `find_candidate_notes` (`scripts/vault_correct.py:319`).
///
/// `exclude_patterns` defaults to `None` in the source.
pub fn find_candidate_notes(
    vault_root: Value,
    terms: Value,
    exclude_patterns: Option<Value>,
) -> Result<Vec<Value>, String> {
    let root = path_fspath(&vault_root)?;
    let mut excluded: HashSet<String> = RESERVED_DIRS.iter().map(|s| s.to_string()).collect();
    if let Some(pat) = &exclude_patterns
        && truthy(pat)
    {
        for p in iter_terms(pat)? {
            excluded.insert(p.to_lowercase());
        }
    }
    let mut matched: Vec<Value> = Vec::new();
    let files = walk_markdown(&root, &excluded, true);
    for full_path in files {
        let (is_reserved, _reason) = match marker_path(&vault_root) {
            Some(root_marker) => is_reserved_inner(&full_path, &root_marker)?,
            None => {
                let _ = require_path_attr(&vault_root, "resolve")?;
                (false, String::new())
            }
        };
        if is_reserved {
            continue;
        }
        let text = match read_text_ignore(&full_path) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let term_list = iter_terms(&terms)?;
        for term in term_list {
            if term.is_empty() {
                continue;
            }
            let escaped = re_escape(&term);
            let Ok(re) = rxi(&escaped) else { continue };
            if re.is_match(&text).unwrap_or(false) {
                matched.push(path_marker(&full_path));
                break;
            }
        }
    }
    Ok(matched)
}

fn fact_string(fact: &Value) -> Result<String, String> {
    match fact {
        Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "TypeError: expected string or bytes-like object, got '{}'",
            py_type_name(other)
        )),
    }
}

fn classify_notes_inner(
    matched_files: &[Value],
    vault_root: &Value,
    target_authoritative: Option<&str>,
    fact: &str,
) -> Result<Value, String> {
    let mut classified = Map::new();
    for key in [
        "authoritative",
        "restatement",
        "historical",
        "unclassified",
        "excluded",
    ] {
        classified.insert(key.to_string(), Value::Array(Vec::new()));
    }

    let mut target_stem: Option<String> = None;
    let mut target_norm: Option<String> = None;
    if let Some(target) = target_authoritative
        && truthy(&Value::String(target.to_string()))
    {
        let norm = target.replace('\\', "/").trim().to_lowercase();
        target_norm = Some(norm);
        target_stem = Some(path_stem(Path::new(target)).to_lowercase());
    }

    for f in matched_files {
        let (is_reserved, res_reason) = is_reserved_values(f, vault_root)?;
        let f_path = require_path_attr(f, "relative_to")?;
        if is_reserved {
            let root = require_path_attr(vault_root, "relative_to")?;
            let rel_exc = relative_display(&f_path, &root).unwrap_or_else(|| py_str(f));
            let entry = json!({
                "path": f,
                "rel_path": rel_exc,
                "title": path_stem(&f_path),
                "reason": res_reason,
            });
            if let Some(Value::Array(arr)) = classified.get_mut("excluded") {
                arr.push(entry);
            }
            continue;
        }
        let root = require_path_attr(vault_root, "relative_to")?;
        let rel = relative_display(&f_path, &root).unwrap_or_default();
        let Ok(content) = read_text_ignore(&f_path) else {
            continue;
        };
        let fm = parse_frontmatter_value(&content)?;
        let raw_title = match &fm {
            Value::Object(o) => o.get("title").cloned(),
            _ => None,
        };
        let title = match &raw_title {
            Some(v) if !matches!(v, Value::Null) && !trim(&py_str(v)).is_empty() => {
                trim(&py_str(v)).to_string()
            }
            _ => path_stem(&f_path),
        };

        let (is_hist, reason) = is_historical_inner(&f_path, &root, &fm)?;
        if is_hist {
            let entry = json!({
                "path": f,
                "rel_path": rel,
                "title": title,
                "reason": reason,
                "frontmatter": fm,
            });
            if let Some(Value::Array(arr)) = classified.get_mut("historical") {
                arr.push(entry);
            }
            continue;
        }

        let mut is_auth = false;
        if let (Some(ts), Some(tn)) = (&target_stem, &target_norm) {
            let f_stem_lower = path_stem(&f_path).to_lowercase();
            if rel.to_lowercase() == *tn
                || f_stem_lower == *ts
                || title.to_lowercase() == *ts
                || title.to_lowercase() == *tn
            {
                is_auth = true;
            }
        } else if (rel.starts_with("wiki/entities/") || rel.starts_with("wiki/concepts/"))
            && path_stem(&f_path)
                .to_lowercase()
                .contains(&fact.to_lowercase())
        {
            is_auth = true;
        }
        let entry = json!({
            "path": f,
            "rel_path": rel,
            "title": title,
            "frontmatter": fm,
        });
        let key = if is_auth {
            "authoritative"
        } else {
            "restatement"
        };
        if let Some(Value::Array(arr)) = classified.get_mut(key) {
            arr.push(entry);
        }
    }
    Ok(Value::Object(classified))
}

fn parse_frontmatter_value(content: &str) -> Result<Value, String> {
    let (_fm_prefix, fm_text, _body) = split_frontmatter(content)?;
    let Some(fm_text) = fm_text else {
        return Ok(json!({}));
    };
    if trim(&fm_text).is_empty() {
        return Ok(json!({}));
    }
    okf_rs::port::parse_frontmatter(fm_text, false, true)
}

/// Port of `classify_notes` (`scripts/vault_correct.py:356`).
///
/// `target_authoritative` defaults to `None`; `fact` defaults to `""`.
pub fn classify_notes(
    matched_files: Vec<Value>,
    vault_root: Value,
    target_authoritative: Option<String>,
    fact: String,
) -> Result<Value, String> {
    classify_notes_inner(
        &matched_files,
        &vault_root,
        target_authoritative.as_deref(),
        &fact,
    )
}

// --- protected-span masking ----------------------------------------------

fn select_pua_sentinel_base(text: &str) -> (char, char, u32) {
    for base in [0xE000u32, 0xE200, 0xE400, 0xF0000] {
        let open_ch = char::from_u32(base).unwrap_or('\u{e000}');
        let close_ch = char::from_u32(base + 1).unwrap_or('\u{e001}');
        let digit_base = base + 0x10;
        let used = text.chars().any(|ch| {
            let cp = ch as u32;
            cp == base || cp == base + 1 || (digit_base..=digit_base + 15).contains(&cp)
        });
        if !used {
            return (open_ch, close_ch, digit_base);
        }
    }
    (
        char::from_u32(0x10F000).unwrap_or('\u{10f000}'),
        char::from_u32(0x10F001).unwrap_or('\u{10f001}'),
        0x10F010,
    )
}

struct Masker {
    tokens: Vec<String>,
    placeholders: Vec<String>,
    open_ch: char,
    close_ch: char,
    digit_base: u32,
}

impl Masker {
    fn new(body: &str) -> Self {
        let (open_ch, close_ch, digit_base) = select_pua_sentinel_base(body);
        Masker {
            tokens: Vec::new(),
            placeholders: Vec::new(),
            open_ch,
            close_ch,
            digit_base,
        }
    }

    fn encode(&mut self, raw: &str) -> String {
        let idx = self.tokens.len();
        self.tokens.push(raw.to_string());
        let hex_digits = format!("{idx:x}");
        let mut encoded = String::new();
        for ch in hex_digits.chars() {
            if let Some(d) = ch.to_digit(16)
                && let Some(c) = char::from_u32(self.digit_base + d)
            {
                encoded.push(c);
            }
        }
        let placeholder = format!("{}{}{}", self.open_ch, encoded, self.close_ch);
        self.placeholders.push(placeholder.clone());
        placeholder
    }

    fn restore(&self, text: &str) -> Result<String, String> {
        let mut out = text.to_string();
        for (placeholder, original) in self.placeholders.iter().zip(self.tokens.iter()).rev() {
            if out.matches(placeholder).count() != 1 {
                return Err(
                    "ValueError: Protected span sentinel corrupted during replacement; aborting write."
                        .to_string(),
                );
            }
            if let Some(pos) = out.find(placeholder) {
                out = format!(
                    "{}{}{}",
                    &out[..pos],
                    original,
                    &out[pos + placeholder.len()..]
                );
            }
        }
        if out.contains(self.open_ch) || out.contains(self.close_ch) {
            return Err(
                "ValueError: Unrestored protected span sentinel detected after replacement."
                    .to_string(),
            );
        }
        Ok(out)
    }
}

fn mask_fenced_code_blocks(
    body: &str,
    masker: &mut Masker,
) -> Result<(String, HashSet<String>, Vec<String>), String> {
    let lines = split_lines_keepends(body);
    let mut out: Vec<String> = Vec::new();
    let mut fence_placeholders: HashSet<String> = HashSet::new();
    let mut warnings: Vec<String> = Vec::new();
    let bq_re = rx(r"^((?:[ \t]*>[ \t]?)*)([\s\S]*)$")?;
    let open_re = rx(r"^([ \t]*)(`{3,}|~{3,})([^\r\n]*)$")?;
    let list_re = rx(r"^([ \t]*(?:[-*+]|\d+[.)])[ \t]+(?:\[[ xX]\][ \t]+)?)")?;
    let mut i = 0usize;
    while i < lines.len() {
        let line_no_nl = split_line_ending(&lines[i]).0;
        let (bq_prefix, inner) = match bq_re.captures(&line_no_nl) {
            Ok(Some(c)) => (group(&c, 1), group(&c, 2)),
            _ => (String::new(), line_no_nl.clone()),
        };
        let bq_depth = bq_prefix.matches('>').count();
        let mut m_open_parts: Option<(String, String, String)> = None;
        let mut list_prefix = String::new();
        if let Ok(Some(m_open)) = open_re.captures(&inner) {
            m_open_parts = Some((group(&m_open, 1), group(&m_open, 2), group(&m_open, 3)));
        } else if let Ok(Some(m_list)) = list_re.captures(&inner) {
            list_prefix = group(&m_list, 0);
            let rest = char_slice(&inner, char_count(&list_prefix), char_count(&inner));
            if let Ok(Some(m_open)) = open_re.captures(&rest) {
                m_open_parts = Some((group(&m_open, 1), group(&m_open, 2), group(&m_open, 3)));
            }
        }
        if let Some((open_indent, fence_seq, info)) = m_open_parts {
            let fence_char = fence_seq.chars().next().unwrap_or('`');
            let fence_len = char_count(&fence_seq);
            if fence_char == '`' && info.contains('`') {
                out.push(lines[i].clone());
                i += 1;
                continue;
            }
            let close_pattern = format!(
                r"^[ \t]*{}{{{},}}[ \t]*$",
                re_escape(&fence_char.to_string()),
                fence_len
            );
            let close_re = rx(&close_pattern)?;
            let mut closed_idx: Option<usize> = None;
            for (j, line_j) in lines.iter().enumerate().skip(i + 1) {
                let j_no_nl = split_line_ending(line_j).0;
                let (j_bq_prefix, j_inner) = match bq_re.captures(&j_no_nl) {
                    Ok(Some(c)) => (group(&c, 1), group(&c, 2)),
                    _ => (String::new(), j_no_nl.clone()),
                };
                let j_bq_depth = j_bq_prefix.matches('>').count();
                if j_bq_depth < bq_depth {
                    break;
                }
                if close_re.is_match(&j_inner).unwrap_or(false) {
                    closed_idx = Some(j);
                    break;
                }
            }
            let Some(closed_idx) = closed_idx else {
                warnings.push(format!(
                    "Unclosed {fence_seq} code fence at body line {}; skipping note edits to avoid corrupting unclosed code.",
                    i + 1
                ));
                return Ok((body.to_string(), HashSet::new(), warnings));
            };
            let end_exclusive = closed_idx + 1;
            let mask_prefix = format!("{bq_prefix}{list_prefix}{open_indent}");
            let block_text = lines[i..end_exclusive].concat();
            let last_nl = split_line_ending(&lines[end_exclusive - 1]).1;
            let prefix_chars = char_count(&mask_prefix);
            let mut raw_inner_block =
                char_slice(&block_text, prefix_chars, char_count(&block_text));
            if !last_nl.is_empty() && raw_inner_block.ends_with(&last_nl) {
                let cut = raw_inner_block.len() - last_nl.len();
                raw_inner_block.truncate(cut);
            }
            let placeholder = masker.encode(&raw_inner_block);
            if mask_prefix.is_empty() {
                fence_placeholders.insert(placeholder.clone());
            }
            out.push(format!("{mask_prefix}{placeholder}{last_nl}"));
            i = end_exclusive;
            continue;
        }
        out.push(lines[i].clone());
        i += 1;
    }
    Ok((out.concat(), fence_placeholders, warnings))
}

fn mask_indented_code_blocks(
    text: &str,
    masker: &mut Masker,
    fence_placeholders: &HashSet<String>,
) -> Result<String, String> {
    let lines = split_lines_keepends(text);
    let mut out: Vec<String> = Vec::new();
    let mut idx = 0usize;
    let mut can_start_indented = true;
    let mut list_code_threshold: Option<usize> = None;
    let list_re = rx(r"^([ \t]*(?:[-*+]|\d+[.)])[ \t]+(?:\[[ xX]\][ \t]+)?)")?;
    let heading_re = rx(r"^[ \t]{0,3}#{1,6}(?:[ \t]|$)")?;

    while idx < lines.len() {
        let line = lines[idx].clone();
        let stripped_no_nl = rstrip_crlf(&line).to_string();
        let stripped = trim(&stripped_no_nl).to_string();
        let indent = line_indent_width(&stripped_no_nl);

        if stripped.is_empty() {
            out.push(line);
            can_start_indented = true;
            idx += 1;
            continue;
        }

        let list_match = list_re.captures(&stripped_no_nl).ok().flatten();
        if list_match.is_some() && indent < list_code_threshold.unwrap_or(4) {
            let m0 = list_match.as_ref().map(|c| group(c, 0)).unwrap_or_default();
            list_code_threshold = Some(char_count(&expandtabs4(&m0)) + 4);
            can_start_indented = false;
            out.push(line);
            idx += 1;
            continue;
        }

        let min_code_indent = list_code_threshold.unwrap_or(4);
        if can_start_indented && indent >= min_code_indent && list_match.is_none() {
            let mut block_lines: Vec<String> = vec![line];
            idx += 1;
            while idx < lines.len() {
                let nxt = lines[idx].clone();
                let nxt_no_nl = rstrip_crlf(&nxt).to_string();
                if trim(&nxt_no_nl).is_empty() || line_indent_width(&nxt_no_nl) >= min_code_indent {
                    block_lines.push(nxt);
                    idx += 1;
                } else {
                    break;
                }
            }
            let mut trailing_blanks: Vec<String> = Vec::new();
            while let Some(last) = block_lines.last() {
                if trim(rstrip_crlf(last)).is_empty() {
                    trailing_blanks.push(block_lines.pop().unwrap_or_default());
                } else {
                    break;
                }
            }
            let block_text = block_lines.concat();
            out.push(masker.encode(&block_text));
            for tb in trailing_blanks.into_iter().rev() {
                out.push(tb);
            }
            can_start_indented = true;
            continue;
        }

        if indent == 0 && list_match.is_none() {
            list_code_threshold = None;
        }
        out.push(line);
        let is_fence_or_heading = heading_re.is_match(&stripped_no_nl).unwrap_or(false)
            || fence_placeholders.contains(&stripped);
        can_start_indented = is_fence_or_heading;
        idx += 1;
    }
    Ok(out.concat())
}

fn mask_body_protected_spans(
    body: &str,
    warnings_out: &mut Vec<String>,
) -> Result<(String, Masker), String> {
    let mut masker = Masker::new(body);
    let html_re = rx(r"<!--[\s\S]*?-->")?;
    let masked = regex_replace(&html_re, body, |caps: &Captures<'_, str>| {
        let raw = group(caps, 0);
        masker.encode(&raw)
    });
    let mut local_warnings: Vec<String> = Vec::new();
    let (mut masked, fence_placeholders, fence_warnings) =
        mask_fenced_code_blocks(&masked, &mut masker)?;
    local_warnings.extend(fence_warnings);
    if !local_warnings.is_empty() && warnings_out.is_empty() {
        warnings_out.extend(local_warnings.clone());
    }
    let inline_re = rx(r"(?<!`)(`+)(?!`)[^\n]*?(?<!`)\1(?!`)")?;
    masked = regex_replace(&inline_re, &masked, |caps: &Captures<'_, str>| {
        let raw = group(caps, 0);
        masker.encode(&raw)
    });
    masked = mask_indented_code_blocks(&masked, &mut masker, &fence_placeholders)?;
    let links_re = rx(r#"\[\[[^\]\n]+\]\]|(?<=\])\([^)\n]+\)|https?://[^\s<>\[\]()"']+"#)?;
    masked = regex_replace(&links_re, &masked, |caps: &Captures<'_, str>| {
        let raw = group(caps, 0);
        masker.encode(&raw)
    });
    Ok((masked, masker))
}

fn build_boundary_pattern(pat: &str) -> String {
    let mut escaped = re_escape(pat);
    let chars: Vec<char> = pat.chars().collect();
    if let Some(first) = chars.first()
        && (first.is_alphanumeric() || *first == '_')
    {
        escaped = format!(r"(?<![\w.]){escaped}");
    }
    if let Some(last) = chars.last()
        && (last.is_alphanumeric() || *last == '_')
    {
        escaped = format!(r"{escaped}(?![\w]|\.\d)");
    }
    escaped
}

/// Port of `replace_restatements_with_link` (`scripts/vault_correct.py:710`).
///
/// `warnings_out` defaults to `None` in the source; the Rust port cannot
/// mutate the caller's Python list (the bridge copies it), and the internal
/// sweep uses its own list. The return value matches the source.
pub fn replace_restatements_with_link(
    content: Value,
    stale_patterns: Value,
    authoritative_title: Value,
    warnings_out: Option<Value>,
) -> Result<Value, String> {
    let _ = warnings_out;
    let patterns = iter_terms(&stale_patterns)?;
    let mut valid_patterns: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for p in &patterns {
        let stripped = trim(p).to_string();
        if !p.is_empty() && !stripped.is_empty() && seen.insert(stripped.clone()) {
            valid_patterns.push(stripped);
        }
    }
    valid_patterns.sort_by_key(|p| std::cmp::Reverse(char_count(p)));
    if valid_patterns.is_empty() {
        return Ok(json!({"$tuple": [content, 0]}));
    }
    let content_str = require_str(&content, "startswith")?;
    let title = py_str(&authoritative_title);

    let (fm_prefix, _fm_yaml, body) = split_frontmatter(&content_str)?;
    let mut local_warnings: Vec<String> = Vec::new();
    let (masked_body, masker) = mask_body_protected_spans(&body, &mut local_warnings)?;
    if !local_warnings.is_empty() {
        return Ok(json!({"$tuple": [content, 0]}));
    }

    let link_target = format!("[[{title}]]");
    let combined = valid_patterns
        .iter()
        .map(|p| build_boundary_pattern(p))
        .collect::<Vec<_>>()
        .join("|");
    let regex = rxi(&combined)?;
    let mut replacements_made: i64 = 0;
    let new_masked_body = regex
        .replace_all(&masked_body, |_: &Captures<'_, str>| {
            replacements_made += 1;
            link_target.clone()
        })
        .into_owned();
    if replacements_made == 0 {
        return Ok(json!({"$tuple": [content, 0]}));
    }
    let new_body = masker.restore(&new_masked_body)?;
    let out = format!("{fm_prefix}{new_body}");
    Ok(json!({"$tuple": [out, replacements_made]}))
}

fn trim_fact_overlap(fact: &str, before: &str, after: &str) -> String {
    let mut rem: Vec<char> = fact.chars().collect();
    if !before.is_empty() && !rem.is_empty() {
        let before_chars: Vec<char> = before.chars().collect();
        let max_k = before_chars.len().min(rem.len());
        let mut best_prefix = 0usize;
        for k in (1..=max_k).rev() {
            let candidate: String = rem[..k].iter().collect();
            if trim(&candidate).is_empty() {
                continue;
            }
            let tail: String = before_chars[before_chars.len() - k..].iter().collect();
            if tail.to_lowercase() != candidate.to_lowercase() {
                continue;
            }
            let start_idx = before_chars.len() - k;
            if start_idx > 0
                && before_chars[start_idx - 1].is_alphanumeric()
                && rem[0].is_alphanumeric()
            {
                continue;
            }
            if k < rem.len() && rem[k - 1].is_alphanumeric() && rem[k].is_alphanumeric() {
                continue;
            }
            best_prefix = k;
            break;
        }
        if best_prefix > 0 {
            let rest: String = rem[best_prefix..].iter().collect();
            if !trim(&rest).is_empty() {
                rem = rem[best_prefix..].to_vec();
            }
        }
    }
    if !after.is_empty() && !rem.is_empty() {
        let after_chars: Vec<char> = after.chars().collect();
        let max_k = after_chars.len().min(rem.len());
        let mut best_suffix = 0usize;
        for k in (1..=max_k).rev() {
            let candidate: String = rem[rem.len() - k..].iter().collect();
            if trim(&candidate).is_empty() {
                continue;
            }
            let head: String = after_chars[..k].iter().collect();
            if head.to_lowercase() != candidate.to_lowercase() {
                continue;
            }
            if k < rem.len()
                && rem[rem.len() - k - 1].is_alphanumeric()
                && rem[rem.len() - k].is_alphanumeric()
            {
                continue;
            }
            if k < after_chars.len()
                && rem[rem.len() - 1].is_alphanumeric()
                && after_chars[k].is_alphanumeric()
            {
                continue;
            }
            best_suffix = k;
            break;
        }
        if best_suffix > 0 {
            let rest: String = rem[..rem.len() - best_suffix].iter().collect();
            if !trim(&rest).is_empty() {
                rem = rem[..rem.len() - best_suffix].to_vec();
            }
        }
    }
    rem.into_iter().collect()
}

fn replace_stale_in_authoritative_body(
    body: &str,
    stale_claim: &str,
    fact: &str,
    replacement: Option<&str>,
    warnings_out: &mut Vec<String>,
) -> Result<(String, i64), String> {
    let mut local_warnings: Vec<String> = Vec::new();
    let (masked_body, masker) = mask_body_protected_spans(body, &mut local_warnings)?;
    if !local_warnings.is_empty() && warnings_out.is_empty() {
        warnings_out.extend(local_warnings.clone());
    }
    if !local_warnings.is_empty() {
        return Ok((body.to_string(), 0));
    }
    let regex = rxi(&build_boundary_pattern(stale_claim))?;
    if !regex.is_match(&masked_body).unwrap_or(false) {
        return Ok((body.to_string(), 0));
    }

    let mut total_replacements: i64 = 0;
    let mut new_lines: Vec<String> = Vec::new();
    for raw_line in split_lines_keepends(&masked_body) {
        let (line_text, line_end) = split_line_ending(&raw_line);
        if regex.is_match(&line_text).unwrap_or(false) {
            let mut line_count: i64 = 0;
            let updated = regex
                .replace_all(&line_text, |caps: &Captures<'_, str>| {
                    line_count += 1;
                    if let Some(rep) = replacement {
                        return rep.to_string();
                    }
                    let m = caps.get(0);
                    let (bs, be) = m.map(|m| (m.start(), m.end())).unwrap_or((0, 0));
                    let start_char = line_text[..bs].chars().count();
                    let end_char = line_text[..be].chars().count();
                    let before = char_slice(&line_text, 0, start_char);
                    let after = char_slice(&line_text, end_char, char_count(&line_text));
                    trim_fact_overlap(fact, &before, &after)
                })
                .into_owned();
            total_replacements += line_count;
            new_lines.push(format!("{updated}{line_end}"));
        } else {
            new_lines.push(raw_line);
        }
    }
    if total_replacements == 0 {
        return Ok((body.to_string(), 0));
    }
    let restored = masker.restore(&new_lines.concat())?;
    Ok((restored, total_replacements))
}

// --- atomic write / CAS ---------------------------------------------------

enum AtomicError {
    Cas(String),
    Other(String),
}

fn atomic_write_text(
    target_path: &Path,
    new_content: &str,
    expected_sha256: Option<&str>,
) -> Result<(), AtomicError> {
    if is_symlink(target_path) {
        return Err(AtomicError::Other(format!(
            "OSError: Refusing to write symlink: {}",
            target_path.display()
        )));
    }
    if let Some(expected) = expected_sha256 {
        let current_bytes = match read_bytes(target_path) {
            Ok(b) => b,
            Err(e) if e.starts_with("FileNotFoundError") => {
                return Err(AtomicError::Cas(format!(
                    "CAS conflict: '{}' was removed before write",
                    target_path.display()
                )));
            }
            Err(e) => return Err(AtomicError::Other(e)),
        };
        let current_sha = sha256_bytes(&current_bytes);
        if current_sha != expected {
            return Err(AtomicError::Cas(format!(
                "CAS conflict on '{}': expected {}, got {}",
                target_path.display(),
                &expected[..expected.len().min(12)],
                &current_sha[..current_sha.len().min(12)]
            )));
        }
    }

    let orig_mode: Option<u32> = fs::metadata(target_path)
        .ok()
        .map(|m| m.permissions().mode() & 0o7777);

    let parent = target_path.parent().unwrap_or_else(|| Path::new("."));
    let name = file_name(target_path);
    let mut tmp_path: Option<PathBuf> = None;
    let mut last_err: Option<std::io::Error> = None;
    for attempt in 0..1000u32 {
        let candidate = parent.join(format!(".{}.{}.{}.tmp", name, std::process::id(), attempt));
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&candidate);
        match file {
            Ok(mut f) => {
                if let Err(e) = f.write_all(new_content.as_bytes()) {
                    last_err = Some(e);
                    let _ = fs::remove_file(&candidate);
                    break;
                }
                let _ = f.flush();
                let _ = f.sync_all();
                drop(f);
                tmp_path = Some(candidate);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                last_err = Some(e);
                continue;
            }
            Err(e) => {
                last_err = Some(e);
                break;
            }
        }
    }
    let Some(tmp_path) = tmp_path else {
        let e = last_err
            .map(|e| e.to_string())
            .unwrap_or_else(|| "could not create temp file".to_string());
        return Err(AtomicError::Other(format!("OSError: {e}")));
    };

    if let Some(mode) = orig_mode {
        let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(mode));
    }
    let result = fs::rename(&tmp_path, target_path);
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp_path);
        return Err(AtomicError::Other(format!(
            "OSError: {}: '{}'",
            e,
            target_path.display()
        )));
    }
    Ok(())
}

// --- target resolution ----------------------------------------------------

fn resolve_target_authoritative_direct(
    vault_root: &Path,
    target_authoritative: &str,
) -> Result<(Option<PathBuf>, Option<String>), String> {
    let target_norm = target_authoritative.replace('\\', "/").trim().to_string();
    let target_lower = target_norm.to_lowercase();
    let target_stem = path_stem(Path::new(&target_norm)).to_lowercase();
    let reserved_stems: HashSet<String> = RESERVED_FILENAMES
        .iter()
        .map(|name| name.strip_suffix(".md").unwrap_or(name).to_string())
        .collect();
    if reserved_stems.contains(&target_stem) || RESERVED_FILENAMES.contains(&target_lower.as_str())
    {
        return Ok((
            None,
            Some(format!(
                "Reserved instruction/config/index file '{target_authoritative}'"
            )),
        ));
    }

    let candidates = vec![
        vault_root.join(&target_norm),
        vault_root.join(format!("{target_norm}.md")),
    ];
    for direct_cand in candidates {
        if is_file(&direct_cand) || is_symlink(&direct_cand) {
            let (is_res, reason) = is_reserved_inner(&direct_cand, vault_root)?;
            if is_res {
                return Ok((None, Some(reason)));
            }
            return Ok((Some(direct_cand), None));
        }
    }

    let excluded: HashSet<String> = RESERVED_DIRS.iter().map(|s| s.to_string()).collect();
    for cand in walk_markdown(vault_root, &excluded, true) {
        let (is_res, _) = is_reserved_inner(&cand, vault_root)?;
        if is_res {
            continue;
        }
        let rel = relative_display(&cand, vault_root).unwrap_or_default();
        if rel.to_lowercase() == target_lower || path_stem(&cand).to_lowercase() == target_stem {
            return Ok((Some(cand), None));
        }
        if let Ok(content) = read_text_ignore(&cand)
            && let Ok(fm) = parse_frontmatter_value(&content)
            && let Value::Object(o) = &fm
        {
            let title = match o.get("title") {
                Some(Value::String(s)) => s.trim().to_lowercase(),
                Some(v) if !matches!(v, Value::Null) => py_str(v).trim().to_lowercase(),
                _ => String::new(),
            };
            if !title.is_empty() && (title == target_stem || title == target_lower) {
                return Ok((Some(cand), None));
            }
        }
    }
    Ok((None, None))
}

// --- unified diff ---------------------------------------------------------

struct SequenceMatcher {
    a: Vec<String>,
    b: Vec<String>,
    b2j: HashMap<String, Vec<usize>>,
}

type Opcode = (String, usize, usize, usize, usize);

impl SequenceMatcher {
    fn new(a: &[String], b: &[String]) -> Self {
        let mut b2j: HashMap<String, Vec<usize>> = HashMap::new();
        for (j, item) in b.iter().enumerate() {
            b2j.entry(item.clone()).or_default().push(j);
        }
        let n = b.len();
        if n >= 200 {
            let ntest = n / 100 + 1;
            let popular: Vec<String> = b2j
                .iter()
                .filter(|(_, idxs)| idxs.len() > ntest)
                .map(|(k, _)| k.clone())
                .collect();
            for key in popular {
                b2j.remove(&key);
            }
        }
        SequenceMatcher {
            a: a.to_vec(),
            b: b.to_vec(),
            b2j,
        }
    }

    fn find_longest_match(
        &self,
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> (usize, usize, usize) {
        let mut besti = alo;
        let mut bestj = blo;
        let mut bestsize = 0usize;
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut newj2len: HashMap<usize, usize> = HashMap::new();
            if let Some(indices) = self.b2j.get(&self.a[i]) {
                for &j in indices {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len.get(&j.wrapping_sub(1)).copied().unwrap_or(0) + 1;
                    newj2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }
        while besti > alo && bestj > blo && self.a[besti - 1] == self.b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && self.a[besti + bestsize] == self.b[bestj + bestsize]
        {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    fn matching_blocks(&self) -> Vec<(usize, usize, usize)> {
        let la = self.a.len();
        let lb = self.b.len();
        let mut queue = vec![(0usize, la, 0usize, lb)];
        let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.find_longest_match(alo, ahi, blo, bhi);
            if k > 0 {
                blocks.push((i, j, k));
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        blocks.sort();
        blocks.push((la, lb, 0));
        blocks
    }

    fn opcodes(&self) -> Vec<Opcode> {
        let mut answer = Vec::new();
        let mut i = 0usize;
        let mut j = 0usize;
        for (ai, bj, size) in self.matching_blocks() {
            let tag = if i < ai && j < bj {
                "replace"
            } else if i < ai {
                "delete"
            } else if j < bj {
                "insert"
            } else {
                ""
            };
            if !tag.is_empty() {
                answer.push((tag.to_string(), i, ai, j, bj));
            }
            i = ai + size;
            j = bj + size;
            if size > 0 {
                answer.push(("equal".to_string(), ai, i, bj, j));
            }
        }
        answer
    }

    fn grouped_opcodes(&self, n: usize) -> Vec<Vec<Opcode>> {
        let mut codes = self.opcodes();
        if codes.is_empty() {
            codes.push(("equal".to_string(), 0, 1, 0, 1));
        }
        if let Some(first) = codes.first_mut()
            && first.0 == "equal"
        {
            let (i1, i2, j1, j2) = (first.1, first.2, first.3, first.4);
            *first = (
                "equal".to_string(),
                i1.max(i2.saturating_sub(n)),
                i2,
                j1.max(j2.saturating_sub(n)),
                j2,
            );
        }
        if let Some(last) = codes.last_mut()
            && last.0 == "equal"
        {
            let (i1, i2, j1, j2) = (last.1, last.2, last.3, last.4);
            *last = ("equal".to_string(), i1, i2.min(i1 + n), j1, j2.min(j1 + n));
        }
        let nn = n + n;
        let mut groups: Vec<Vec<Opcode>> = Vec::new();
        let mut group: Vec<Opcode> = Vec::new();
        for (tag, mut i1, i2, mut j1, j2) in codes {
            if tag == "equal" && i2 - i1 > nn {
                group.push((tag.clone(), i1, i2.min(i1 + n), j1, j2.min(j1 + n)));
                groups.push(std::mem::take(&mut group));
                i1 = i1.max(i2.saturating_sub(n));
                j1 = j1.max(j2.saturating_sub(n));
            }
            group.push((tag, i1, i2, j1, j2));
        }
        if !group.is_empty() && !(group.len() == 1 && group[0].0 == "equal") {
            groups.push(group);
        }
        groups
    }
}

fn format_range_unified(start: usize, stop: usize) -> String {
    let mut beginning = start + 1;
    let length = stop.saturating_sub(start);
    if length == 0 {
        beginning -= 1;
    }
    if length <= 1 {
        format!("{beginning}")
    } else {
        format!("{beginning},{length}")
    }
}

fn unified_diff(
    baseline: &[String],
    candidate: &[String],
    fromfile: &str,
    tofile: &str,
    n: usize,
    lineterm: &str,
) -> Vec<String> {
    let matcher = SequenceMatcher::new(baseline, candidate);
    let mut out: Vec<String> = Vec::new();
    let mut started = false;
    for group in matcher.grouped_opcodes(n) {
        if !started {
            started = true;
            out.push(format!("--- {fromfile}{lineterm}"));
            out.push(format!("+++ {tofile}{lineterm}"));
        }
        let first = &group[0];
        let last = &group[group.len() - 1];
        let file1_range = format_range_unified(first.1, last.2);
        let file2_range = format_range_unified(first.3, last.4);
        out.push(format!("@@ -{file1_range} +{file2_range} @@{lineterm}"));
        for (tag, i1, i2, j1, j2) in &group {
            if tag == "equal" {
                for line in &baseline[*i1..*i2] {
                    out.push(format!(" {line}"));
                }
                continue;
            }
            if tag == "replace" || tag == "delete" {
                for line in &baseline[*i1..*i2] {
                    out.push(format!("-{line}"));
                }
            }
            if tag == "replace" || tag == "insert" {
                for line in &candidate[*j1..*j2] {
                    out.push(format!("+{line}"));
                }
            }
        }
    }
    out
}

fn build_unified_diff(rel_path: &str, old_text: &str, new_text: &str) -> String {
    let old_lines = split_lines_keepends(old_text);
    let new_lines = split_lines_keepends(new_text);
    unified_diff(
        &old_lines,
        &new_lines,
        &format!("a/{rel_path}"),
        &format!("b/{rel_path}"),
        3,
        "\n",
    )
    .join("")
}

// --- execute --------------------------------------------------------------

fn bool_opt(value: &Option<bool>) -> bool {
    value.unwrap_or(false)
}

/// Port of `execute_vault_correction` (`scripts/vault_correct.py:969`).
///
/// `stale_claim`, `target_authoritative`, `replacement` and `apply` default to
/// `None`; `dry_run` and `auto` default to `False`.
pub fn execute_vault_correction(
    vault_root: Value,
    fact: Value,
    stale_claim: Option<String>,
    target_authoritative: Option<String>,
    dry_run: Option<bool>,
    auto: Option<bool>,
    replacement: Option<String>,
    apply: Option<bool>,
) -> Result<Value, String> {
    let root_path = path_from_any(&vault_root)?;
    let root_path = py_resolve(&py_expanduser(&root_path));
    let effective_dry_run = if apply.is_some() {
        dry_run.unwrap_or(false) || !bool_opt(&apply)
    } else {
        dry_run.unwrap_or(false)
    };
    let auto_flag = auto.unwrap_or(false);

    let mut results = Map::new();
    results.insert("vault_path".to_string(), json!(root_path.to_string_lossy()));
    results.insert("fact".to_string(), fact.clone());
    results.insert(
        "stale_claim".to_string(),
        match &stale_claim {
            Some(s) => json!(s),
            None => Value::Null,
        },
    );
    results.insert(
        "replacement".to_string(),
        match &replacement {
            Some(s) => json!(s),
            None => Value::Null,
        },
    );
    results.insert("dry_run".to_string(), json!(effective_dry_run));
    results.insert("applied".to_string(), json!(false));
    results.insert("cas_conflict".to_string(), json!(false));
    results.insert("cas_conflicts".to_string(), json!([]));
    results.insert("authoritative_updated".to_string(), json!([]));
    results.insert("restatements_refactored".to_string(), json!([]));
    results.insert("historical_preserved".to_string(), json!([]));
    results.insert("diffs".to_string(), json!([]));
    results.insert("warnings".to_string(), json!([]));
    results.insert("errors".to_string(), json!([]));

    fn push_arr(map: &mut Map<String, Value>, key: &str, value: Value) {
        if let Some(Value::Array(arr)) = map.get_mut(key) {
            arr.push(value);
        }
    }
    fn errors_of(map: &Map<String, Value>) -> Vec<String> {
        match map.get("errors") {
            Some(Value::Array(arr)) => arr
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect(),
            _ => Vec::new(),
        }
    }

    if !path_exists(&root_path) || !is_dir(&root_path) {
        push_arr(
            &mut results,
            "errors",
            json!(format!(
                "Vault path does not exist: {}",
                root_path.to_string_lossy()
            )),
        );
        return Ok(Value::Object(results));
    }

    let stale_opt = match &stale_claim {
        Some(s) if !trim(s).is_empty() => Some(s.clone()),
        _ => None,
    };
    let Some(stale_raw) = stale_opt else {
        push_arr(
            &mut results,
            "errors",
            json!(
                "Explicit stale_claim (--stale) is required to refactor restatements or perform in-place replacement."
            ),
        );
        return Ok(Value::Object(results));
    };
    let clean_stale = trim(&stale_raw).to_string();

    let fact_str = fact_string(&fact)?;
    let mut search_terms: Vec<String> = vec![clean_stale.clone()];
    let keyword_re = rx(r"\b[A-Z][a-zA-Z0-9_\-\.]+\b|\$\d+[\d,]*|\bv\d+[\d\.]*\b|\b\d+[\d,]*\b")?;
    for caps in keyword_re.captures_iter(&fact_str).flatten() {
        let kw = group(&caps, 0);
        if char_count(&kw) > 2
            && !["The", "And", "For", "With", "Not"].contains(&kw.as_str())
            && !search_terms.contains(&kw)
        {
            search_terms.push(kw);
        }
    }

    let candidates = find_candidate_notes_inner(&root_path, &search_terms)?;
    let classified = classify_notes_inner(
        &candidates,
        &path_marker(&root_path),
        target_authoritative.as_deref(),
        &fact_str,
    )?;

    let classified_obj = classified.as_object().cloned().unwrap_or_default();
    if let Some(Value::Array(hist)) = classified_obj.get("historical") {
        for h in hist {
            push_arr(
                &mut results,
                "historical_preserved",
                json!({
                    "rel_path": h.get("rel_path").cloned().unwrap_or(Value::Null),
                    "title": h.get("title").cloned().unwrap_or(Value::Null),
                    "reason": h.get("reason").cloned().unwrap_or(Value::Null),
                }),
            );
        }
    }

    let mut authoritative: Vec<Value> = classified_obj
        .get("authoritative")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let restatement: Vec<Value> = classified_obj
        .get("restatement")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    if authoritative.is_empty()
        && let Some(target) = &target_authoritative
        && !target.is_empty()
    {
        let (direct_path, blocked_reason) =
            resolve_target_authoritative_direct(&root_path, target)?;
        if let Some(reason) = blocked_reason {
            push_arr(
                &mut results,
                "errors",
                json!(format!(
                    "Cannot target protected/reserved path '{target}': {reason}"
                )),
            );
            return Ok(Value::Object(results));
        }
        if let Some(direct_path) = direct_path
            && !candidates
                .iter()
                .any(|c| path_from_any(c).ok().as_deref() == Some(direct_path.as_path()))
        {
            let direct_cls = classify_notes_inner(
                &[path_marker(&direct_path)],
                &path_marker(&root_path),
                Some(target),
                &fact_str,
            )?;
            let direct_obj = direct_cls.as_object().cloned().unwrap_or_default();
            if let Some(Value::Array(hist)) = direct_obj.get("historical")
                && let Some(h0) = hist.first()
            {
                push_arr(
                    &mut results,
                    "historical_preserved",
                    json!({
                        "rel_path": h0.get("rel_path").cloned().unwrap_or(Value::Null),
                        "title": h0.get("title").cloned().unwrap_or(Value::Null),
                        "reason": h0.get("reason").cloned().unwrap_or(Value::Null),
                    }),
                );
                let rel = h0.get("rel_path").and_then(Value::as_str).unwrap_or("");
                let reason = h0.get("reason").and_then(Value::as_str).unwrap_or("");
                push_arr(
                    &mut results,
                    "errors",
                    json!(format!(
                        "Target '{rel}' is historical and cannot be mutated ({reason})."
                    )),
                );
                return Ok(Value::Object(results));
            }
            if let Some(Value::Array(auth)) = direct_obj.get("authoritative") {
                authoritative.extend(auth.iter().cloned());
            }
        }
    }

    if authoritative.is_empty() {
        let msg = if !auto_flag {
            "No authoritative note identified. Provide --target <note> or name an entity/concept."
        } else {
            "Skipping edits: authoritative single-source note could not be resolved."
        };
        push_arr(&mut results, "errors", json!(msg));
        return Ok(Value::Object(results));
    }

    let auth_entry = authoritative[0].clone();
    let auth_path = path_from_any(auth_entry.get("path").unwrap_or(&Value::Null))?;
    let auth_title = auth_entry
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let auth_rel = auth_entry
        .get("rel_path")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let (is_res_auth, res_reason_auth) = is_reserved_inner(&auth_path, &root_path)?;
    if is_res_auth {
        push_arr(
            &mut results,
            "errors",
            json!(format!(
                "Refusing to mutate reserved path {auth_rel}: {res_reason_auth}"
            )),
        );
        return Ok(Value::Object(results));
    }

    struct Planned {
        path: PathBuf,
        rel_path: String,
        expected_sha256: String,
        new_content: String,
    }
    let mut planned_writes: Vec<Planned> = Vec::new();

    let auth_prep: Result<(), (usize, String)> = (|| {
        let auth_bytes = read_bytes(&auth_path).map_err(|e| (0, e))?;
        let auth_sha = sha256_bytes(&auth_bytes);
        let auth_content = std::str::from_utf8(&auth_bytes)
            .map(|s| s.to_string())
            .map_err(|e| (0, format!("UnicodeDecodeError: {e}")))?;
        let (fm_prefix, _fm_yaml, orig_body) =
            split_frontmatter(&auth_content).map_err(|e| (0, e))?;

        let mut auth_warnings: Vec<String> = Vec::new();
        let (mut new_body, auth_replacements) = replace_stale_in_authoritative_body(
            &orig_body,
            &clean_stale,
            &fact_str,
            replacement.as_deref(),
            &mut auth_warnings,
        )
        .map_err(|e| (0, e))?;
        for aw in &auth_warnings {
            push_arr(&mut results, "warnings", json!(format!("{auth_rel}: {aw}")));
        }
        if !auth_warnings.is_empty() {
            push_arr(
                &mut results,
                "authoritative_updated",
                json!({
                    "rel_path": auth_rel,
                    "title": auth_title,
                    "replacements": 0,
                    "status": "skipped_unclosed_fence",
                }),
            );
            push_arr(
                &mut results,
                "errors",
                json!(format!(
                    "Authoritative note '{auth_rel}' skipped due to unclosed code fence; aborting sweep with 0 writes."
                )),
            );
            return Err((1, String::new()));
        }

        if auth_replacements == 0 {
            let insert_text = replacement.clone().unwrap_or_else(|| fact_str.clone());
            if !orig_body.contains(&insert_text) && !orig_body.contains(&fact_str) {
                let nl = if auth_content.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                new_body = format!(
                    "{}{nl}{nl}> [!NOTE] Architectural Specification Update{nl}> {insert_text}{nl}",
                    trim_end(&orig_body)
                );
            }
        }

        if new_body != orig_body {
            let updated_auth =
                update_frontmatter_date(Value::String(format!("{fm_prefix}{new_body}")), None)
                    .map_err(|e| (0, e))?;
            let diff_text = build_unified_diff(&auth_rel, &auth_content, &updated_auth);
            planned_writes.push(Planned {
                path: auth_path.clone(),
                rel_path: auth_rel.clone(),
                expected_sha256: auth_sha.clone(),
                new_content: updated_auth,
            });
            push_arr(
                &mut results,
                "diffs",
                json!({"rel_path": auth_rel, "diff": diff_text}),
            );
            push_arr(
                &mut results,
                "authoritative_updated",
                json!({
                    "rel_path": auth_rel,
                    "title": auth_title,
                    "replacements": auth_replacements,
                    "status": if effective_dry_run { "planned" } else { "updated" },
                }),
            );
        } else {
            push_arr(
                &mut results,
                "authoritative_updated",
                json!({
                    "rel_path": auth_rel,
                    "title": auth_title,
                    "replacements": 0,
                    "status": "unchanged",
                }),
            );
        }
        Ok(())
    })();

    if let Err((kind, message)) = auth_prep {
        if kind == 0 {
            push_arr(
                &mut results,
                "errors",
                json!(format!(
                    "Failed to prepare update for authoritative note {}: {message}",
                    auth_path.to_string_lossy()
                )),
            );
        }
        return Ok(Value::Object(results));
    }

    for rest in &restatement {
        let r_path = path_from_any(rest.get("path").unwrap_or(&Value::Null))?;
        let (is_res_r, _) = is_reserved_inner(&r_path, &root_path)?;
        if is_res_r {
            continue;
        }
        let rel = rest
            .get("rel_path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let title = rest
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let prep: Result<(), String> = (|| {
            let r_bytes = read_bytes(&r_path)?;
            let r_sha = sha256_bytes(&r_bytes);
            let r_content = std::str::from_utf8(&r_bytes)
                .map(|s| s.to_string())
                .map_err(|e| format!("UnicodeDecodeError: {e}"))?;
            let mut rest_warnings: Vec<String> = Vec::new();
            let (mut new_content, count) = replace_restatements_with_link_inner(
                &r_content,
                std::slice::from_ref(&clean_stale),
                &auth_title,
                &mut rest_warnings,
            )?;
            for rw in &rest_warnings {
                push_arr(&mut results, "warnings", json!(format!("{rel}: {rw}")));
            }
            if count > 0 && new_content != r_content {
                new_content = update_frontmatter_date(Value::String(new_content), None)?;
                let diff_text = build_unified_diff(&rel, &r_content, &new_content);
                planned_writes.push(Planned {
                    path: r_path.clone(),
                    rel_path: rel.clone(),
                    expected_sha256: r_sha,
                    new_content,
                });
                push_arr(
                    &mut results,
                    "diffs",
                    json!({"rel_path": rel, "diff": diff_text}),
                );
                push_arr(
                    &mut results,
                    "restatements_refactored",
                    json!({
                        "rel_path": rel,
                        "title": title,
                        "replacements": count,
                        "status": if effective_dry_run { "planned" } else { "refactored_to_wikilink" },
                    }),
                );
            }
            Ok(())
        })();
        if let Err(e) = prep {
            push_arr(
                &mut results,
                "errors",
                json!(format!(
                    "Failed to prepare restatement {}: {e}",
                    r_path.to_string_lossy()
                )),
            );
            return Ok(Value::Object(results));
        }
    }

    let log_file = root_path.join("log.md");
    if !planned_writes.is_empty()
        && path_exists(&log_file)
        && !has_symlink_component(&log_file, &root_path)
    {
        let log_prep: Result<(), String> = (|| {
            let log_bytes = read_bytes(&log_file)?;
            let log_sha = sha256_bytes(&log_bytes);
            let cur_log = std::str::from_utf8(&log_bytes)
                .map(|s| s.to_string())
                .map_err(|e| format!("UnicodeDecodeError: {e}"))?;
            let today = today_utc();
            let mut log_entry: Vec<String> = vec![
                format!("\n## [{today}] correct | {auth_title}"),
                format!("- **Fact**: {fact_str}"),
                format!("- **Authoritative**: `[[{auth_rel}]]` (updated)"),
            ];
            let rest_refactored = results
                .get("restatements_refactored")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if !rest_refactored.is_empty() {
                log_entry.push("- **Refactored Restatements**:".to_string());
                for rf in &rest_refactored {
                    let rrel = rf.get("rel_path").and_then(Value::as_str).unwrap_or("");
                    let cnt = rf.get("replacements").and_then(Value::as_i64).unwrap_or(0);
                    log_entry.push(format!("  - `[[{rrel}]]` ({cnt} occurrence(s) linked)"));
                }
            }
            let hist_preserved = results
                .get("historical_preserved")
                .and_then(Value::as_array)
                .map(|a| a.len())
                .unwrap_or(0);
            if hist_preserved > 0 {
                log_entry.push(format!(
                    "- **Preserved Historical Records**: {hist_preserved} notes preserved"
                ));
            }
            log_entry.push(String::new());

            let joined = log_entry.join("\n");
            let new_log = if let Some(first_idx) = cur_log.find("## [") {
                format!(
                    "{}{}\n{}",
                    &cur_log[..first_idx],
                    joined.trim_start_matches('\n'),
                    &cur_log[first_idx..]
                )
            } else {
                format!("{cur_log}\n{joined}")
            };
            planned_writes.push(Planned {
                path: log_file.clone(),
                rel_path: "log.md".to_string(),
                expected_sha256: log_sha,
                new_content: new_log,
            });
            Ok(())
        })();
        if let Err(e) = log_prep {
            push_arr(
                &mut results,
                "errors",
                json!(format!("Failed to prepare log.md update: {e}")),
            );
            return Ok(Value::Object(results));
        }
    }

    if effective_dry_run {
        return Ok(Value::Object(results));
    }

    for item in &planned_writes {
        if is_symlink(&item.path) {
            push_arr(
                &mut results,
                "errors",
                json!(format!("Refusing to write symlink: {}", item.rel_path)),
            );
            return Ok(Value::Object(results));
        }
        let cur_sha = match read_bytes(&item.path) {
            Ok(bytes) => sha256_bytes(&bytes),
            Err(e) if e.starts_with("FileNotFoundError") => {
                results.insert("cas_conflict".to_string(), json!(true));
                push_arr(&mut results, "cas_conflicts", json!(item.rel_path));
                push_arr(
                    &mut results,
                    "errors",
                    json!(format!(
                        "CAS conflict on '{}': file no longer exists.",
                        item.rel_path
                    )),
                );
                continue;
            }
            Err(e) => {
                push_arr(
                    &mut results,
                    "errors",
                    json!(format!(
                        "Failed pre-write verification on {}: {e}",
                        item.rel_path
                    )),
                );
                continue;
            }
        };
        if cur_sha != item.expected_sha256 {
            results.insert("cas_conflict".to_string(), json!(true));
            push_arr(&mut results, "cas_conflicts", json!(item.rel_path));
            push_arr(
                &mut results,
                "errors",
                json!(format!(
                    "CAS conflict on '{}': file modified concurrently since read.",
                    item.rel_path
                )),
            );
        }
    }

    let existing_errors = errors_of(&results);
    let cas_conflict = results
        .get("cas_conflict")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !existing_errors.is_empty() || cas_conflict {
        return Ok(Value::Object(results));
    }

    for item in &planned_writes {
        match atomic_write_text(&item.path, &item.new_content, Some(&item.expected_sha256)) {
            Ok(()) => {}
            Err(AtomicError::Cas(msg)) => {
                results.insert("cas_conflict".to_string(), json!(true));
                push_arr(&mut results, "cas_conflicts", json!(item.rel_path));
                push_arr(&mut results, "errors", json!(msg));
                return Ok(Value::Object(results));
            }
            Err(AtomicError::Other(msg)) => {
                push_arr(
                    &mut results,
                    "errors",
                    json!(format!("Failed atomic write on {}: {msg}", item.rel_path)),
                );
                return Ok(Value::Object(results));
            }
        }
    }

    results.insert("applied".to_string(), json!(true));
    Ok(Value::Object(results))
}

fn trim_end(s: &str) -> &str {
    s.trim_end()
}

fn find_candidate_notes_inner(root: &Path, terms: &[String]) -> Result<Vec<Value>, String> {
    let mut excluded: HashSet<String> = RESERVED_DIRS.iter().map(|s| s.to_string()).collect();
    let mut matched: Vec<Value> = Vec::new();
    for full_path in walk_markdown(root, &excluded, true) {
        let (is_reserved, _) = is_reserved_inner(&full_path, root)?;
        if is_reserved {
            continue;
        }
        let text = match read_text_ignore(&full_path) {
            Ok(t) => t,
            Err(_) => continue,
        };
        for term in terms {
            if term.is_empty() {
                continue;
            }
            let re = rxi(&re_escape(term))?;
            if re.is_match(&text).unwrap_or(false) {
                matched.push(path_marker(&full_path));
                break;
            }
        }
    }
    excluded.clear();
    Ok(matched)
}

fn replace_restatements_with_link_inner(
    content: &str,
    stale_patterns: &[String],
    authoritative_title: &str,
    warnings_out: &mut Vec<String>,
) -> Result<(String, i64), String> {
    let mut valid_patterns: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for p in stale_patterns {
        let stripped = trim(p).to_string();
        if !p.is_empty() && !stripped.is_empty() && seen.insert(stripped.clone()) {
            valid_patterns.push(stripped);
        }
    }
    valid_patterns.sort_by_key(|p| std::cmp::Reverse(char_count(p)));
    if valid_patterns.is_empty() {
        return Ok((content.to_string(), 0));
    }
    let (fm_prefix, _fm_yaml, body) = split_frontmatter(content)?;
    let mut local_warnings: Vec<String> = Vec::new();
    let (masked_body, masker) = mask_body_protected_spans(&body, &mut local_warnings)?;
    if !local_warnings.is_empty() {
        warnings_out.extend(local_warnings.clone());
        return Ok((content.to_string(), 0));
    }
    let link_target = format!("[[{authoritative_title}]]");
    let combined = valid_patterns
        .iter()
        .map(|p| build_boundary_pattern(p))
        .collect::<Vec<_>>()
        .join("|");
    let regex = rxi(&combined)?;
    let mut replacements_made: i64 = 0;
    let new_masked_body = regex
        .replace_all(&masked_body, |_: &Captures<'_, str>| {
            replacements_made += 1;
            link_target.clone()
        })
        .into_owned();
    if replacements_made == 0 {
        return Ok((content.to_string(), 0));
    }
    let new_body = masker.restore(&new_masked_body)?;
    Ok((format!("{fm_prefix}{new_body}"), replacements_made))
}

// Keep py_lstrip referenced for parity helpers.
#[allow(dead_code)]
fn _unused_trim_start(s: &str) -> &str {
    py_lstrip(s)
}
