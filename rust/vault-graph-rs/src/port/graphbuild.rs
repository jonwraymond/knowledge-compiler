//! Graph builder and HTML export from `scripts/vault_graph.py`.
//!
//! Ports `_flatten_fm_epistemic_items` (538), `_extract_fm_epistemic_targets`
//! (564), `_extract_masked_body_wikilinks` (624),
//! `_extract_masked_body_markdown_links` (651), `_is_starter_vault` (740),
//! `_tokenize_ace_key_terms` (752), `_link_remote_tier_hierarchy` (791),
//! `build_vault_graph` (872) and `export_graph_html` (8298).
//!
//! `build_vault_graph` links the gated `okf-rs` (OKF document/frontmatter
//! parsing), `federation-provider-rs` (shared-okf-patterns catalog) and
//! `sync-patterns-rs` (default customer archetypes) crates as plain rlibs.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use fancy_regex::Regex as FancyRegex;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{Map, Number, Value, json};

use super::fsops::{
    find_vault_root, path_marker, resolve_default_export_html_path, validate_export_output_path,
};
use super::graphmath::{
    classify_note, compute_pagerank, deterministic_initial_coords, discover_remote_tier_nodes,
    infer_epistemic_edge_type, py_lower, py_round, py_str, py_truthy, py_type_name, py_upper,
};
use super::markdown::{extract_clean_body_and_excerpt, mask_markdown_for_graph};
use super::pyjson::render_graph_html;
use super::pypath::{is_symlink, marker_path, pure_path_string, py_normpath, py_path_name};
use super::pytext::{byte_at_char, byte_to_char, is_py_space, py_strip, splitlines_keepends};

const IGNORED_VAULT_DIRS: [&str; 6] = [
    ".obsidian",
    ".git",
    "__pycache__",
    ".venv",
    ".agents",
    ".gemini",
];

const CATEGORY_META: [(&str, &str, &str, &str); 9] = [
    ("entity", "Entities (Services & Tech)", "#4285F4", "Entity"),
    ("concept", "Concepts (Architecture)", "#34A853", "Concept"),
    ("pattern", "Patterns (Heuristics)", "#FBBC04", "Pattern"),
    ("synthesis", "Synthesis (Analyses)", "#00ACC1", "Synthesis"),
    (
        "ce_pattern",
        "shared-okf-patterns (Sanitized Shared)",
        "#10B981",
        "shared-okf-patterns",
    ),
    (
        "remote_tier",
        "Remote Tier (OKF Bundles)",
        "#A142F4",
        "Remote Tier",
    ),
    ("source", "Sources (Ingested)", "#78909C", "Source"),
    ("anchor", "Vault Anchors & Indexes", "#EA4335", "Anchor"),
    ("raw", "Raw Documents (raw/)", "#5F6368", "Raw"),
];

const EPISTEMIC_EDGE_META: [(&str, &str, &str); 6] = [
    ("CORROBORATES", "CORROBORATES (Validated)", "#34A853"),
    ("COMPLEMENTS", "COMPLEMENTS (Paired)", "#4285F4"),
    ("EXTENDS", "EXTENDS (Specializes)", "#00ACC1"),
    ("CONTRADICTS", "CONTRADICTS (Trade-Off)", "#EA4335"),
    ("SUPERSEDES", "SUPERSEDES (Replaces)", "#FBBC04"),
    ("LINKS_TO", "LINKS_TO (Wikilink)", "#94a3b8"),
];

const EPISTEMIC_FM_KEYS: [&str; 10] = [
    "x-kc-corroborates",
    "x-kc-complements",
    "x-kc-extends",
    "x-kc-contradicts",
    "x-kc-supersedes",
    "corroborates",
    "complements",
    "extends",
    "contradicts",
    "supersedes",
];

/// Python's `\s` for `str` patterns, including U+001C..U+001F.
const PYS: &str = r"[\t\n\x0b\x0c\r \x{1c}-\x{1f}\x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]";

static WIKILINK_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\[\[([^\[\]\n]{1,512})\]\]").unwrap());
static MD_REL_LINK_RE: Lazy<FancyRegex> =
    Lazy::new(|| FancyRegex::new(r"(?<!!)\[[^\[\]\n]{1,256}\]\(([^()\n]{1,512})\)").unwrap());
static URI_SCHEME_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[a-zA-Z][a-zA-Z0-9+.-]*:").unwrap());
static BRACKET_EDGE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\[\[|\]\]$").unwrap());
static H1_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(&format!(r"(?m)^{PYS}*#{PYS}+(.+?){PYS}*$")).unwrap());
static H1_TRAIL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"{PYS}*#+{PYS}*$")).unwrap());
static ACE_TOKEN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[a-z0-9]{3,}").unwrap());

fn jf(x: f64) -> Value {
    match Number::from_f64(x) {
        Some(n) => Value::Number(n),
        None => Value::Null,
    }
}

/// Python `str.splitlines()` without line endings.
fn py_splitlines(s: &str) -> Vec<&str> {
    splitlines_keepends(s)
        .into_iter()
        .map(|line| {
            let mut body = line;
            if let Some(stripped) = body.strip_suffix("\r\n") {
                body = stripped;
            } else if let Some(ch) = body.chars().last()
                && matches!(
                    ch,
                    '\n' | '\x0b'
                        | '\x0c'
                        | '\r'
                        | '\x1c'
                        | '\x1d'
                        | '\x1e'
                        | '\u{85}'
                        | '\u{2028}'
                        | '\u{2029}'
                )
            {
                body = &body[..body.len() - ch.len_utf8()];
            }
            body
        })
        .collect()
}

/// Python `urllib.parse.unquote` (UTF-8, `errors="replace"`).
fn percent_unquote(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    let hex = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `re.split(r"\\?\|", s)[0].strip()`: text before the first `|` (dropping one
/// backslash that escapes it), stripped.
fn split_pipe_first(s: &str) -> String {
    let head = match s.find('|') {
        Some(idx) => {
            let before = &s[..idx];
            before.strip_suffix('\\').unwrap_or(before)
        }
        None => s,
    };
    py_strip(head).to_string()
}

/// `posixpath.dirname`.
fn posix_dirname(path: &str) -> String {
    let Some(i) = path.rfind('/') else {
        return String::new();
    };
    let head = &path[..=i];
    if head.chars().all(|c| c == '/') {
        return "/".to_string();
    }
    head.trim_end_matches('/').to_string()
}

/// `posixpath.join(a, b)` for a relative `b`.
fn posix_join(a: &str, b: &str) -> String {
    if b.starts_with('/') {
        return b.to_string();
    }
    if a.is_empty() || a.ends_with('/') {
        return format!("{a}{b}");
    }
    format!("{a}/{b}")
}

/// Python `str.title()`.
fn py_title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_cased = false;
    for ch in s.chars() {
        let cased = ch.is_lowercase() || ch.is_uppercase();
        if prev_cased {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else {
            for uc in ch.to_uppercase() {
                out.push(uc);
            }
        }
        prev_cased = cased;
    }
    out
}

/// Python `Path(name).stem`.
fn py_stem(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 && name[..i].chars().any(|c| c != '.') => name[..i].to_string(),
        _ => name.to_string(),
    }
}

/// `bytes.decode("utf-8", errors="ignore")`.
fn read_text_ignore(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let mut rest: &[u8] = &bytes;
    let mut out = String::new();
    loop {
        match std::str::from_utf8(rest) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                if let Ok(s) = std::str::from_utf8(&rest[..valid]) {
                    out.push_str(s);
                }
                let bad = e.error_len().unwrap_or(rest.len() - valid);
                if valid + bad >= rest.len() {
                    break;
                }
                rest = &rest[valid + bad..];
            }
        }
    }
    Ok(out)
}

fn value_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => py_str(other),
    }
}

fn fm_get<'a>(fm: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    fm.get(key)
}

fn truthy_or(fm: &Map<String, Value>, key: &str, fallback: &str) -> String {
    match fm_get(fm, key) {
        Some(v) if py_truthy(v) => py_str(v),
        _ => fallback.to_string(),
    }
}

fn updated_of(fm: &Map<String, Value>) -> String {
    if let Some(v) = fm_get(fm, "updated")
        && py_truthy(v)
    {
        return py_str(v);
    }
    if let Some(v) = fm_get(fm, "created")
        && py_truthy(v)
    {
        return py_str(v);
    }
    String::new()
}

fn string_list_field(fm: &Map<String, Value>, key: &str) -> Vec<String> {
    match fm_get(fm, key) {
        Some(Value::String(s)) => s
            .split(',')
            .map(|t| py_strip(t).to_string())
            .filter(|t| !t.is_empty())
            .collect(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|t| py_strip(&py_str(t)).to_string())
            .filter(|t| !t.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

fn flatten_fm_epistemic_items(raw_val: &Value) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(v: &Value, out: &mut Vec<String>, step: &mut usize) {
        if out.len() >= 4096 || *step >= 16384 {
            return;
        }
        *step += 1;
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(items) => {
                for child in items {
                    walk(child, out, step);
                    if out.len() >= 4096 || *step >= 16384 {
                        break;
                    }
                }
            }
            Value::Object(obj) if obj.len() == 1 => {
                if let Some(Value::Array(items)) = obj.get("$tuple").or_else(|| obj.get("$set")) {
                    for child in items {
                        walk(child, out, step);
                        if out.len() >= 4096 || *step >= 16384 {
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut step = 0usize;
    walk(raw_val, &mut out, &mut step);
    out
}

fn clean_target_start(raw: &str) -> String {
    let stripped = raw.trim();
    let no_brackets = BRACKET_EDGE_RE.replace_all(stripped, "");
    split_pipe_first(&no_brackets)
}

fn extract_fm_epistemic_targets(
    fm: &Map<String, Value>,
    yaml_text: Option<&str>,
    has_valid_fm: bool,
) -> Result<Vec<(String, String)>, String> {
    let mut outbound: Vec<(String, String)> = Vec::new();
    let mut seen_pairs: HashSet<(String, String)> = HashSet::new();
    let mut fm_lower: HashMap<String, Value> = HashMap::new();
    for (k, v) in fm {
        fm_lower.insert(py_lower(k), v.clone());
    }
    let yaml_lower = yaml_text.map(py_lower).unwrap_or_default();
    for ep_key in EPISTEMIC_FM_KEYS {
        let edge_type = py_upper(ep_key.strip_prefix("x-kc-").unwrap_or(ep_key));
        let mut items: Vec<String> = match fm_lower.get(ep_key) {
            Some(v) => flatten_fm_epistemic_items(v),
            None => Vec::new(),
        };
        if items.is_empty()
            && let Some(yt) = yaml_text
            && (!has_valid_fm || yaml_lower.contains(ep_key))
        {
            items = okf_rs::port::extract_string_list(yt.to_string(), ep_key.to_string(), true)?;
        }
        for item in items {
            let raw_str = py_strip(&item);
            if raw_str.is_empty() {
                continue;
            }
            let bracket_matches: Vec<String> = WIKILINK_RE
                .captures_iter(raw_str)
                .map(|c| c[1].to_string())
                .collect();
            let candidates: Vec<String> = if !bracket_matches.is_empty() {
                bracket_matches
            } else {
                let md_matches: Vec<String> = MD_REL_LINK_RE
                    .captures_iter(raw_str)
                    .filter_map(|c| c.ok())
                    .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
                    .collect();
                if md_matches.is_empty() {
                    vec![raw_str.to_string()]
                } else {
                    md_matches
                }
            };
            for cand in candidates {
                let mut clean_target = clean_target_start(&cand);
                if clean_target.is_empty() || clean_target.starts_with('#') {
                    continue;
                }
                if clean_target.starts_with('<')
                    && let Some(end) = clean_target.find('>')
                {
                    clean_target = py_strip(&clean_target[1..end]).to_string();
                }
                clean_target = clean_target
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .split('?')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if clean_target.is_empty()
                    || clean_target.starts_with("//")
                    || URI_SCHEME_RE.is_match(&clean_target)
                {
                    continue;
                }
                clean_target = percent_unquote(&clean_target)
                    .replace('\\', "/")
                    .trim_start_matches('/')
                    .to_string();
                if !clean_target.is_empty() {
                    let pair = (py_lower(&clean_target), edge_type.clone());
                    if !seen_pairs.contains(&pair) {
                        seen_pairs.insert(pair);
                        outbound.push((clean_target, edge_type.clone()));
                    }
                }
            }
        }
    }

    let sup_by = fm_lower.get("superseded_by");
    if let Some(Value::String(s)) = sup_by {
        let stripped = py_strip(s);
        if !stripped.is_empty() {
            let no_brackets = BRACKET_EDGE_RE.replace_all(stripped, "");
            let mut clean_sup = split_pipe_first(&no_brackets);
            clean_sup = clean_sup
                .split('#')
                .next()
                .unwrap_or("")
                .split('?')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !clean_sup.is_empty()
                && !URI_SCHEME_RE.is_match(&clean_sup)
                && !clean_sup.starts_with("//")
            {
                clean_sup = percent_unquote(&clean_sup)
                    .replace('\\', "/")
                    .trim_start_matches('/')
                    .to_string();
                if py_lower(&clean_sup).ends_with(".md") {
                    let len = clean_sup.len();
                    clean_sup.truncate(len - 3);
                }
                if !clean_sup.is_empty() {
                    let pair = (py_lower(&clean_sup), "SUPERSEDES".to_string());
                    if !seen_pairs.contains(&pair) {
                        seen_pairs.insert(pair);
                        outbound.push((clean_sup, "SUPERSEDES".to_string()));
                    }
                }
            }
        }
    }
    Ok(outbound)
}

fn extract_masked_body_wikilinks(masked_markdown: &str) -> Result<Vec<(String, String)>, String> {
    let mut outbound: Vec<(String, String)> = Vec::new();
    for line in py_splitlines(masked_markdown) {
        if !line.contains("[[") {
            continue;
        }
        let char_map = byte_to_char(line);
        for caps in WIKILINK_RE.captures_iter(line) {
            let full = caps.get(0).expect("group 0");
            let raw_link = py_strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
            let mut target = split_pipe_first(raw_link);
            if target.is_empty() || target.starts_with('#') {
                continue;
            }
            if target.contains('#') {
                target = target.split('#').next().unwrap_or("").trim().to_string();
            }
            if target.is_empty() {
                continue;
            }
            let start_char = char_map[full.start()];
            let from = start_char.saturating_sub(64);
            let prefix_win = &line[byte_at_char(line, from)..full.start()];
            let edge = infer_epistemic_edge_type(prefix_win.to_string(), None)?;
            outbound.push((target, edge));
        }
    }
    Ok(outbound)
}

fn extract_masked_body_markdown_links(
    masked_markdown: &str,
    current_rel_path: &str,
) -> Result<Vec<(String, String)>, String> {
    let mut outbound: Vec<(String, String)> = Vec::new();
    let cur_dir = posix_dirname(&current_rel_path.replace('\\', "/"));
    for line in py_splitlines(masked_markdown) {
        if !line.contains("](") {
            continue;
        }
        let char_map = byte_to_char(line);
        for caps in MD_REL_LINK_RE.captures_iter(line) {
            let Ok(caps) = caps else { continue };
            let Some(full) = caps.get(0) else { continue };
            let Some(group1) = caps.get(1) else { continue };
            let mut raw_href = py_strip(group1.as_str()).to_string();
            if raw_href.is_empty() {
                continue;
            }
            if raw_href.starts_with('<')
                && let Some(end) = raw_href.find('>')
            {
                raw_href = py_strip(&raw_href[1..end]).to_string();
            } else {
                raw_href = split_ws_first(&raw_href);
            }
            if raw_href.is_empty() || raw_href.starts_with('#') || URI_SCHEME_RE.is_match(&raw_href)
            {
                continue;
            }
            let href_no_frag = raw_href
                .split('#')
                .next()
                .unwrap_or("")
                .split('?')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if href_no_frag.is_empty() {
                continue;
            }
            let href_decoded = percent_unquote(&href_no_frag).replace('\\', "/");
            if !py_lower(&href_decoded).ends_with(".md") {
                continue;
            }
            let norm_target = if href_decoded.starts_with('/') {
                py_normpath(href_decoded.trim_start_matches('/'))
            } else {
                let joined = if cur_dir.is_empty() {
                    href_decoded
                } else {
                    posix_join(&cur_dir, &href_decoded)
                };
                py_normpath(&joined)
            };
            if norm_target.is_empty() || norm_target == "." || norm_target.starts_with("..") {
                continue;
            }
            let start_char = char_map[full.start()];
            let from = start_char.saturating_sub(64);
            let prefix_win = &line[byte_at_char(line, from)..full.start()];
            let edge = infer_epistemic_edge_type(prefix_win.to_string(), None)?;
            outbound.push((norm_target, edge));
        }
    }
    Ok(outbound)
}

fn split_ws_first(s: &str) -> String {
    s.split(is_py_space)
        .find(|part| !part.is_empty())
        .unwrap_or("")
        .to_string()
}

/// `Path(value)` requiring a real `pathlib.Path` (a `$path` marker): the source
/// calls methods on the argument without wrapping it in `Path(...)`.
fn path_object(value: &Value) -> Result<PathBuf, String> {
    if let Some(s) = marker_path(value) {
        return Ok(PathBuf::from(pure_path_string(s)));
    }
    Err(format!(
        "AttributeError: '{}' object has no attribute 'resolve'",
        py_type_name(value)
    ))
}

struct MdEntry {
    rel_path: String,
    base_name: String,
    full_path: PathBuf,
}

fn walk_vault(vault_root: &Path) -> Vec<MdEntry> {
    let mut entries: Vec<MdEntry> = Vec::new();
    fn visit(root_dir: &Path, _vault_root: &Path, rel_prefix: &str, entries: &mut Vec<MdEntry>) {
        if is_symlink(root_dir) {
            return;
        }
        // The source checks `any(part in _IGNORED_VAULT_DIRS for part in rel_root.parts)`.
        if rel_prefix
            .split('/')
            .any(|part| !part.is_empty() && IGNORED_VAULT_DIRS.contains(&part))
        {
            return;
        }
        let rd = match std::fs::read_dir(root_dir) {
            Ok(rd) => rd,
            Err(_) => return,
        };
        let mut dirs: Vec<String> = Vec::new();
        let mut files: Vec<String> = Vec::new();
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            let is_link = ft.is_symlink();
            let is_dir = if ft.is_dir() {
                true
            } else if is_link {
                std::fs::metadata(entry.path())
                    .map(|m| m.is_dir())
                    .unwrap_or(false)
            } else {
                false
            };
            if is_dir {
                if IGNORED_VAULT_DIRS.contains(&name.as_str()) || is_link {
                    continue;
                }
                dirs.push(name);
            } else {
                files.push(name);
            }
        }
        files.sort();
        // Sort directories too so traversal order is deterministic across filesystems.
        dirs.sort();
        for f in files {
            if !f.ends_with(".md") {
                continue;
            }
            let full_path = root_dir.join(&f);
            if is_symlink(&full_path) {
                continue;
            }
            let rel_path = if rel_prefix.is_empty() {
                f.clone()
            } else {
                format!("{rel_prefix}{f}")
            };
            entries.push(MdEntry {
                rel_path,
                base_name: py_stem(&f),
                full_path,
            });
        }
        for d in dirs {
            let child = root_dir.join(&d);
            let next_prefix = format!("{rel_prefix}{d}/");
            visit(&child, _vault_root, &next_prefix, entries);
        }
    }
    visit(vault_root, vault_root, "", &mut entries);
    entries
}

fn parse_simple_yaml(yaml_text: &str) -> Value {
    match okf_rs::port::parse_frontmatter(yaml_text.to_string(), false, true) {
        Ok(v) if v.is_object() => v,
        _ => json!({}),
    }
}

#[derive(Clone)]
struct RawNode {
    id: String,
    label: String,
    base_name: String,
    group: String,
    type_: String,
    status: String,
    updated: String,
    tags: Vec<String>,
    aliases: Vec<String>,
    excerpt: String,
    markdown: String,
    outbound_typed: Vec<(String, String)>,
    source_plane: String,
    can_promote_to_ace: bool,
    ce_rel_path: String,
    products: Vec<Value>,
    remote_published: bool,
    remote_concept_id: String,
    remote_concept_uid: String,
    remote_cohort: String,
    remote_revision: i64,
    remote_published_at: String,
    tier: Option<String>,
    author_id: String,
    drive_url: String,
}

fn canonical_products() -> Vec<Value> {
    let mut out: Vec<(&str, usize)> = sync_patterns_rs::port::DEFAULT_CUSTOMER_ANONYMIZATIONS
        .iter()
        .map(|(k, _)| (*k, k.chars().count()))
        .collect();
    out.sort_by_key(|(_, len)| std::cmp::Reverse(*len));
    out.into_iter()
        .map(|(k, _)| Value::String(k.to_string()))
        .collect()
}

fn tokenize_ace_key_terms(nd: &RawNode) -> HashSet<String> {
    let mut tokens: HashSet<String> = HashSet::new();
    for p in &nd.products {
        let clean_p = py_lower(py_strip(&py_str(p)));
        if !clean_p.is_empty() {
            tokens.insert(clean_p.clone());
            for m in ACE_TOKEN_RE.find_iter(&clean_p) {
                let part = m.as_str();
                if !matches!(part, "google" | "cloud" | "for" | "and" | "the") {
                    tokens.insert(part.to_string());
                }
            }
        }
    }
    for t in &nd.tags {
        let lower = py_lower(t);
        for m in ACE_TOKEN_RE.find_iter(&lower) {
            let part = m.as_str();
            if !matches!(
                part,
                "ace"
                    | "brain"
                    | "okf"
                    | "cohort"
                    | "live"
                    | "submission"
                    | "bootstrap"
                    | "drive"
                    | "author"
                    | "federated"
                    | "gcp"
                    | "cloud"
                    | "architecture"
                    | "architectures"
            ) {
                tokens.insert(part.to_string());
            }
        }
    }
    let lbl = py_lower(&nd.label);
    for m in ACE_TOKEN_RE.find_iter(&lbl) {
        let part = m.as_str();
        if !matches!(
            part,
            "ace" | "product" | "slice" | "cluster" | "google" | "cloud" | "the" | "and" | "for"
        ) {
            tokens.insert(part.to_string());
        }
    }
    tokens
}

fn link_remote_tier_hierarchy(raw_nodes: &mut [RawNode]) {
    let mut tiers: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, nd) in raw_nodes.iter().enumerate() {
        if nd.source_plane != "remote_tier" {
            continue;
        }
        let tier_raw = nd.tier.clone().unwrap_or_default();
        let tier = if tier_raw.is_empty() {
            "L0".to_string()
        } else {
            py_upper(&tier_raw)
        };
        let tier = if matches!(tier.as_str(), "L3" | "L2" | "L1" | "L0") {
            tier
        } else {
            "L0".to_string()
        };
        tiers.entry(tier).or_default().push(idx);
    }
    let l3 = tiers.get("L3").cloned().unwrap_or_default();
    let l2 = tiers.get("L2").cloned().unwrap_or_default();
    let l1 = tiers.get("L1").cloned().unwrap_or_default();
    let l0 = tiers.get("L0").cloned().unwrap_or_default();
    if l3.len() + l2.len() + l1.len() + l0.len() < 2 {
        return;
    }
    let toks: HashMap<usize, HashSet<String>> = raw_nodes
        .iter()
        .enumerate()
        .map(|(idx, nd)| (idx, tokenize_ace_key_terms(nd)))
        .collect();
    // L3 -> L2
    for &l3_idx in &l3 {
        let l3_toks = &toks[&l3_idx];
        let mut targets: Vec<String> = l2
            .iter()
            .filter(|&&l2_idx| !toks[&l2_idx].is_disjoint(l3_toks))
            .map(|&idx| raw_nodes[idx].id.clone())
            .collect();
        if targets.is_empty() {
            targets = l2.iter().map(|&idx| raw_nodes[idx].id.clone()).collect();
        }
        for tid in targets {
            raw_nodes[l3_idx]
                .outbound_typed
                .push((tid, "EXTENDS".to_string()));
        }
    }
    // L2 -> L1
    let mut l1_linked: HashSet<String> = HashSet::new();
    for &l2_idx in &l2 {
        for &l1_idx in &l1 {
            if !toks[&l2_idx].is_disjoint(&toks[&l1_idx]) {
                let l1_id = raw_nodes[l1_idx].id.clone();
                raw_nodes[l2_idx]
                    .outbound_typed
                    .push((l1_id.clone(), "COMPLEMENTS".to_string()));
                l1_linked.insert(l1_id);
            }
        }
    }
    if let Some(&default_l2) = l2.first() {
        for &l1_idx in &l1 {
            let l1_id = raw_nodes[l1_idx].id.clone();
            if !l1_linked.contains(&l1_id) {
                raw_nodes[default_l2]
                    .outbound_typed
                    .push((l1_id, "COMPLEMENTS".to_string()));
            }
        }
    } else if let Some(&default_l3) = l3.first() {
        for &l1_idx in &l1 {
            let l1_id = raw_nodes[l1_idx].id.clone();
            raw_nodes[default_l3]
                .outbound_typed
                .push((l1_id, "COMPLEMENTS".to_string()));
        }
    }
    // L0 -> up to 2 best-matching L1
    let fallback_hub: Option<String> = if let Some(&idx) = l2.first() {
        Some(raw_nodes[idx].id.clone())
    } else if let Some(&idx) = l1.first() {
        Some(raw_nodes[idx].id.clone())
    } else {
        l3.first().map(|&idx| raw_nodes[idx].id.clone())
    };
    for &l0_idx in &l0 {
        let l0_id = raw_nodes[l0_idx].id.clone();
        let l0_toks = &toks[&l0_idx];
        let mut scored_l1: Vec<(usize, String)> = l1
            .iter()
            .filter_map(|&idx| {
                let overlap = l0_toks.intersection(&toks[&idx]).count();
                (overlap > 0).then(|| (overlap, raw_nodes[idx].id.clone()))
            })
            .collect();
        scored_l1.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        if !scored_l1.is_empty() {
            for (_, hub_id) in scored_l1.into_iter().take(2) {
                raw_nodes[l0_idx]
                    .outbound_typed
                    .push((hub_id, "CORROBORATES".to_string()));
            }
            continue;
        }
        let mut scored_l2: Vec<(usize, String)> = l2
            .iter()
            .filter_map(|&idx| {
                let overlap = l0_toks.intersection(&toks[&idx]).count();
                (overlap > 0).then(|| (overlap, raw_nodes[idx].id.clone()))
            })
            .collect();
        scored_l2.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        if !scored_l2.is_empty() {
            for (_, hub_id) in scored_l2.into_iter().take(2) {
                raw_nodes[l0_idx]
                    .outbound_typed
                    .push((hub_id, "COMPLEMENTS".to_string()));
            }
            continue;
        }
        if let Some(hub) = &fallback_hub
            && hub != &l0_id
        {
            raw_nodes[l0_idx]
                .outbound_typed
                .push((hub.clone(), "COMPLEMENTS".to_string()));
        }
    }
}

fn is_starter_vault(nodes_list: &[Value]) -> bool {
    if nodes_list.is_empty() {
        return true;
    }
    let has_content_note = nodes_list.iter().any(|n| {
        let group = n.get("group").and_then(Value::as_str).unwrap_or("");
        let plane = n.get("sourcePlane").and_then(Value::as_str).unwrap_or("");
        matches!(
            group,
            "entity" | "concept" | "pattern" | "synthesis" | "source"
        ) || plane == "ce_patterns"
    });
    if has_content_note {
        return false;
    }
    let local_count = nodes_list
        .iter()
        .filter(|n| n.get("sourcePlane").and_then(Value::as_str) == Some("local_vault"))
        .count();
    local_count <= 6
}

fn category_lookup(grp: &str) -> (&'static str, &'static str, &'static str) {
    for (key, label, color, badge) in CATEGORY_META {
        if key == grp {
            return (label, color, badge);
        }
    }
    // CATEGORY_META["concept"]
    ("Concepts (Architecture)", "#34A853", "Concept")
}

/// Port of `build_vault_graph` (line 872).
pub fn build_vault_graph(
    vault_root_arg: Value,
    ce_patterns_root: Option<Value>,
    include_remote_tier: bool,
    has_sample_vault: bool,
    is_sample_mode: bool,
) -> Result<Value, String> {
    let should_include_remote = include_remote_tier;
    let vault_root_input = path_object(&vault_root_arg)?;
    let vault_root = find_vault_root(&vault_root_input);
    // `resolve_ce_patterns_root` accepts any object whose str() is non-empty
    // only to fail in `Path(explicit_path)` with pathlib's own TypeError.
    let ce_arg = match ce_patterns_root {
        Some(v) if !v.is_null() && !py_strip(&py_str(&v)).is_empty() => {
            if marker_path(&v).is_none() && !matches!(v, Value::String(_)) {
                return Err(format!(
                    "TypeError: argument should be a str or an os.PathLike object where __fspath__ returns a str, not '{}'",
                    py_type_name(&v)
                ));
            }
            Some(v)
        }
        _ => None,
    };
    let ce_root_marker = federation_provider_rs::port::resolve_ce_patterns_root(ce_arg)?;
    let ce_root = match marker_path(&ce_root_marker) {
        Some(s) => PathBuf::from(s),
        None => PathBuf::from(pure_path_string(&ce_root_marker.to_string())),
    };
    let all_md = walk_vault(&vault_root);

    // Lookup index for resolving wikilinks (shallower paths win collisions).
    let mut name_to_rel: HashMap<String, String> = HashMap::new();
    let set_alias = |map: &mut HashMap<String, String>, key: String, target: &str| {
        let replace = match map.get(&key) {
            None => true,
            Some(existing) => target.matches('/').count() < existing.matches('/').count(),
        };
        if replace {
            map.insert(key, target.to_string());
        }
    };
    for e in &all_md {
        set_alias(&mut name_to_rel, py_lower(&e.base_name), &e.rel_path);
        name_to_rel.insert(py_lower(&e.rel_path), e.rel_path.clone());
        if let Some(stem) = e.rel_path.strip_suffix(".md") {
            set_alias(&mut name_to_rel, py_lower(stem), &e.rel_path);
        }
        for prefix in ["wiki/", "raw/", "tables/"] {
            if let Some(sub) = e.rel_path.strip_prefix(prefix) {
                set_alias(&mut name_to_rel, py_lower(sub), &e.rel_path);
                if let Some(sub_stem) = sub.strip_suffix(".md") {
                    set_alias(&mut name_to_rel, py_lower(sub_stem), &e.rel_path);
                }
            }
        }
    }

    let mut raw_nodes: Vec<RawNode> = Vec::new();
    let mut raw_index: HashMap<String, usize> = HashMap::new();

    for e in &all_md {
        let content = read_text_ignore(&e.full_path).map_err(|err| format!("OSError: {err}"))?;
        let doc = okf_rs::port::parse_okf_document(content.clone(), false, true)?;
        let yaml_text = doc.get("yaml_text").and_then(|v| {
            if v.is_null() {
                None
            } else {
                v.as_str().map(str::to_string)
            }
        });
        let has_valid_fm = doc.get("has_frontmatter").map(py_truthy).unwrap_or(false);
        let mut fm: Map<String, Value> = Map::new();
        if let Some(Value::Object(frontmatter)) = doc.get("frontmatter")
            && !frontmatter.is_empty()
        {
            fm = frontmatter.clone();
        } else if let Some(yt) = &yaml_text {
            let parsed = parse_simple_yaml(yt);
            if let Value::Object(obj) = parsed {
                fm = obj;
            }
        }
        let raw_body = if yaml_text.is_some() {
            doc.get("body")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        } else {
            content.clone()
        };
        let cleaned = mask_markdown_for_graph(&raw_body, "\x00");

        let mut outbound_typed =
            extract_fm_epistemic_targets(&fm, yaml_text.as_deref(), has_valid_fm)?;
        outbound_typed.extend(extract_masked_body_wikilinks(&cleaned)?);
        outbound_typed.extend(extract_masked_body_markdown_links(&cleaned, &e.rel_path)?);

        let (body_md, excerpt) = extract_clean_body_and_excerpt(&content, 18000);
        let group = classify_note(e.rel_path.clone(), Some(Value::Object(fm.clone())))?;

        let tags = string_list_field(&fm, "tags");
        let aliases = string_list_field(&fm, "aliases");

        let mut title = match fm_get(&fm, "title") {
            Some(v) if py_truthy(v) => py_strip(&py_str(v)).to_string(),
            _ => String::new(),
        };
        if title.is_empty() && py_lower(&e.base_name) == "index" && e.rel_path.contains('/') {
            if let Some(caps) = H1_RE.captures(&raw_body) {
                let h1 = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                title = py_strip(&H1_TRAIL_RE.replace(h1, "")).to_string();
            }
            if title.is_empty() {
                let parent_raw = match e.rel_path.rsplit_once('/') {
                    Some((parent, _)) => parent.rsplit('/').next().unwrap_or(""),
                    None => "",
                };
                let parent_name = py_title(&parent_raw.replace(['-', '_'], " "));
                let parent_name = py_strip(&parent_name);
                title = if parent_name.is_empty() {
                    "Index".to_string()
                } else {
                    format!("{parent_name} Index")
                };
            }
        }
        if title.is_empty() {
            title = e.base_name.clone();
        }

        let node = RawNode {
            id: e.rel_path.clone(),
            label: title,
            base_name: e.base_name.clone(),
            group,
            type_: truthy_or(&fm, "type", ""),
            status: truthy_or(&fm, "status", "stable"),
            updated: updated_of(&fm),
            tags,
            aliases,
            excerpt,
            markdown: body_md,
            outbound_typed,
            source_plane: "local_vault".to_string(),
            can_promote_to_ace: false,
            ce_rel_path: String::new(),
            products: Vec::new(),
            remote_published: false,
            remote_concept_id: String::new(),
            remote_concept_uid: String::new(),
            remote_cohort: String::new(),
            remote_revision: 0,
            remote_published_at: String::new(),
            tier: None,
            author_id: String::new(),
            drive_url: String::new(),
        };
        // `str(fm.get("type") or group)` — an absent/falsy type falls back to the group.
        let mut node = node;
        if node.type_.is_empty() {
            node.type_ = node.group.clone();
        }
        raw_index.insert(node.id.clone(), raw_nodes.len());
        raw_nodes.push(node);
    }

    // Sanitized `shared-okf-patterns` catalog nodes.
    let catalog =
        federation_provider_rs::port::list_ce_patterns_catalog(Some(path_marker(&ce_root)))?;
    for pat in &catalog {
        let pat_id = pat
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let pat_rel = pat
            .get("rel_path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let pat_label = pat
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut typed_links: Vec<(String, String)> = Vec::new();
        let matching_local = name_to_rel
            .get(&py_lower(&pat_rel))
            .or_else(|| name_to_rel.get(&py_lower(&pat_label)));
        if let Some(local) = matching_local {
            typed_links.push((local.clone(), "LINKS_TO".to_string()));
        }
        let pat_fm = match pat.get("frontmatter") {
            Some(Value::Object(obj)) => obj.clone(),
            _ => Map::new(),
        };
        let pat_yaml = pat.get("yaml_text").and_then(|v| {
            if v.is_null() {
                None
            } else {
                v.as_str().map(str::to_string)
            }
        });
        let mut fm_links =
            extract_fm_epistemic_targets(&pat_fm, pat_yaml.as_deref(), pat_yaml.is_some())?;
        typed_links.append(&mut fm_links);
        let pat_md = pat.get("markdown").and_then(Value::as_str).unwrap_or("");
        let masked_pat_md = mask_markdown_for_graph(pat_md, "\x00");
        typed_links.extend(extract_masked_body_wikilinks(&masked_pat_md)?);
        typed_links.extend(extract_masked_body_markdown_links(
            &masked_pat_md,
            &pat_rel,
        )?);

        let mut tags: Vec<String> = pat
            .get("tags")
            .and_then(Value::as_array)
            .map(|items| items.iter().map(value_str).collect())
            .unwrap_or_default();
        tags.push("shared-okf-patterns/sanitized".to_string());
        let products: Vec<Value> = pat
            .get("products")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let node = RawNode {
            id: pat_id.clone(),
            label: format!("[shared-okf-patterns] {pat_label}"),
            base_name: pat_label,
            group: "ce_pattern".to_string(),
            type_: "ce-pattern".to_string(),
            status: match pat.get("status") {
                Some(Value::String(s)) => s.clone(),
                Some(v) if !v.is_null() => py_str(v),
                _ => "stable".to_string(),
            },
            updated: match pat.get("updated") {
                Some(Value::String(s)) => s.clone(),
                Some(v) if !v.is_null() => py_str(v),
                _ => String::new(),
            },
            tags,
            aliases: vec![
                pat.get("concept_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ],
            excerpt: pat
                .get("excerpt")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            markdown: pat_md.to_string(),
            outbound_typed: typed_links,
            source_plane: "ce_patterns".to_string(),
            can_promote_to_ace: false,
            ce_rel_path: pat_rel,
            products,
            remote_published: pat.get("ace_published").map(py_truthy).unwrap_or(false),
            remote_concept_id: pat.get("ace_concept_id").map(py_str).unwrap_or_default(),
            remote_concept_uid: pat.get("ace_concept_uid").map(py_str).unwrap_or_default(),
            remote_cohort: pat.get("ace_cohort").map(py_str).unwrap_or_default(),
            remote_revision: pat.get("ace_revision").and_then(Value::as_i64).unwrap_or(0),
            remote_published_at: pat
                .get("ace_published_at")
                .filter(|v| py_truthy(v))
                .map(py_str)
                .unwrap_or_default(),
            tier: None,
            author_id: String::new(),
            drive_url: String::new(),
        };
        raw_index.insert(node.id.clone(), raw_nodes.len());
        raw_nodes.push(node);
    }

    // Remote tier nodes (local bundle mode returns none).
    let ace_nodes: Vec<Value> = if should_include_remote {
        discover_remote_tier_nodes()?
    } else {
        Vec::new()
    };
    for ace_nd in &ace_nodes {
        let aid = ace_nd
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let typed_links: Vec<(String, String)> = ace_nd
            .get("epistemic_edges")
            .and_then(Value::as_array)
            .map(|edges| {
                edges
                    .iter()
                    .map(|edge| {
                        (
                            edge.get("target")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            edge.get("type")
                                .and_then(Value::as_str)
                                .unwrap_or("CORROBORATES")
                                .to_string(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let tier = ace_nd
            .get("tier")
            .and_then(Value::as_str)
            .unwrap_or("L0")
            .to_string();
        let label = ace_nd
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let node = RawNode {
            id: aid.clone(),
            label: label.clone(),
            base_name: label,
            group: "remote_tier".to_string(),
            type_: format!("ace-{}", py_lower(&tier)),
            status: format!(
                "{tier} • {}",
                ace_nd
                    .get("source_tier")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            ),
            updated: format!(
                "Maturity {}",
                ace_nd.get("maturity_score").map(py_str).unwrap_or_default()
            ),
            tags: ace_nd
                .get("tags")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(value_str).collect())
                .unwrap_or_default(),
            aliases: vec![
                ace_nd
                    .get("concept_uid")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ],
            excerpt: ace_nd
                .get("excerpt")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            markdown: ace_nd
                .get("markdown")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            outbound_typed: typed_links,
            source_plane: "remote_tier".to_string(),
            can_promote_to_ace: false,
            ce_rel_path: String::new(),
            products: ace_nd
                .get("products")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
            remote_published: true,
            remote_concept_id: String::new(),
            remote_concept_uid: ace_nd
                .get("concept_uid")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            remote_cohort: ace_nd
                .get("source_tier")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            remote_revision: 1,
            remote_published_at: String::new(),
            tier: Some(tier.clone()),
            author_id: ace_nd
                .get("author_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            drive_url: ace_nd
                .get("drive_url")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        };
        raw_index.insert(node.id.clone(), raw_nodes.len());
        raw_nodes.push(node);
    }
    if !ace_nodes.is_empty() {
        link_remote_tier_hierarchy(&mut raw_nodes);
    }

    // Title and alias lookups.
    for nd in &raw_nodes {
        let lbl_lower = py_lower(&nd.label);
        if !lbl_lower.is_empty() && !name_to_rel.contains_key(&lbl_lower) {
            name_to_rel.insert(lbl_lower, nd.id.clone());
        }
        for alias in &nd.aliases {
            let al_lower = py_lower(alias);
            if !al_lower.is_empty() && !name_to_rel.contains_key(&al_lower) {
                name_to_rel.insert(al_lower, nd.id.clone());
            }
        }
    }

    // Resolve edges with 5-way epistemic types.
    let mut edges: Vec<Value> = Vec::new();
    let mut seen_edges: HashMap<(String, String), usize> = HashMap::new();
    let mut in_degree: HashMap<String, i64> =
        raw_nodes.iter().map(|n| (n.id.clone(), 0i64)).collect();
    let mut out_degree: HashMap<String, i64> =
        raw_nodes.iter().map(|n| (n.id.clone(), 0i64)).collect();
    let mut edge_type_counts: Map<String, Value> = Map::new();
    for (key, _, _) in EPISTEMIC_EDGE_META {
        edge_type_counts.insert(key.to_string(), json!(0));
    }

    for src in &raw_nodes {
        for (target, edge_type) in &src.outbound_typed {
            let dst_opt: Option<String> = if raw_index.contains_key(target) {
                Some(target.clone())
            } else {
                let t_lower = py_lower(target);
                let t_clean = t_lower.strip_suffix(".md").unwrap_or(&t_lower).to_string();
                let t_base = t_clean.rsplit('/').next().unwrap_or("").to_string();
                name_to_rel
                    .get(&t_clean)
                    .or_else(|| name_to_rel.get(&t_lower))
                    .or_else(|| name_to_rel.get(&t_base))
                    .cloned()
            };
            let Some(dst) = dst_opt else { continue };
            if !raw_index.contains_key(&dst) || dst == src.id {
                continue;
            }
            let norm_type = if EPISTEMIC_EDGE_META.iter().any(|(k, _, _)| k == edge_type) {
                edge_type.clone()
            } else {
                "LINKS_TO".to_string()
            };
            let pair = (src.id.clone(), dst.clone());
            if let Some(&idx) = seen_edges.get(&pair) {
                let is_links_to = edges[idx]
                    .get("type")
                    .and_then(Value::as_str)
                    .map(|t| t == "LINKS_TO")
                    .unwrap_or(false);
                if norm_type != "LINKS_TO" && is_links_to {
                    let color = EPISTEMIC_EDGE_META
                        .iter()
                        .find(|(k, _, _)| *k == norm_type)
                        .map(|(_, _, c)| *c)
                        .unwrap_or("#94a3b8");
                    edges[idx]["type"] = Value::String(norm_type.clone());
                    edges[idx]["color"] = Value::String(color.to_string());
                    let old = edge_type_counts
                        .get("LINKS_TO")
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    edge_type_counts
                        .insert("LINKS_TO".to_string(), json!(old.saturating_sub(1).max(0)));
                    let cur = edge_type_counts
                        .get(&norm_type)
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    edge_type_counts.insert(norm_type.clone(), json!(cur + 1));
                }
            } else {
                let color = EPISTEMIC_EDGE_META
                    .iter()
                    .find(|(k, _, _)| *k == norm_type)
                    .map(|(_, _, c)| *c)
                    .unwrap_or("#94a3b8");
                let idx = edges.len();
                seen_edges.insert(pair, idx);
                edges.push(json!({
                    "source": src.id,
                    "target": dst,
                    "type": norm_type,
                    "color": color,
                }));
                *out_degree.get_mut(&src.id).unwrap() += 1;
                *in_degree.get_mut(&dst).unwrap() += 1;
                let cur = edge_type_counts
                    .get(&norm_type)
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                edge_type_counts.insert(norm_type.clone(), json!(cur + 1));
            }
        }
    }

    let node_ids: Vec<String> = raw_nodes.iter().map(|n| n.id.clone()).collect();
    let pageranks = compute_pagerank(node_ids.clone(), edges.clone(), 0.85, 24)?;

    let mut nodes_list: Vec<Value> = Vec::new();
    let mut tag_counts: HashMap<String, i64> = HashMap::new();
    let mut category_counts: Map<String, Value> = Map::new();
    for (key, _, _, _) in CATEGORY_META {
        category_counts.insert(key.to_string(), json!(0));
    }
    let total_nodes = node_ids.len() as i64;
    for (idx, rel_path) in node_ids.iter().enumerate() {
        let nd = &raw_nodes[raw_index[rel_path]];
        let grp = nd.group.clone();
        let cur_cat = category_counts
            .get(&grp)
            .and_then(Value::as_i64)
            .unwrap_or(0);
        category_counts.insert(grp.clone(), json!(cur_cat + 1));
        for t in &nd.tags {
            *tag_counts.entry(t.clone()).or_insert(0) += 1;
        }
        let indeg = *in_degree.get(rel_path).unwrap_or(&0);
        let outdeg = *out_degree.get(rel_path).unwrap_or(&0);
        let deg = indeg + outdeg;
        let is_orphan = indeg == 0 && rel_path.starts_with("wiki/");
        let coords =
            deterministic_initial_coords(rel_path.clone(), grp.clone(), idx as i64, total_nodes)?;
        let tuple = coords
            .get("$tuple")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let x = tuple.first().and_then(Value::as_f64).unwrap_or(0.0);
        let y = tuple.get(1).and_then(Value::as_f64).unwrap_or(0.0);
        let z = tuple.get(2).and_then(Value::as_f64).unwrap_or(0.0);
        let (_label, color, badge) = category_lookup(&grp);
        let pagerank = pageranks.get(rel_path).cloned().unwrap_or_else(|| jf(0.0));
        let mut node = Map::new();
        node.insert("id".to_string(), Value::String(nd.id.clone()));
        node.insert("label".to_string(), Value::String(nd.label.clone()));
        node.insert("baseName".to_string(), Value::String(nd.base_name.clone()));
        node.insert("group".to_string(), Value::String(grp.clone()));
        node.insert("color".to_string(), Value::String(color.to_string()));
        node.insert("badge".to_string(), Value::String(badge.to_string()));
        node.insert("type".to_string(), Value::String(nd.type_.clone()));
        node.insert("status".to_string(), Value::String(nd.status.clone()));
        node.insert("updated".to_string(), Value::String(nd.updated.clone()));
        node.insert(
            "tags".to_string(),
            Value::Array(nd.tags.iter().map(|t| Value::String(t.clone())).collect()),
        );
        node.insert(
            "aliases".to_string(),
            Value::Array(
                nd.aliases
                    .iter()
                    .map(|t| Value::String(t.clone()))
                    .collect(),
            ),
        );
        node.insert("inDegree".to_string(), json!(indeg));
        node.insert("outDegree".to_string(), json!(outdeg));
        node.insert("degree".to_string(), json!(deg));
        node.insert("pagerank".to_string(), pagerank);
        node.insert("isOrphan".to_string(), Value::Bool(is_orphan));
        node.insert("excerpt".to_string(), Value::String(nd.excerpt.clone()));
        node.insert("markdown".to_string(), Value::String(nd.markdown.clone()));
        node.insert(
            "sourcePlane".to_string(),
            Value::String(nd.source_plane.clone()),
        );
        node.insert(
            "canPromoteToAce".to_string(),
            Value::Bool(nd.can_promote_to_ace),
        );
        node.insert(
            "ceRelPath".to_string(),
            Value::String(nd.ce_rel_path.clone()),
        );
        node.insert(
            "remotePublished".to_string(),
            Value::Bool(nd.remote_published),
        );
        node.insert(
            "remoteConceptId".to_string(),
            Value::String(nd.remote_concept_id.clone()),
        );
        node.insert(
            "remoteConceptUid".to_string(),
            Value::String(nd.remote_concept_uid.clone()),
        );
        node.insert(
            "remoteCohort".to_string(),
            Value::String(nd.remote_cohort.clone()),
        );
        node.insert("remoteRevision".to_string(), json!(nd.remote_revision));
        node.insert(
            "remotePublishedAt".to_string(),
            Value::String(nd.remote_published_at.clone()),
        );
        node.insert("products".to_string(), Value::Array(nd.products.clone()));
        node.insert(
            "layer".to_string(),
            Value::String(nd.tier.clone().unwrap_or_else(|| "L1".to_string())),
        );
        node.insert("authorId".to_string(), Value::String(nd.author_id.clone()));
        node.insert("driveUrl".to_string(), Value::String(nd.drive_url.clone()));
        node.insert("x".to_string(), jf(py_round(x, 2)));
        node.insert("y".to_string(), jf(py_round(y, 2)));
        node.insert("z".to_string(), jf(py_round(z, 2)));
        nodes_list.push(Value::Object(node));
    }

    let mut tag_items: Vec<(String, i64)> = tag_counts.into_iter().collect();
    tag_items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let sorted_tags: Vec<Value> = tag_items
        .into_iter()
        .map(|(tag, count)| json!({"tag": tag, "count": count}))
        .collect();

    let wiki_notes_count = nodes_list
        .iter()
        .filter(|n| {
            let grp = n.get("group").and_then(Value::as_str).unwrap_or("");
            !matches!(grp, "raw" | "ce_pattern" | "remote_tier")
        })
        .count();
    let orphan_count = nodes_list
        .iter()
        .filter(|n| n.get("isOrphan").and_then(Value::as_bool).unwrap_or(false))
        .count();
    let is_starter = (!is_sample_mode) && is_starter_vault(&nodes_list);

    let categories = {
        let mut map = Map::new();
        for (key, label, color, badge) in CATEGORY_META {
            map.insert(
                key.to_string(),
                json!({"label": label, "color": color, "badge": badge}),
            );
        }
        Value::Object(map)
    };
    let epistemic_types = {
        let mut map = Map::new();
        for (key, label, color) in EPISTEMIC_EDGE_META {
            map.insert(key.to_string(), json!({"label": label, "color": color}));
        }
        Value::Object(map)
    };
    let vault_name = if is_sample_mode {
        "Sample Vault (21 Notes)".to_string()
    } else {
        vault_root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };

    let mut out = Map::new();
    out.insert(
        "vaultPath".to_string(),
        Value::String(vault_root.to_string_lossy().into_owned()),
    );
    out.insert(
        "cePatternsPath".to_string(),
        Value::String(ce_root.to_string_lossy().into_owned()),
    );
    out.insert("vaultName".to_string(), Value::String(vault_name));
    out.insert("hasRemoteTier".to_string(), Value::Bool(false));
    out.insert("hasSampleVault".to_string(), Value::Bool(has_sample_vault));
    out.insert("isSampleMode".to_string(), Value::Bool(is_sample_mode));
    out.insert("isStarterVault".to_string(), Value::Bool(is_starter));
    out.insert("categories".to_string(), categories);
    out.insert("epistemicTypes".to_string(), epistemic_types);
    out.insert(
        "customerNames".to_string(),
        Value::Array(canonical_products()),
    );
    out.insert(
        "stats".to_string(),
        json!({
            "totalFiles": nodes_list.len(),
            "wikiNotes": wiki_notes_count,
            "totalEdges": edges.len(),
            "orphanNotes": orphan_count,
            "categoryCounts": Value::Object(category_counts),
            "edgeTypeCounts": Value::Object(edge_type_counts),
        }),
    );
    out.insert("tags".to_string(), Value::Array(sorted_tags));
    out.insert("nodes".to_string(), Value::Array(nodes_list));
    out.insert("edges".to_string(), Value::Array(edges));
    Ok(Value::Object(out))
}

fn token_hex(bytes: usize) -> String {
    let raw = super::fsops::random_bytes(bytes).unwrap_or_default();
    let mut out = String::with_capacity(bytes * 2);
    for b in raw {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Port of `validate_export_output_path` wrapper already in `fsops`; re-exported
/// here for the export path.
fn marker_to_path(marker: &Value) -> Result<PathBuf, String> {
    match marker_path(marker) {
        Some(s) => Ok(PathBuf::from(s)),
        None => Err(format!(
            "TypeError: argument should be a str or an os.PathLike object where __fspath__ returns a str, not '{}'",
            py_type_name(marker)
        )),
    }
}

/// Port of `export_graph_html` (line 8298).
pub fn export_graph_html(
    vault_root: Value,
    output_path: Option<Value>,
    sidecar_mode: bool,
) -> Result<Value, String> {
    let target_path = match output_path {
        Some(v) if !v.is_null() => v,
        _ => resolve_default_export_html_path("Obsidian_Vault_WebGL_Graph.html".to_string())?,
    };
    let out_marker = validate_export_output_path(vault_root.clone(), target_path)?;
    let out_path = marker_to_path(&out_marker)?;
    let graph_data = build_vault_graph(vault_root, None, false, false, false)?;
    let html_content = render_graph_html(&graph_data, sidecar_mode, None);

    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("OSError: {e}"))?;
    }
    if is_symlink(&out_path) {
        return Err(format!(
            "ValueError: Refusing to export HTML to symlink target: {}",
            out_path.to_string_lossy()
        ));
    }

    let out_name = py_path_name(&out_path.to_string_lossy());
    let tmp_name = format!(".{out_name}.{}.{}.tmp", std::process::id(), token_hex(6));
    let tmp_path = out_path
        .parent()
        .map(|p| p.join(&tmp_name))
        .unwrap_or_else(|| PathBuf::from(&tmp_name));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true).mode(0o600);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(0o400000);
    }
    let mut fh = match opts.open(&tmp_path) {
        Ok(f) => f,
        Err(e) => return Err(format!("OSError: {e}")),
    };
    let write_result: Result<(), std::io::Error> = (|| {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o600))?;
        fh.write_all(html_content.as_bytes())?;
        fh.flush()?;
        fh.sync_all()?;
        drop(fh);
        std::fs::rename(&tmp_path, &out_path)?;
        std::fs::set_permissions(&out_path, std::fs::Permissions::from_mode(0o600))?;
        Ok(())
    })();
    if let Err(e) = write_result {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!("OSError: {e}"));
    }

    let vault_path = graph_data
        .get("vaultPath")
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()));
    let stats = graph_data.get("stats").cloned().unwrap_or(json!({}));
    Ok(json!({
        "success": true,
        "output_path": out_path.to_string_lossy(),
        "vault_path": vault_path,
        "stats": stats,
    }))
}
