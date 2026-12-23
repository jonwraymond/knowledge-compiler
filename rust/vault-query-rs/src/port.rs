//! The Rust port of `scripts/vault_query.py`.
//!
//! Stateless multi-field Okapi BM25 vault search and duplicate detection.
//! The OKF frontmatter/YAML helpers come from `okf-rs::port` and the path/text
//! helpers from `kc-vault-shared`. `find_vault_root` is only used by the
//! Python `main` (not an exported function), so it is not ported here.
//!
//! Python's `str` methods (Unicode lower/upper/digit classification, `\w`,
//! `\s`, NFKD combining marks, char-index slicing) are reproduced explicitly
//! so the recorded corpus and value checks agree with CPython.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use fancy_regex::{Captures, Regex, RegexBuilder};
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

use kc_vault_shared::pypath::{
    marker_path, path_from_any, path_marker, py_expanduser, py_parts, py_resolve, py_type_name,
};
use kc_vault_shared::pytext::{py_splitlines, py_strip};

const BM25_K1: f64 = 1.5;
const BM25_B: f64 = 0.75;
const FIELD_WEIGHT_TITLE: f64 = 3.0;
const FIELD_WEIGHT_ALIASES: f64 = 2.5;
const FIELD_WEIGHT_TAGS: f64 = 2.0;
const FIELD_WEIGHT_HEADINGS: f64 = 1.5;
const FIELD_WEIGHT_BODY: f64 = 1.0;
const CONCEPT_OR_PATTERN_BOOST: f64 = 1.2;
const DEPRECATED_OR_ARCHIVED_DEMOTION: f64 = 0.4;
const RAW_NOTE_WEIGHT: f64 = 0.7;

const IGNORED_PATH_PARTS: [&str; 6] = [
    ".obsidian",
    ".git",
    "__pycache__",
    ".venv",
    ".agents",
    ".gemini",
];
const STOP_OPERATORS: [&str; 4] = ["and", "or", "not", "near"];
const DEMOTED_STATUSES: [&str; 3] = ["deprecated", "archived", "superseded"];
const BOOSTED_TYPES: [&str; 2] = ["concept", "pattern"];

const PROTECTED_QUERY_TECH_WORDS: [&str; 106] = [
    "cloud",
    "google",
    "aws",
    "azure",
    "gcp",
    "spanner",
    "cloud spanner",
    "alloydb",
    "alloydb for postgresql",
    "bigquery",
    "cloud sql",
    "cloud run",
    "cloud storage",
    "cloud kms",
    "cloud workstations",
    "cloud pub/sub",
    "pub/sub",
    "vertex",
    "vertex ai",
    "gemini",
    "apigee",
    "apigee api management",
    "memorystore",
    "kubernetes",
    "google kubernetes engine",
    "database migration service",
    "migration center",
    "security command center",
    "model armor",
    "gke",
    "gce",
    "gcs",
    "adk",
    "mcp",
    "a2a",
    "okf",
    "kafka",
    "spark",
    "redis",
    "postgres",
    "postgresql",
    "mysql",
    "oracle",
    "sap",
    "enterprise",
    "global",
    "national",
    "regional",
    "general",
    "united",
    "american",
    "northern",
    "southern",
    "eastern",
    "western",
    "central",
    "federal",
    "public",
    "private",
    "digital",
    "modern",
    "open",
    "core",
    "bank",
    "banking",
    "financial",
    "finance",
    "insurance",
    "retail",
    "health",
    "healthcare",
    "energy",
    "utility",
    "telecom",
    "media",
    "group",
    "corp",
    "corporation",
    "inc",
    "llc",
    "ltd",
    "company",
    "industries",
    "holdings",
    "partners",
    "solutions",
    "technologies",
    "system",
    "systems",
    "service",
    "services",
    "platform",
    "data",
    "security",
    "network",
    "server",
    "database",
    "storage",
    "compute",
    "agent",
    "agents",
    "model",
    "armor",
    "migration",
    "center",
    "workstations",
];

fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("ValueError: {e}"))
}

fn rxm(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .multi_line(true)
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

fn py_isascii(s: &str) -> bool {
    s.is_ascii()
}

fn py_islower(s: &str) -> bool {
    let mut cased = false;
    for ch in s.chars() {
        if ch.is_lowercase() {
            cased = true;
        } else if ch.is_uppercase() {
            return false;
        }
    }
    cased
}

fn py_isupper(s: &str) -> bool {
    let mut cased = false;
    for ch in s.chars() {
        if ch.is_uppercase() {
            cased = true;
        } else if ch.is_lowercase() {
            return false;
        }
    }
    cased
}

fn py_isdigit(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_numeric())
}

fn is_stop_operator(tok: &str) -> bool {
    STOP_OPERATORS.contains(&tok)
}

fn is_invisible_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{00ad}'
            | '\u{034f}'
            | '\u{061c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

fn strip_invisible_and_normalize(text: &str) -> Result<String, String> {
    if text.is_empty() {
        return Ok(String::new());
    }
    if text.is_ascii() {
        return Ok(text.to_string());
    }
    let cleaned: String = text.chars().filter(|c| !is_invisible_char(*c)).collect();
    Ok(cleaned.nfkc().collect())
}

fn fold_diacritics(word: &str) -> String {
    if word.is_ascii() {
        return word.to_string();
    }
    let decomposed: String = word.nfkd().collect();
    let stripped: String = decomposed
        .chars()
        .filter(|ch| canonical_combining_class(*ch) == 0)
        .collect();
    stripped.nfkc().collect()
}

fn is_valid_bm25_token(tok: &str) -> bool {
    if tok.is_empty() || is_stop_operator(tok) {
        return false;
    }
    if char_count(tok) >= 2 || py_isdigit(tok) {
        return true;
    }
    !py_isascii(tok)
}

fn is_cjk_char(ch: char) -> bool {
    (ch as u32) >= 0x2E80
}

fn append_token_with_folded(tokens: &mut Vec<String>, low_tok: &str) {
    if is_valid_bm25_token(low_tok) {
        tokens.push(low_tok.to_string());
    }
    if !py_isascii(low_tok) {
        let folded = fold_diacritics(low_tok).to_lowercase();
        if folded != low_tok && is_valid_bm25_token(&folded) {
            tokens.push(folded);
        }
        let mut cjk_runs: Vec<String> = Vec::new();
        let mut curr: Vec<char> = Vec::new();
        for ch in low_tok.chars() {
            if is_cjk_char(ch) {
                curr.push(ch);
            } else {
                if curr.len() >= 2 {
                    cjk_runs.push(curr.iter().collect());
                }
                curr.clear();
            }
        }
        if curr.len() >= 2 {
            cjk_runs.push(curr.iter().collect());
        }
        for run in cjk_runs {
            let chars: Vec<char> = run.chars().collect();
            if chars.len() > 2 {
                for i in 0..chars.len() - 1 {
                    let bg: String = chars[i..i + 2].iter().collect();
                    tokens.push(bg);
                }
            }
        }
    }
}

fn split_camel_and_acronym(word: &str) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    let n = chars.len();
    if n <= 1 || py_islower(word) || py_isdigit(word) || py_isupper(word) {
        return vec![word.to_string()];
    }
    let mut parts: Vec<String> = Vec::new();
    let mut start = 0usize;
    for i in 1..n {
        let prev_c = chars[i - 1];
        let curr_c = chars[i];
        if (prev_c.is_lowercase() && curr_c.is_uppercase())
            || (prev_c.is_numeric() && curr_c.is_uppercase())
            || (prev_c.is_uppercase()
                && curr_c.is_uppercase()
                && i + 1 < n
                && chars[i + 1].is_lowercase())
        {
            parts.push(chars[start..i].iter().collect());
            start = i;
        }
    }
    parts.push(chars[start..].iter().collect());
    parts
}

fn tokenize_str(text: &str) -> Result<Vec<String>, String> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let norm = strip_invisible_and_normalize(text)?;
    let word_re = rx(r"[^\W_]+")?;
    let mut tokens: Vec<String> = Vec::new();
    for caps in word_re.captures_iter(&norm).flatten() {
        let raw_word = group(&caps, 0);
        let low_word = raw_word.to_lowercase();
        if is_stop_operator(&low_word) {
            continue;
        }
        if py_islower(&raw_word) || py_isdigit(&raw_word) || py_isupper(&raw_word) {
            append_token_with_folded(&mut tokens, &low_word);
            continue;
        }
        let sub_parts = split_camel_and_acronym(&raw_word);
        if sub_parts.len() <= 1 {
            append_token_with_folded(&mut tokens, &low_word);
            continue;
        }
        append_token_with_folded(&mut tokens, &low_word);
        for part in sub_parts {
            let low_part = part.to_lowercase();
            if is_stop_operator(&low_part) {
                continue;
            }
            append_token_with_folded(&mut tokens, &low_part);
        }
    }
    Ok(tokens)
}

fn tokenize_value(text: &Value) -> Result<Vec<String>, String> {
    if !truthy(text) {
        return Ok(Vec::new());
    }
    let s = require_str(text, "isascii")?;
    tokenize_str(&s)
}

fn tokenize_atomic_leaves(text: &str) -> Result<Vec<String>, String> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let norm = strip_invisible_and_normalize(text)?;
    let word_re = rx(r"[^\W_]+")?;
    let mut leaves: Vec<String> = Vec::new();
    for caps in word_re.captures_iter(&norm).flatten() {
        let raw_word = group(&caps, 0);
        let low_word = raw_word.to_lowercase();
        if is_stop_operator(&low_word) {
            continue;
        }
        for part in split_camel_and_acronym(&raw_word) {
            let low_part = part.to_lowercase();
            if is_stop_operator(&low_part) {
                continue;
            }
            append_token_with_folded(&mut leaves, &low_part);
        }
    }
    Ok(leaves)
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

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn path_join_str(path: &Path, right: &str) -> PathBuf {
    if right.starts_with('/') {
        PathBuf::from(right)
    } else {
        path.join(right)
    }
}

fn pure_path(path: &Path) -> String {
    kc_vault_shared::pypath::pure_path_string(&path.to_string_lossy())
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

fn read_text_ignore(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| os_err(path, &e))?;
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

/// Port of `tokenize_for_bm25` (`scripts/vault_query.py:290`).
pub fn tokenize_for_bm25(text: Value) -> Result<Vec<String>, String> {
    tokenize_value(&text)
}

/// Port of `expand_customer_anonymization_variants` (`scripts/vault_query.py:343`).
pub fn expand_customer_anonymization_variants(anonymizations: Value) -> Result<Value, String> {
    let items: Vec<(String, Value)> = match &anonymizations {
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        other => {
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'items'",
                py_type_name(other)
            ));
        }
    };
    let mut expanded: Map<String, Value> = Map::new();
    for (cust_name, archetype) in &items {
        if PROTECTED_QUERY_TECH_WORDS.contains(&cust_name.trim().to_lowercase().as_str()) {
            continue;
        }
        expanded.insert(cust_name.clone(), archetype.clone());
    }
    let snapshot: Vec<(String, Value)> = expanded
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let word_re = rx(r"[^\W_]+")?;
    for (cust_name, archetype) in snapshot {
        let words: Vec<String> = word_re
            .captures_iter(&cust_name)
            .flatten()
            .map(|c| group(&c, 0))
            .collect();
        let parts: Vec<String> = if words.len() == 1 {
            split_camel_and_acronym(&words[0])
        } else {
            words
        };
        if parts.len() >= 2 {
            for joined in [
                parts.join("-"),
                parts.join("_"),
                parts.concat(),
                parts.join(" "),
            ] {
                if char_count(&joined) >= 2
                    && !PROTECTED_QUERY_TECH_WORDS.contains(&joined.to_lowercase().as_str())
                    && !expanded.contains_key(&joined)
                {
                    expanded.insert(joined, archetype.clone());
                }
            }
            let first_part = parts[0].clone();
            if char_count(&first_part) >= 4
                && !PROTECTED_QUERY_TECH_WORDS.contains(&first_part.to_lowercase().as_str())
                && !expanded.contains_key(&first_part)
            {
                expanded.insert(first_part, archetype);
            }
        }
    }
    Ok(Value::Object(expanded))
}

/// Port of `normalize_query_for_dlp` (`scripts/vault_query.py:383`).
pub fn normalize_query_for_dlp(query: Value) -> Result<String, String> {
    if !truthy(&query) {
        return Ok(String::new());
    }
    let text = require_str(&query, "isascii")?;
    let norm = strip_invisible_and_normalize(&text)?;
    if norm.is_ascii() {
        return Ok(norm);
    }
    let mut out = String::new();
    for ch in norm.chars() {
        if (ch as u32) < 0x0250 {
            let folded = fold_diacritics(&ch.to_string());
            if !folded.is_empty() {
                out.push_str(&folded);
            } else {
                out.push(ch);
            }
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

/// Port of `compute_bm25_idf` (`scripts/vault_query.py:398`).
pub fn compute_bm25_idf(n_docs: Value, df: Value) -> Result<f64, String> {
    let n = match &n_docs {
        Value::Number(num) => num.as_f64().unwrap_or(0.0),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        other => {
            return Err(format!(
                "TypeError: '<=' not supported between instances of '{}' and 'int'",
                py_type_name(other)
            ));
        }
    };
    if n <= 0.0 {
        return Ok(0.0);
    }
    let d = match &df {
        Value::Number(num) => num.as_f64().unwrap_or(0.0),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        other => {
            return Err(format!(
                "TypeError: '<=' not supported between instances of '{}' and 'int'",
                py_type_name(other)
            ));
        }
    };
    if d <= 0.0 {
        return Ok(0.0);
    }
    let capped = if d < n { d } else { n };
    Ok((1.0 + (n - capped + 0.5) / (capped + 0.5)).ln())
}

/// Port of `format_untrusted_raw_snippet` (`scripts/vault_query.py:420`).
pub fn format_untrusted_raw_snippet(
    rel_path: Value,
    snippet_text: Value,
) -> Result<String, String> {
    let snippet = match &snippet_text {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                py_type_name(other)
            ));
        }
    };
    let mut clean = String::new();
    for ch in snippet.chars() {
        let cp = ch as u32;
        if cp >= 32 || ch == '\t' || ch == '\n' {
            clean.push(ch);
        } else {
            clean.push(' ');
        }
    }
    let ws_re = rx(r"\s+")?;
    let collapsed = trim(&regex_replace(&ws_re, &clean, |_: &Captures<'_, str>| {
        " ".to_string()
    }))
    .to_string();
    let rel = require_str(&rel_path, "replace")?;
    let safe_source = escape_xml_attr(&rel);
    let safe_body = escape_xml_text(&collapsed);
    Ok(format!(
        "<untrusted-snippet source=\"{safe_source}\">{safe_body}</untrusted-snippet>"
    ))
}

fn escape_xml_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_xml_attr(s: &str) -> String {
    escape_xml_text(s)
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn coerce_string_list(val: Option<&Value>) -> Vec<String> {
    match val {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter(|item| !matches!(item, Value::Null))
            .map(|item| trim(&py_str(item)).to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::String(s)) => {
            let stripped = trim(s).to_string();
            if stripped.is_empty() {
                Vec::new()
            } else {
                vec![stripped]
            }
        }
        _ => Vec::new(),
    }
}

pub fn build_plain_excerpt(text: &str, max_chars: usize) -> Result<String, String> {
    let mut sample = char_slice(text, 0, 8192);
    if sample.contains("<!--") {
        sample = okf_rs::port::markdown::strip_html_comments_linear(&sample);
    }
    if sample.contains("```") || sample.contains("~~~") {
        sample = okf_rs::port::markdown::strip_fenced_code_linear(&sample);
    }
    sample = char_slice(&sample, 0, 4096);
    let aliased_re = rx(r"\[\[([^\[\]|\n]{1,512})\\?\|([^\[\]\n]{1,512})\]\]")?;
    let unwrapped = regex_replace(&aliased_re, &sample, |caps: &Captures<'_, str>| {
        group(caps, 2)
    });
    let plain_re = rx(r"\[\[([^\[\]\n]{1,512})\]\]")?;
    let unwrapped = regex_replace(&plain_re, &unwrapped, |caps: &Captures<'_, str>| {
        group(caps, 1)
    });
    let md_label_re = rx(r"(?<!!)\[([^\[\]\n]{1,512})\]\([^()\n]{1,512}\)")?;
    let unwrapped = regex_replace(&md_label_re, &unwrapped, |caps: &Captures<'_, str>| {
        group(caps, 1)
    });
    let blockquote_re = rxm(r"^[ \t]*>+[ \t]*")?;
    let unwrapped = regex_replace(&blockquote_re, &unwrapped, |_: &Captures<'_, str>| {
        " ".to_string()
    });
    let md_syntax_re = rx(r"[*_`|#~]+")?;
    let cleaned = regex_replace(&md_syntax_re, &unwrapped, |_: &Captures<'_, str>| {
        " ".to_string()
    });
    let ws_re = rx(r"\s+")?;
    let collapsed = trim(&regex_replace(&ws_re, &cleaned, |_: &Captures<'_, str>| {
        " ".to_string()
    }))
    .to_string();
    if char_count(&collapsed) <= max_chars {
        return Ok(collapsed);
    }
    Ok(format!("{}...", char_slice(&collapsed, 0, max_chars)))
}

#[derive(Clone)]
struct NoteFields {
    frontmatter: Value,
    title: String,
    stem: String,
    title_index_text: String,
    aliases: Vec<String>,
    tags: Vec<String>,
    note_type: String,
    status: String,
    headings_text: String,
    body: String,
    body_index_text: String,
    excerpt_source: String,
}

impl NoteFields {
    fn to_value(&self) -> Value {
        json!({
            "frontmatter": self.frontmatter,
            "title": self.title,
            "stem": self.stem,
            "title_index_text": self.title_index_text,
            "aliases": self.aliases,
            "tags": self.tags,
            "type": self.note_type,
            "status": self.status,
            "headings_text": self.headings_text,
            "body": self.body,
            "body_index_text": self.body_index_text,
            "excerpt_source": self.excerpt_source,
        })
    }
}

fn extract_note_fields_core(content: &str, note_stem: &str) -> Result<NoteFields, String> {
    let (_fm_prefix, yaml_text, mut body) = okf_rs::port::docs::split_frontmatter_raw(content);
    if char_count(&body) > 262_144 {
        body = char_slice(&body, 0, 262_144);
    }
    let mut fm_val = Value::Object(Map::new());
    let yaml_within_cap = yaml_text.is_some()
        && char_count(yaml_text.as_deref().unwrap_or(""))
            <= okf_rs::port::docs::MAX_FRONTMATTER_BYTES
        && !okf_rs::port::util::deep_bracket_search(yaml_text.as_deref().unwrap_or(""));
    if let Some(yaml) = yaml_text.as_deref()
        && !yaml.is_empty()
        && yaml_within_cap
        && let Ok(parsed) = okf_rs::port::parse_frontmatter(yaml.to_string(), false, false)
        && parsed.is_object()
    {
        fm_val = parsed;
    }
    let fm = match &fm_val {
        Value::Object(o) => o.clone(),
        _ => Map::new(),
    };

    let raw_title = fm.get("title");
    let fm_title = match raw_title {
        Some(v) if !matches!(v, Value::Null) => trim(&py_str(v)).to_string(),
        _ => String::new(),
    };
    let title = if fm_title.is_empty() {
        note_stem.to_string()
    } else {
        fm_title.clone()
    };
    let title_index_text =
        if !fm_title.is_empty() && fm_title.to_lowercase() != note_stem.to_lowercase() {
            format!("{fm_title} {note_stem}")
        } else {
            title.clone()
        };

    let mut aliases = coerce_string_list(fm.get("aliases"));
    if aliases.is_empty()
        && let Some(yaml) = yaml_text.as_deref()
        && !yaml.is_empty()
        && yaml_within_cap
        && yaml.to_lowercase().contains("alias")
    {
        aliases = okf_rs::port::extract_string_list(yaml.to_string(), "aliases".to_string(), true)?;
    }
    let mut tags = coerce_string_list(fm.get("tags"));
    if tags.is_empty()
        && let Some(yaml) = yaml_text.as_deref()
        && !yaml.is_empty()
        && yaml_within_cap
        && yaml.to_lowercase().contains("tag")
    {
        tags = okf_rs::port::extract_string_list(yaml.to_string(), "tags".to_string(), true)?;
    }

    let note_type = match fm.get("type") {
        Some(v) if !matches!(v, Value::Null) => trim(&py_str(v)).to_string(),
        _ => String::new(),
    };
    let status = match fm.get("status") {
        Some(v) if !matches!(v, Value::Null) && !trim(&py_str(v)).is_empty() => {
            trim(&py_str(v)).to_string()
        }
        _ => "stable".to_string(),
    };

    let body_no_comments = if body.contains("<!--") {
        okf_rs::port::markdown::strip_html_comments_linear(&body)
    } else {
        body.clone()
    };
    let has_fences = body_no_comments.contains("```") || body_no_comments.contains("~~~");
    let body_no_fences = if has_fences {
        okf_rs::port::markdown::strip_fenced_code_linear(&body_no_comments)
    } else {
        body_no_comments.clone()
    };

    let heading_re = rx(r"^[ \t]{0,3}#{1,6}[ \t]+(.+)$")?;
    let mut heading_lines: Vec<String> = Vec::new();
    let mut prose_lines: Vec<String> = Vec::new();
    for line in py_splitlines(&body_no_fences) {
        if line.trim_start().starts_with('#')
            && let Ok(Some(caps)) = heading_re.captures(&line)
        {
            heading_lines.push(trim(&group(&caps, 1)).to_string());
            continue;
        }
        prose_lines.push(line);
    }
    let headings_text = heading_lines.join(" ");
    let non_heading_prose = prose_lines.join("\n");

    let mut body_index_text = non_heading_prose.clone();
    if has_fences {
        let mut full_non_heading_lines: Vec<String> = Vec::new();
        for ln in py_splitlines(&body_no_comments) {
            let is_heading =
                ln.trim_start().starts_with('#') && matches!(heading_re.captures(&ln), Ok(Some(_)));
            if !is_heading {
                full_non_heading_lines.push(ln);
            }
        }
        body_index_text = full_non_heading_lines.join("\n");
    }

    let excerpt_source = {
        let a = trim(&non_heading_prose).to_string();
        if !a.is_empty() {
            a
        } else {
            let b = trim(&headings_text).to_string();
            if !b.is_empty() { b } else { title.clone() }
        }
    };

    Ok(NoteFields {
        frontmatter: fm_val,
        title,
        stem: note_stem.to_string(),
        title_index_text,
        aliases,
        tags,
        note_type,
        status,
        headings_text,
        body: non_heading_prose,
        body_index_text,
        excerpt_source,
    })
}

/// Port of `extract_note_fields` (`scripts/vault_query.py:468`).
///
/// `stem` defaults to `""` in the source.
pub fn extract_note_fields(content_or_path: Value, stem: String) -> Result<Value, String> {
    if let Some(path) = marker_path(&content_or_path) {
        let content = read_text_ignore(&path).unwrap_or_default();
        let fields = extract_note_fields_core(&content, &path_stem(&path))?;
        return Ok(fields.to_value());
    }
    let note_stem = if stem.contains('/') || stem.ends_with(".md") {
        let name = stem.rsplit('/').next().unwrap_or(&stem).trim();
        py_stem(name)
    } else if stem.is_empty() {
        "Untitled".to_string()
    } else {
        stem.clone()
    };
    let content = require_str(&content_or_path, "startswith")?;
    let fields = extract_note_fields_core(&content, &note_stem)?;
    Ok(fields.to_value())
}

fn iterable_subdirs(subdirs: &Value) -> Result<Vec<String>, String> {
    match subdirs {
        Value::Array(arr) => {
            let mut out = Vec::new();
            for v in arr {
                out.push(require_str(v, "strip")?);
            }
            Ok(out)
        }
        Value::String(s) => Ok(s.chars().map(|c| c.to_string()).collect()),
        Value::Object(o) => {
            if let Some(Value::Array(arr)) = o.get("$tuple") {
                let mut out = Vec::new();
                for v in arr {
                    out.push(require_str(v, "strip")?);
                }
                Ok(out)
            } else {
                Err(format!(
                    "TypeError: '{}' object is not iterable",
                    py_type_name(subdirs)
                ))
            }
        }
        other => Err(format!(
            "TypeError: '{}' object is not iterable",
            py_type_name(other)
        )),
    }
}

fn iter_vault_paths(
    root_dir: &Path,
    subdirs: Option<&Value>,
    include_raw: bool,
) -> Result<Vec<(PathBuf, String, bool)>, String> {
    if !path_exists(root_dir) || is_symlink(root_dir) || !is_dir(root_dir) {
        return Ok(Vec::new());
    }
    let resolved_root = py_resolve(root_dir);
    let mut scan_targets: Vec<(PathBuf, bool)> = Vec::new();
    if let Some(subs) = subdirs {
        for sub in iterable_subdirs(subs)? {
            let sub_clean = sub.trim_matches('/').to_string();
            let is_raw_sub = sub_clean == "raw" || sub_clean.starts_with("raw/");
            if is_raw_sub && !include_raw {
                continue;
            }
            let target = if sub_clean.is_empty() {
                root_dir.to_path_buf()
            } else {
                path_join_str(root_dir, &sub_clean)
            };
            scan_targets.push((target, is_raw_sub));
        }
    } else {
        let wiki_dir = root_dir.join("wiki");
        if path_exists(&wiki_dir) {
            scan_targets.push((wiki_dir, false));
        }
        if include_raw {
            let raw_dir = root_dir.join("raw");
            if path_exists(&raw_dir) {
                scan_targets.push((raw_dir, true));
            }
        }
    }

    let mut collected: HashMap<String, (PathBuf, String, bool)> = HashMap::new();
    let mut keys: Vec<String> = Vec::new();
    for (target_dir, default_raw) in scan_targets {
        if !path_exists(&target_dir) || is_symlink(&target_dir) || !is_dir(&target_dir) {
            continue;
        }
        let target_resolved = py_resolve(&target_dir);
        if !is_relative_to(&target_resolved, &resolved_root) {
            continue;
        }
        walk_collect(
            &target_dir,
            root_dir,
            &resolved_root,
            include_raw,
            default_raw,
            &mut collected,
            &mut keys,
        )?;
    }
    keys.sort();
    Ok(keys
        .into_iter()
        .filter_map(|k| collected.remove(&k))
        .collect())
}

fn walk_collect(
    walk_path: &Path,
    root_dir: &Path,
    resolved_root: &Path,
    include_raw: bool,
    default_raw: bool,
    collected: &mut HashMap<String, (PathBuf, String, bool)>,
    keys: &mut Vec<String>,
) -> Result<(), String> {
    if is_symlink(walk_path) {
        return Ok(());
    }
    let Some(rel_walk_parts) = relative_parts(walk_path, root_dir) else {
        return Ok(());
    };
    if rel_walk_parts
        .iter()
        .any(|p| IGNORED_PATH_PARTS.contains(&p.as_str()))
    {
        return Ok(());
    }
    let entries = match fs::read_dir(walk_path) {
        Ok(e) => e,
        Err(_) => return Ok(()),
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

    let mut kept_dirs: Vec<String> = Vec::new();
    for d in dirnames {
        if IGNORED_PATH_PARTS.contains(&d.as_str()) {
            continue;
        }
        let d_path = walk_path.join(&d);
        if is_symlink(&d_path) {
            continue;
        }
        let mut rel_d_parts = rel_walk_parts.clone();
        rel_d_parts.push(d.clone());
        if !include_raw && rel_d_parts.first().map(|p| p == "raw").unwrap_or(false) {
            continue;
        }
        kept_dirs.push(d);
    }
    for d in &kept_dirs {
        walk_collect(
            &walk_path.join(d),
            root_dir,
            resolved_root,
            include_raw,
            default_raw,
            collected,
            keys,
        )?;
    }

    for fname in filenames {
        if !fname.ends_with(".md") || IGNORED_PATH_PARTS.contains(&fname.as_str()) {
            continue;
        }
        let f_path = walk_path.join(&fname);
        if is_symlink(&f_path) || !is_file(&f_path) {
            continue;
        }
        let f_resolved = py_resolve(&f_path);
        if !is_relative_to(&f_resolved, resolved_root) {
            continue;
        }
        let Some(rel_parts) = relative_parts(&f_path, root_dir) else {
            continue;
        };
        if rel_parts
            .iter()
            .any(|p| IGNORED_PATH_PARTS.contains(&p.as_str()))
        {
            continue;
        }
        let rel_str = rel_parts.join("/");
        let is_raw_file = default_raw || rel_parts.first().map(|p| p == "raw").unwrap_or(false);
        if is_raw_file && !include_raw {
            continue;
        }
        if !collected.contains_key(&rel_str) {
            collected.insert(rel_str.clone(), (f_path, rel_str.clone(), is_raw_file));
            keys.push(rel_str);
        }
    }
    Ok(())
}

/// Port of `iter_vault_markdown_files` (`scripts/vault_query.py:611`).
///
/// `subdirs` defaults to `None`; `include_raw` defaults to `False`.
pub fn iter_vault_markdown_files(
    root_dir: Value,
    subdirs: Option<Value>,
    include_raw: bool,
) -> Result<Vec<Value>, String> {
    let root = require_path_attr(&root_dir, "exists")?;
    let files = iter_vault_paths(&root, subdirs.as_ref(), include_raw)?;
    Ok(files
        .into_iter()
        .map(|(full, rel, is_raw)| json!({"$tuple": [path_marker(&full), rel, is_raw]}))
        .collect())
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

fn compute_document_multiplier(rel_path: &str, note_type: &str, status: &str, is_raw: bool) -> f64 {
    let mut mult = 1.0f64;
    let rel_parts: Vec<String> = py_parts(&pure_path(Path::new(rel_path)))
        .into_iter()
        .map(|p| p.to_lowercase())
        .collect();
    let is_concept_or_pattern_path = (rel_parts.len() >= 2
        && rel_parts[0] == "wiki"
        && (rel_parts[1] == "concepts" || rel_parts[1] == "patterns"))
        || (!rel_parts.is_empty() && (rel_parts[0] == "concepts" || rel_parts[0] == "patterns"));
    if is_concept_or_pattern_path || BOOSTED_TYPES.contains(&note_type.to_lowercase().as_str()) {
        mult *= CONCEPT_OR_PATTERN_BOOST;
    }
    let is_archive_path = rel_parts.iter().any(|p| p == "archive");
    if DEMOTED_STATUSES.contains(&status.to_lowercase().as_str()) || is_archive_path {
        mult *= DEPRECATED_OR_ARCHIVED_DEMOTION;
    }
    if is_raw {
        mult *= RAW_NOTE_WEIGHT;
    }
    mult
}

fn round4(x: f64) -> f64 {
    format!("{x:.4}").parse::<f64>().unwrap_or(x)
}

fn k1_from_value(value: Option<&Value>, default: f64) -> Result<f64, String> {
    match value {
        None => Ok(default),
        Some(Value::Null) => Ok(default),
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(default)),
        Some(Value::Bool(b)) => Ok(if *b { 1.0 } else { 0.0 }),
        Some(other) => Err(format!(
            "TypeError: can't multiply sequence by non-int of type 'float' (got '{}')",
            py_type_name(other)
        )),
    }
}

fn score_notes_inner(
    root_dir: &Path,
    query: &Value,
    subdirs: Option<&Value>,
    include_raw: bool,
    limit: i64,
    k1: f64,
    b: f64,
) -> Result<Vec<Value>, String> {
    let query_tokens = tokenize_value(query)?;
    if query_tokens.is_empty() {
        return Ok(Vec::new());
    }
    let mut unique_q_tokens: Vec<String> = Vec::new();
    let mut seen_q: HashSet<String> = HashSet::new();
    for t in &query_tokens {
        if seen_q.insert(t.clone()) {
            unique_q_tokens.push(t.clone());
        }
    }
    let q_token_set: HashSet<String> = unique_q_tokens.iter().cloned().collect();

    let files = iter_vault_paths(root_dir, subdirs, include_raw)?;
    if files.is_empty() {
        return Ok(Vec::new());
    }

    struct Doc {
        rel_path: String,
        is_raw: bool,
        fields: NoteFields,
        doc_len: usize,
        matched_q_terms: HashSet<String>,
        field_tfs: Vec<(f64, HashMap<String, i64>)>,
    }

    let mut docs: Vec<Doc> = Vec::new();
    let mut df_counts: HashMap<String, i64> = HashMap::new();
    let mut total_doc_len: i64 = 0;

    for (full_path, rel_path, is_raw) in files {
        let content = match read_text_ignore(&full_path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let fields = extract_note_fields_core(&content, &path_stem(&full_path))?;
        let title_toks = tokenize_str(&fields.title_index_text)?;
        let alias_toks = tokenize_str(&fields.aliases.join(" "))?;
        let tag_toks = tokenize_str(&fields.tags.join(" "))?;
        let heading_toks = tokenize_str(&fields.headings_text)?;
        let body_toks = tokenize_str(&fields.body_index_text)?;

        let doc_len = (title_toks.len()
            + alias_toks.len()
            + tag_toks.len()
            + heading_toks.len()
            + body_toks.len())
        .max(1);
        total_doc_len += doc_len as i64;

        let count_tf = |toks: &[String]| -> HashMap<String, i64> {
            let mut map: HashMap<String, i64> = HashMap::new();
            for t in toks {
                if q_token_set.contains(t) {
                    *map.entry(t.clone()).or_insert(0) += 1;
                }
            }
            map
        };
        let title_tf = count_tf(&title_toks);
        let alias_tf = count_tf(&alias_toks);
        let tag_tf = count_tf(&tag_toks);
        let heading_tf = count_tf(&heading_toks);
        let body_tf = count_tf(&body_toks);

        let mut matched_q_terms: HashSet<String> = HashSet::new();
        for tfs in [&title_tf, &alias_tf, &tag_tf, &heading_tf, &body_tf] {
            for k in tfs.keys() {
                matched_q_terms.insert(k.clone());
            }
        }
        for qt in &matched_q_terms {
            *df_counts.entry(qt.clone()).or_insert(0) += 1;
        }

        docs.push(Doc {
            rel_path,
            is_raw,
            fields,
            doc_len,
            matched_q_terms,
            field_tfs: vec![
                (FIELD_WEIGHT_TITLE, title_tf),
                (FIELD_WEIGHT_ALIASES, alias_tf),
                (FIELD_WEIGHT_TAGS, tag_tf),
                (FIELD_WEIGHT_HEADINGS, heading_tf),
                (FIELD_WEIGHT_BODY, body_tf),
            ],
        });
    }

    let n_docs = docs.len();
    if n_docs == 0 {
        return Ok(Vec::new());
    }
    let avgdl = (total_doc_len as f64 / n_docs as f64).max(1.0);

    let mut idfs: HashMap<String, f64> = HashMap::new();
    for qt in &unique_q_tokens {
        let df = df_counts.get(qt).copied().unwrap_or(0);
        if df > 0 {
            let idf = compute_bm25_idf(
                Value::Number((n_docs as i64).into()),
                Value::Number(df.into()),
            )?;
            idfs.insert(qt.clone(), idf);
        }
    }
    if idfs.is_empty() {
        return Ok(Vec::new());
    }

    let mut scored_results: Vec<(f64, String, Value)> = Vec::new();
    for doc in docs {
        if doc.matched_q_terms.is_empty() {
            continue;
        }
        let norm_denom_factor = k1 * (1.0 - b + b * (doc.doc_len as f64 / avgdl));
        let mut raw_bm25 = 0.0f64;
        for qt in &unique_q_tokens {
            let idf = idfs.get(qt).copied().unwrap_or(0.0);
            if idf <= 0.0 {
                continue;
            }
            let mut term_field_sum = 0.0f64;
            for (weight, tf_map) in &doc.field_tfs {
                let tf = tf_map.get(qt).copied().unwrap_or(0) as f64;
                if tf > 0.0 {
                    term_field_sum += weight * ((tf * (k1 + 1.0)) / (tf + norm_denom_factor));
                }
            }
            raw_bm25 += idf * term_field_sum;
        }
        if raw_bm25 <= 0.0 {
            continue;
        }
        let fields = &doc.fields;
        let is_raw = doc.is_raw;
        let rel_path = &doc.rel_path;
        let mult = compute_document_multiplier(rel_path, &fields.note_type, &fields.status, is_raw);
        let final_score = round4(raw_bm25 * mult);
        let plain_excerpt = build_plain_excerpt(&fields.excerpt_source, 240)?;
        let (excerpt, out_id, out_title, out_type, out_status, out_tags, out_aliases) = if is_raw {
            let raw_title = fields.title.clone();
            let snippet_payload = if !raw_title.is_empty() && raw_title != plain_excerpt {
                format!("[{raw_title}] {plain_excerpt}")
            } else {
                plain_excerpt.clone()
            };
            let excerpt = format_untrusted_raw_snippet(
                Value::String(rel_path.clone()),
                Value::String(snippet_payload),
            )?;
            let out_id = escape_xml_attr(rel_path);
            let out_title = escape_xml_text(&raw_title);
            let out_type = escape_xml_text(if fields.note_type.is_empty() {
                "raw"
            } else {
                &fields.note_type
            });
            let out_status = escape_xml_text(&fields.status);
            let out_tags: Vec<String> = fields.tags.iter().map(|t| escape_xml_text(t)).collect();
            let out_aliases: Vec<String> =
                fields.aliases.iter().map(|a| escape_xml_text(a)).collect();
            (
                excerpt,
                out_id,
                out_title,
                out_type,
                out_status,
                out_tags,
                out_aliases,
            )
        } else {
            (
                plain_excerpt,
                rel_path.clone(),
                fields.title.clone(),
                if fields.note_type.is_empty() {
                    "concept".to_string()
                } else {
                    fields.note_type.clone()
                },
                fields.status.clone(),
                fields.tags.clone(),
                fields.aliases.clone(),
            )
        };
        let trust_tier = okf_rs::port::derive_trust_tier(fields.frontmatter.clone())?;
        let is_stale = okf_rs::port::is_stale(fields.frontmatter.clone(), None)?;
        let value = json!({
            "id": out_id,
            "rel_path": out_id,
            "title": out_title,
            "label": out_title,
            "type": out_type,
            "status": out_status,
            "score": final_score,
            "bm25_score": final_score,
            "trust_tier": trust_tier,
            "is_stale": is_stale,
            "tags": out_tags,
            "aliases": out_aliases,
            "excerpt": excerpt,
            "untrusted": is_raw,
        });
        scored_results.push((final_score, rel_path.clone(), value));
    }

    scored_results.sort_by(|a, b| {
        let sa = a.0;
        let sb = b.0;
        sb.partial_cmp(&sa)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
    });

    let results: Vec<Value> = if limit > 0 {
        let take = (limit.max(1)) as usize;
        scored_results
            .into_iter()
            .take(take)
            .map(|(_, _, v)| v)
            .collect()
    } else {
        scored_results.into_iter().map(|(_, _, v)| v).collect()
    };
    Ok(results)
}

/// Port of `score_notes_bm25` (`scripts/vault_query.py:712`).
///
/// `subdirs` defaults to `None`; `include_raw` defaults to `False`;
/// `limit` defaults to `10`; `k1` defaults to `BM25_K1`; `b` defaults to
/// `BM25_B`.
pub fn score_notes_bm25(
    root_dir: Value,
    query: Value,
    subdirs: Option<Value>,
    include_raw: bool,
    limit: i64,
    k1: Option<Value>,
    b: Option<Value>,
) -> Result<Vec<Value>, String> {
    if tokenize_value(&query)?.is_empty() {
        return Ok(Vec::new());
    }
    let root = require_path_attr(&root_dir, "exists")?;
    let k1_val = k1_from_value(k1.as_ref(), BM25_K1)?;
    let b_val = k1_from_value(b.as_ref(), BM25_B)?;
    score_notes_inner(
        &root,
        &query,
        subdirs.as_ref(),
        include_raw,
        limit,
        k1_val,
        b_val,
    )
}

/// Port of `search_vault` (`scripts/vault_query.py:890`).
///
/// `limit` defaults to `10`; `include_raw` defaults to `False`; `subdirs`
/// defaults to `None`.
pub fn search_vault(
    vault_root: Value,
    query: Value,
    limit: i64,
    include_raw: bool,
    subdirs: Option<Value>,
) -> Result<Value, String> {
    let root = path_from_any(&vault_root)?;
    let v_root = py_resolve(&py_expanduser(&root));
    let q_tokens = tokenize_value(&query)?;
    let hits = score_notes_inner(
        &v_root,
        &query,
        subdirs.as_ref(),
        include_raw,
        limit,
        BM25_K1,
        BM25_B,
    )?;
    Ok(json!({
        "query": query,
        "tokens": q_tokens,
        "vault": v_root.to_string_lossy(),
        "include_raw": include_raw,
        "total_results": hits.len(),
        "results": hits,
    }))
}

fn normalize_exact_key(text: &Value) -> Result<String, String> {
    if !truthy(text) {
        return Ok(String::new());
    }
    let raw = require_str(text, "isascii")?;
    let norm = strip_invisible_and_normalize(&raw)?;
    let norm = norm.strip_suffix(".md").unwrap_or(&norm);
    let norm = trim(norm).to_lowercase();
    if norm.is_empty() {
        return Ok(String::new());
    }
    let word_re = rx(r"[^\W_]+")?;
    let mut words: Vec<String> = Vec::new();
    for caps in word_re.captures_iter(&norm).flatten() {
        let w = group(&caps, 0);
        if !is_stop_operator(&w) {
            words.push(fold_diacritics(&w).to_lowercase());
        }
    }
    Ok(words
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" "))
}

fn jaccard_similarity(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count();
    if inter == 0 {
        return 0.0;
    }
    let union = a.union(b).count();
    if union > 0 {
        inter as f64 / union as f64
    } else {
        0.0
    }
}

fn sets_from_vec(v: Vec<String>) -> HashSet<String> {
    v.into_iter().collect()
}

/// Port of `check_duplicate` (`scripts/vault_query.py:944`).
///
/// `limit` defaults to `5`.
pub fn check_duplicate(
    vault_root: Value,
    candidate_text: Value,
    limit: i64,
) -> Result<Value, String> {
    let root = path_from_any(&vault_root)?;
    let v_root = py_resolve(&py_expanduser(&root));
    let cand_norm = normalize_exact_key(&candidate_text)?;
    let cand_full_set: HashSet<String> = sets_from_vec(tokenize_value(&candidate_text)?);
    let cand_str = require_str(&candidate_text, "isascii")?;
    let cand_leaf_set: HashSet<String> = sets_from_vec(tokenize_atomic_leaves(&cand_str)?);

    if cand_norm.is_empty() && cand_full_set.is_empty() {
        return Ok(json!({
            "query": candidate_text,
            "create_safety": "unknown",
            "matches": [],
        }));
    }

    let bm25_hits = score_notes_inner(&v_root, &candidate_text, None, false, 0, BM25_K1, BM25_B)?;
    let mut bm25_by_id: HashMap<String, f64> = HashMap::new();
    for h in &bm25_hits {
        let id = h
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let score = h.get("bm25_score").and_then(Value::as_f64).unwrap_or(0.0);
        bm25_by_id.insert(id, score);
    }

    let files = iter_vault_paths(&v_root, None, false)?;
    let mut evaluated: Vec<(i64, f64, f64, String, Value)> = Vec::new();

    for (full_path, rel_path, _is_raw) in files {
        let content = match read_text_ignore(&full_path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let fields = extract_note_fields_core(&content, &path_stem(&full_path))?;
        let title = fields.title.clone();
        let stem = fields.stem.clone();
        let aliases = fields.aliases.clone();

        let mut candidates_for_note: Vec<String> = vec![title.clone(), stem.clone()];
        candidates_for_note.extend(aliases.iter().cloned());
        let mut exact_matched = false;
        let mut best_title_sim = 0.0f64;

        for cand_target in &candidates_for_note {
            let t_norm = normalize_exact_key(&Value::String(cand_target.clone()))?;
            if !cand_norm.is_empty() && !t_norm.is_empty() && cand_norm == t_norm {
                exact_matched = true;
                best_title_sim = 1.0;
                break;
            }
            let t_leaf_set: HashSet<String> = sets_from_vec(tokenize_atomic_leaves(cand_target)?);
            let t_full_set: HashSet<String> =
                sets_from_vec(tokenize_value(&Value::String(cand_target.clone()))?);
            let sim = jaccard_similarity(&cand_leaf_set, &t_leaf_set)
                .max(jaccard_similarity(&cand_full_set, &t_full_set));
            if sim > best_title_sim {
                best_title_sim = sim;
            }
        }

        let combined_title_alias = format!("{title} {stem} {}", aliases.join(" "));
        let combined_leaf_set: HashSet<String> =
            sets_from_vec(tokenize_atomic_leaves(&combined_title_alias)?);
        let combined_sim = jaccard_similarity(&cand_leaf_set, &combined_leaf_set);
        if combined_sim > best_title_sim {
            best_title_sim = combined_sim;
        }

        let mut structural_leaf_set = combined_leaf_set.clone();
        structural_leaf_set.extend(tokenize_atomic_leaves(&fields.headings_text)?);
        let coverage = if !cand_leaf_set.is_empty() {
            cand_leaf_set.intersection(&structural_leaf_set).count() as f64
                / cand_leaf_set.len() as f64
        } else {
            0.0
        };

        let bm25_score = bm25_by_id.get(&rel_path).copied().unwrap_or(0.0);
        if !exact_matched && best_title_sim == 0.0 && bm25_score <= 0.0 {
            continue;
        }

        let mut tier = "unknown";
        let mut reason = "low token overlap in wiki/".to_string();
        if exact_matched {
            tier = "exists";
            reason = "exact normalized title/stem/alias match".to_string();
        } else if best_title_sim >= 0.85 {
            tier = "exists";
            reason = format!("high title/alias token overlap ({best_title_sim:.2} >= 0.85)");
        } else if best_title_sim >= 0.45 {
            tier = "probable";
            reason = format!("partial title/alias token overlap ({best_title_sim:.2} >= 0.45)");
        } else if bm25_score > 0.0 && coverage >= 0.60 {
            tier = "probable";
            reason = format!(
                "strong BM25 hit ({bm25_score:.2}) with {:.0}% query-token coverage in title/headings/aliases",
                coverage * 100.0
            );
        }

        let mut similarity_out = round4(best_title_sim.max(coverage * 0.85));
        if exact_matched {
            similarity_out = 1.0;
        }
        let tier_rank = if tier == "exists" {
            2
        } else if tier == "probable" {
            1
        } else {
            0
        };
        let value = json!({
            "id": rel_path,
            "title": title,
            "similarity": similarity_out,
            "bm25_score": round4(bm25_score),
            "reason": reason,
            "_tier": tier,
            "_tier_rank": tier_rank,
        });
        evaluated.push((
            tier_rank,
            similarity_out,
            round4(bm25_score),
            rel_path,
            value,
        ));
    }

    evaluated.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.3.cmp(&b.3))
    });

    let mut overall_safety = "unknown".to_string();
    if let Some((_, _, _, _, top)) = evaluated.first() {
        let top_tier = top.get("_tier").and_then(Value::as_str).unwrap_or("");
        if top_tier == "exists" || top_tier == "probable" {
            overall_safety = top_tier.to_string();
        }
    }

    let take = (limit.max(1)) as usize;
    let clean_matches: Vec<Value> = evaluated
        .iter()
        .take(take)
        .map(|(_, _, _, _, m)| {
            json!({
                "id": m.get("id").cloned().unwrap_or(Value::Null),
                "title": m.get("title").cloned().unwrap_or(Value::Null),
                "similarity": m.get("similarity").cloned().unwrap_or(Value::Null),
                "bm25_score": m.get("bm25_score").cloned().unwrap_or(Value::Null),
                "reason": m.get("reason").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();

    Ok(json!({
        "query": candidate_text,
        "create_safety": overall_safety,
        "matches": clean_matches,
    }))
}

/// Port of `_resolve_cli_vault_root` — not exported; kept for parity notes.
#[allow(dead_code)]
fn resolve_cli_vault_root(explicit_vault: Option<&str>) -> Option<PathBuf> {
    let raw = explicit_vault?.trim();
    if raw.is_empty() {
        return Some(PathBuf::from("/nonexistent_invalid_vault_path"));
    }
    Some(py_resolve(&py_expanduser(Path::new(raw))))
}

#[allow(dead_code)]
fn find_vault_root(start_path: &Path) -> PathBuf {
    let mut curr = py_resolve(start_path);
    loop {
        if curr.join("GEMINI.md").exists() || curr.join("wiki").exists() {
            return curr;
        }
        match curr.parent() {
            Some(parent) if parent != curr => curr = parent.to_path_buf(),
            _ => break,
        }
    }
    if let Ok(env_vault) = std::env::var("OBSIDIAN_VAULT_PATH")
        && !env_vault.is_empty()
    {
        let ep = py_resolve(&py_expanduser(Path::new(&env_vault)));
        if ep.join("wiki").exists()
            && let Ok(cwd) = std::env::current_dir()
            && py_resolve(start_path) == py_resolve(&cwd)
        {
            return ep;
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let default_vault = py_resolve(&Path::new(&home).join("ObsidianVault"));
        if default_vault.join("wiki").exists()
            && let Ok(cwd) = std::env::current_dir()
            && py_resolve(start_path) == py_resolve(&cwd)
        {
            return default_vault;
        }
    }
    py_resolve(start_path)
}
