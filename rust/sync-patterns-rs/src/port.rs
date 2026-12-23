//! The Rust port of `scripts/sync_patterns.py`.
//!
//! This crate is a line-by-line port of the federated pattern exchange and
//! sanitization engine: the privacy path/keyword filters, the SHA-256 entity
//! map, the customer discovery/archetype map, the frontmatter/body sanitizer,
//! the fail-closed egress verifier, and the share/pull/init repo commands.
//!
//! Python's `re` patterns use lookaround and backreferences, so the port uses
//! `fancy-regex`; offsets are converted to character indices to match Python
//! slicing. `okf_rs::port` supplies the OKF frontmatter/YAML helpers and
//! `init_vault_rs` supplies `init_vault` for `pull_patterns`.
//!
//! `main` and `SecurityException` stay in Python: the shadow module re-exports
//! the original. `src/lib.rs` maps `SecurityException` and
//! `FileNotFoundError` to real Python exception classes (added after
//! `rust-anything refresh`).

#![forbid(unsafe_code)]

mod pyre;
mod pyutil;
mod repo_ops;

use std::collections::HashSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

use kc_vault_shared::pypath::{py_parts, py_resolve};
use pyre::{find_all_chars, find_all_group1, find_all_text, group, group_opt, rx, search_ok};
use pyutil::{
    char_count, char_slice, exists, expanded_resolved, glob_md_sorted, is_dir, is_file,
    json_sort_key, path_stem, path_str, py_name, py_str, re_escape, read_text_ignore,
    read_text_strict, relative_to, require_path_attr, require_path_div, require_path_operator,
    rglob_md, sha_prefix, splitlines, trim, truthy, tuple_value, unquote, value_path, value_str,
};

const BLOCKED_PATH_PATTERNS: [&str; 7] = [
    r"/raw(/|$)",
    r"/raw/assets(/|$)",
    r"/wiki/entities/.*",
    r"/wiki/synthesis/.*resume.*",
    r"/wiki/synthesis/.*1-?1.*",
    r"/wiki/synthesis/.*comp.*",
    r"/wiki/synthesis/.*perf.*",
];

pub const BLOCKED_KEYWORD_PATTERNS: [&str; 7] = [
    r"\bPerformance & Business Impact\b",
    r"\bperformance rating\b",
    r"\bpromo packet\b",
    r"\bbase salary\b",
    r"\b(?:total|base|executive|employee|annual|target)\s+compensation\b",
    r"\bpeer bonus\b",
    r"\bdiscretionary bonus\b",
];

const LOCAL_PATH_PATTERN: &str =
    r#"/(?:usr/local/[a-zA-Z0-9._-]+/home|home|Users|users)/[a-zA-Z0-9._-]+(?:/[^\s"'`)\]>]*)?"#;

const INVISIBLE_CHARS_PATTERN: &str = "[\u{00ad}\u{034f}\u{061c}\u{180e}\u{200b}-\u{200f}\u{202a}-\u{202e}\u{2060}-\u{2069}\u{feff}\u{e0000}-\u{e007f}]";

const HTML_COMMENT_PATTERN: &str = r"<!--[\s\S]*?-->";

const PUBLIC_TECH_ENTITIES: [&str; 33] = [
    "index",
    "log",
    "purpose",
    "GEMINI",
    "Open Knowledge Format (OKF)",
    "Knowledge Compiler",
    "Knowledge Compiler Plugin",
    "LLM Wiki (Nashsu)",
    "Model Armor & Semantic Governance",
    "Andrej Karpathy",
    "Antigravity 2.0",
    "Cloud Run",
    "Google Kubernetes Engine (GKE)",
    "AlloyDB for PostgreSQL",
    "Discovery Engine",
    "Security Command Center",
    "Wiz",
    "Mandiant",
    "Deloitte",
    "Accenture",
    "Onix",
    "Pythian",
    "SADA",
    "LanceDB",
    "Tauri",
    "React",
    "Obsidian",
    "Memex",
    "WikiSkill",
    "CodeMender",
    "Gemini CLI Environment & Customizations",
    "AWS to GCP Migration TCO Extractor",
    "Migration Center Utils",
];

pub const DEFAULT_CUSTOMER_ANONYMIZATIONS: [(&str, &str); 4] = [
    ("AcmeCorp", "Enterprise Commercial Account"),
    ("Northwind", "Global Retail & Supply Chain Enterprise"),
    ("Contoso", "Multinational Financial Services Institution"),
    ("Fabrikam", "Industrial Manufacturing Conglomerate"),
];

const EPISTEMIC_FRONTMATTER_KEYS: [&str; 10] = [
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

const PATTERNS_ENV_KEYS: [&str; 1] = ["OKF_PATTERNS_PATH"];
const PATTERNS_DIR_NAMES: [&str; 1] = ["shared-okf-patterns"];
const PATTERNS_FALLBACK_HINT: &str = "Pass --repo-dir <local-clone> or --repo-url <git-url> (or set OKF_PATTERNS_PATH / OKF_PATTERNS_REPO_URL).";

const PRIVATE_FM_ITEM_FRAGMENTS: [&str; 10] = [
    "raw/",
    "wiki/entities/",
    "entities/",
    "wiki/sources/",
    "wiki/synthesis/",
    "wiki/skill-impact",
    "/home/",
    "/users/",
    "/usr/local/google/home/",
    "/workspace/obsidianvault/raw/",
];

const MERMAID_DIRECTIONS: [&str; 5] = ["TB", "TD", "BT", "LR", "RL"];

const HEX_KEY_ESCAPE_PATTERN: &str = r"\\(?:x[0-9a-fA-F]{2}|u[0-9a-fA-F]{4}|U[0-9a-fA-F]{8})";
const SHA256_TOKEN_PATTERN: &str = r"[A-Za-zÀ-ÿ0-9.&/]+";
const PRIVATE_ENTITY_TAG_PATTERN: &str = r"^(?:entity/)?(?:customer|private-equity)\b";

const WIKILINK_TABLE_PATTERN: &str = r"\[\[([^\]|]+)(?:\|([^\]]+))?\]\]";

fn local_path_regex() -> Result<Regex, String> {
    rx(LOCAL_PATH_PATTERN)
}

fn html_comment_regex() -> Result<Regex, String> {
    rx(HTML_COMMENT_PATTERN)
}

fn invisible_chars_regex() -> Result<Regex, String> {
    rx(INVISIBLE_CHARS_PATTERN)
}

fn default_archetype_map() -> Map<String, Value> {
    let mut map = Map::new();
    for (k, v) in DEFAULT_CUSTOMER_ANONYMIZATIONS {
        map.insert(k.to_string(), Value::String(v.to_string()));
    }
    map
}

fn public_entities_set() -> HashSet<String> {
    PUBLIC_TECH_ENTITIES.iter().map(|s| s.to_string()).collect()
}

/// Port of `get_plugin_data_dir` (`scripts/sync_patterns.py:46`).
pub fn get_plugin_data_dir() -> Result<Value, String> {
    for env_key in [
        "PLUGIN_DATA",
        "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
        "KC_DATA_DIR",
    ] {
        let val = std::env::var(env_key).unwrap_or_default();
        let val = val.trim();
        if !val.is_empty() {
            let p = expanded_resolved(Path::new(val));
            let _ = std::fs::create_dir_all(&p);
            return Ok(serde_json::json!({"$path": p.to_string_lossy()}));
        }
    }
    let default_dir = expanded_resolved(Path::new("~/.local/share/knowledge-compiler"));
    if std::fs::create_dir_all(&default_dir).is_ok() {
        let _ = std::fs::set_permissions(&default_dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(serde_json::json!({"$path": default_dir.to_string_lossy()}))
}

/// Port of `normalize_shadow_view` (`scripts/sync_patterns.py:97`).
pub fn normalize_shadow_view(text: String) -> Result<String, String> {
    let norm: String = text.nfkc().collect();
    let no_comments =
        html_comment_regex()?.replace_all(&norm, |_: &fancy_regex::Captures<'_, str>| "");
    let no_invisible =
        invisible_chars_regex()?.replace_all(&no_comments, |_: &fancy_regex::Captures<'_, str>| "");
    Ok(no_invisible.into_owned())
}

fn sha_lookup(candidate: &str, smap: Option<&Map<String, Value>>) -> Option<String> {
    let clean_words: Vec<&str> = candidate.split_whitespace().collect();
    let clean = clean_words.join(" ");
    if clean.is_empty() {
        return None;
    }
    let smap = smap?;
    let exact_key = format!("exact:{}", sha_prefix(&clean, 24));
    if let Some(v) = smap.get(&exact_key) {
        return Some(value_str(v));
    }
    if char_count(&clean) > 3 {
        let lower_key = sha_prefix(&clean.to_lowercase(), 24);
        if let Some(v) = smap.get(&lower_key) {
            return Some(value_str(v));
        }
    }
    None
}

/// Port of `lookup_sha256_archetype` (`scripts/sync_patterns.py:176`).
///
/// `sha_map` defaults to `None` in the source.
pub fn lookup_sha256_archetype(
    candidate: String,
    sha_map: Option<Value>,
) -> Result<Option<String>, String> {
    let empty = Map::new();
    let smap: &Map<String, Value> = match &sha_map {
        Some(Value::Object(o)) => o,
        _ => &empty,
    };
    Ok(sha_lookup(&candidate, Some(smap)))
}

fn scan_sha256_hits(
    text: &str,
    smap: Option<&Map<String, Value>>,
    max_words: i64,
) -> Result<Vec<(usize, usize, String, String)>, String> {
    let tok_re = rx(SHA256_TOKEN_PATTERN)?;
    let sep_re = rx(r"^[ \t/-]+$")?;
    let tokens = find_all_chars(&tok_re, text);
    let n_tok = tokens.len();
    let mut consumed = vec![false; n_tok];
    let mut hits: Vec<(usize, usize, String, String)> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    for i in 0..n_tok {
        if consumed[i] {
            continue;
        }
        let max_w = (max_words.max(0) as usize).min(n_tok - i);
        for w in (1..=max_w).rev() {
            if (0..w).any(|k| consumed[i + k]) {
                continue;
            }
            let start_off = tokens[i].0;
            let end_off = tokens[i + w - 1].1;
            let span_txt: String = chars[start_off..end_off].iter().collect();
            if span_txt.contains('\n') {
                continue;
            }
            let mut bad_sep = false;
            for k in 0..w.saturating_sub(1) {
                let a = tokens[i + k].1;
                let b = tokens[i + k + 1].0;
                let sep: String = chars[a..b].iter().collect();
                if !search_ok(&sep_re, &sep) {
                    bad_sep = true;
                    break;
                }
            }
            if bad_sep {
                continue;
            }
            if let Some(arch) = sha_lookup(&span_txt, smap) {
                for k in 0..w {
                    consumed[i + k] = true;
                }
                hits.push((start_off, end_off, span_txt, arch));
                break;
            }
        }
    }
    Ok(hits)
}

/// Port of `scan_sha256_entities_in_text` (`scripts/sync_patterns.py:194`).
///
/// `sha_map` defaults to `None` in the source; `max_words` defaults to `6`.
pub fn scan_sha256_entities_in_text(
    text: String,
    sha_map: Option<Value>,
    max_words: i64,
) -> Result<Vec<Value>, String> {
    let empty = Map::new();
    let smap: Option<&Map<String, Value>> = match &sha_map {
        Some(Value::Object(o)) => Some(o),
        Some(_) => Some(&empty),
        None => None,
    };
    let hits = scan_sha256_hits(&text, smap, max_words)?;
    Ok(hits
        .into_iter()
        .map(|(s, e, span, arch)| {
            tuple_value(vec![
                json!(s as i64),
                json!(e as i64),
                json!(span),
                json!(arch),
            ])
        })
        .collect())
}

/// Port of `load_custom_denylist` (`scripts/sync_patterns.py:228`).
///
/// `vault_root` defaults to `None` in the source.
pub fn load_custom_denylist(vault_root: Option<Value>) -> Result<Value, String> {
    let mut merged = Map::new();
    let mut candidates: Vec<PathBuf> = Vec::new();
    let plugin_dir = value_path(&get_plugin_data_dir()?)?;
    candidates.push(plugin_dir.join("denylist.json"));
    if let Some(v_root) = &vault_root
        && truthy(v_root)
    {
        let root = require_path_attr(v_root, "is_dir")?;
        if is_dir(&root) {
            candidates.push(root.join(".knowledge-compiler").join("denylist.json"));
            candidates.push(root.join("denylist.json"));
        }
    }
    let cleanup_re = rx(r",\s*([\]}])")?;
    for path in candidates {
        if !is_file(&path) {
            continue;
        }
        let raw_text = read_text_strict(&path)?;
        let cleaned_text = cleanup_re
            .replace_all(&raw_text, |caps: &fancy_regex::Captures<'_, str>| {
                group(caps, 1)
            });
        let data: Value = serde_json::from_str(&cleaned_text).map_err(|e| {
            format!(
                "ValueError: Failed to parse denylist file '{}': {}",
                path_str(&path),
                e
            )
        })?;
        match &data {
            Value::Object(obj) => {
                if let Some(Value::Object(ca)) = obj.get("customer_archetypes") {
                    for (k, v) in ca {
                        if !k.is_empty() {
                            merged.insert(
                                k.clone(),
                                Value::String(if truthy(v) {
                                    py_str(v)
                                } else {
                                    "Enterprise Account".to_string()
                                }),
                            );
                        }
                    }
                }
                for list_key in ["denylist", "blocked_customers", "customers", "blocked"] {
                    if let Some(Value::Array(sub_list)) = obj.get(list_key) {
                        for item in sub_list {
                            let ok_type = matches!(item, Value::String(_))
                                || matches!(item, Value::Number(n) if n.is_i64() || n.is_u64());
                            if truthy(item) && ok_type {
                                merged.insert(
                                    py_str(item),
                                    Value::String("Enterprise Account".to_string()),
                                );
                            }
                        }
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    let ok_type = matches!(item, Value::String(_))
                        || matches!(item, Value::Number(n) if n.is_i64() || n.is_u64());
                    if truthy(item) && ok_type {
                        merged.insert(
                            py_str(item),
                            Value::String("Enterprise Account".to_string()),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    Ok(Value::Object(merged))
}

/// Port of `find_vault_root` (`scripts/sync_patterns.py:282`).
///
/// `start_path` defaults to `None` in the source.
pub fn find_vault_root(start_path: Option<Value>) -> Result<Value, String> {
    let start = match &start_path {
        Some(v) if truthy(v) => require_path_attr(v, "resolve")?,
        _ => std::env::current_dir().map_err(|e| format!("OSError: {e}"))?,
    };
    let mut curr = py_resolve(&start);
    loop {
        let parent = curr.parent().map(Path::to_path_buf);
        if parent.as_deref() == Some(curr.as_path()) || parent.is_none() {
            break;
        }
        if exists(&curr.join("GEMINI.md")) || exists(&curr.join("wiki")) {
            return Ok(serde_json::json!({"$path": curr.to_string_lossy()}));
        }
        let Some(p) = parent else { break };
        curr = p;
    }
    let final_path = py_resolve(&start);
    Ok(serde_json::json!({"$path": final_path.to_string_lossy()}))
}

fn format_industry_archetype(raw_industry: &str) -> String {
    let mut cleaned = trim(raw_industry).to_string();
    cleaned = cleaned.trim_matches(|c| c == '"' || c == '\'').to_string();
    if cleaned.is_empty() {
        return "Enterprise Commercial Account".to_string();
    }
    if cleaned.contains('/')
        && !cleaned.contains(' ')
        && let Some(slug_part) = cleaned.split_once('/').map(|(_, r)| r)
    {
        let slug = slug_part.replace(['-', '_'], " ").trim().to_string();
        let mut titled = String::new();
        for (idx, word) in slug.split(' ').enumerate() {
            if idx > 0 {
                titled.push(' ');
            }
            let mut cs = word.chars();
            if let Some(first) = cs.next() {
                titled.extend(first.to_uppercase());
                titled.push_str(&cs.as_str().to_lowercase());
            }
        }
        cleaned = titled;
    }
    format!("Enterprise {cleaned} Organization")
}

fn split_markdown_table_row(line: &str) -> Result<Vec<String>, String> {
    let re = rx(r"\|(?![^\[]*\]\])")?;
    let parts: Vec<String> = re
        .split(line)
        .map(|p| trim(p.unwrap_or_default()).to_string())
        .collect();
    Ok(parts)
}

fn archetype_of(map: &Map<String, Value>, key: &str) -> Option<String> {
    map.get(key).map(value_str)
}

fn lookup_archetype(
    candidate: &str,
    archetypes: &Map<String, Value>,
    lower_map: &Map<String, Value>,
) -> Result<Option<String>, String> {
    let clean = trim(candidate);
    if clean.is_empty() {
        return Ok(None);
    }
    if let Some(v) = archetype_of(archetypes, clean) {
        return Ok(Some(v));
    }
    if char_count(clean) > 3
        && let Some(v) = archetype_of(lower_map, &clean.to_lowercase())
    {
        return Ok(Some(v));
    }
    lookup_sha256_archetype(clean.to_string(), None)
}

fn extract_aliases_from_frontmatter(fm_text: &str) -> Result<Vec<String>, String> {
    // Python imports `yaml` at module import when PyYAML is installed; the
    // okf-rs port ignores `use_pyyaml` and always uses its stdlib parser.
    let use_yaml = true;
    let mut out: Vec<String> =
        okf_rs::port::extract_string_list(fm_text.to_string(), "aliases".to_string(), use_yaml)?;
    let mut seen: HashSet<String> = out.iter().cloned().collect();
    let hex_re = rx(HEX_KEY_ESCAPE_PATTERN)?;
    let has_hex_esc = fm_text.contains('\\') && search_ok(&hex_re, fm_text);
    let mut checked: HashSet<String> = HashSet::new();
    let variants: [(&str, &str); 11] = [
        ("Aliases", "Aliases"),
        ("ALIASES", "ALIASES"),
        ("alias", "alias:"),
        ("alias", "alias "),
        ("alias", "alias\""),
        ("alias", "alias'"),
        ("Alias", "Alias:"),
        ("Alias", "Alias "),
        ("Alias", "Alias\""),
        ("Alias", "Alias'"),
        ("ALIAS", "ALIAS"),
    ];
    for (key_variant, pat) in variants {
        if checked.contains(key_variant) {
            continue;
        }
        if !has_hex_esc && !fm_text.contains(pat) {
            continue;
        }
        checked.insert(key_variant.to_string());
        let vals = okf_rs::port::extract_string_list(
            fm_text.to_string(),
            key_variant.to_string(),
            use_yaml,
        )?;
        for val in vals {
            if !seen.contains(&val) {
                seen.insert(val.clone());
                out.push(val);
            }
        }
    }
    Ok(out)
}

fn has_private_entity_tag(text: &str) -> Result<bool, String> {
    let tag_re = rx(PRIVATE_ENTITY_TAG_PATTERN)?;
    let mut in_tags = false;
    for raw_line in splitlines(text) {
        let stripped = trim(&raw_line).to_string();
        if !in_tags {
            if let Some(after_tags) = stripped.strip_prefix("tags:") {
                let rest = trim(after_tags).to_string();
                if rest.starts_with('[') && rest.ends_with(']') {
                    let inner = &rest[1..rest.len() - 1];
                    for item in inner.split(',') {
                        let item = trim(item)
                            .trim_matches(|c| c == '"' || c == '\'')
                            .to_string();
                        if let Ok(Some(_)) = tag_re.find(&item) {
                            return Ok(true);
                        }
                    }
                } else if rest.is_empty() {
                    in_tags = true;
                }
            }
            continue;
        }
        if let Some(after_dash) = stripped.strip_prefix('-') {
            let tag_val = trim(after_dash)
                .trim_matches(|c| c == '"' || c == '\'')
                .to_string();
            if let Ok(Some(_)) = tag_re.find(&tag_val) {
                return Ok(true);
            }
        } else if !stripped.is_empty() && !raw_line.starts_with(' ') && !raw_line.starts_with('\t')
        {
            in_tags = false;
        }
    }
    Ok(false)
}

fn transform_target(raw: &str) -> String {
    let t = trim(raw);
    let t = t.strip_prefix("wiki/entities/").unwrap_or(t);
    let t = t.strip_prefix("entities/").unwrap_or(t);
    t.strip_suffix(".md").unwrap_or(t).to_string()
}

fn read_entity_rows(root: &Path) -> Result<Vec<(String, String)>, String> {
    let cust_table = root.join("tables").join("customers.md");
    let mut rows = Vec::new();
    if !exists(&cust_table) {
        return Ok(rows);
    }
    let content = read_text_ignore(&cust_table)?;
    for line in splitlines(&content) {
        let stripped = trim(&line);
        if stripped.starts_with('|')
            && !stripped.starts_with("| :---")
            && !stripped.starts_with("| Customer Account")
        {
            let cols = split_markdown_table_row(stripped)?;
            if cols.len() > 1 {
                rows.push((cols[1].clone(), cols.get(2).cloned().unwrap_or_default()));
            }
        }
    }
    Ok(rows)
}

/// Port of `build_entity_archetype_map` (`scripts/sync_patterns.py:308`).
///
/// `vault_root` and `custom_anonymizations` default to `None` in the source.
pub fn build_entity_archetype_map(
    vault_root: Option<Value>,
    custom_anonymizations: Option<Value>,
) -> Result<Value, String> {
    let mut archetypes: Map<String, Value> = default_archetype_map();
    let vault_path: Option<PathBuf> = match &vault_root {
        Some(v) if truthy(v) => Some(require_path_attr(v, "is_dir")?),
        _ => None,
    };
    if let Some(vp) = &vault_path
        && is_dir(vp)
        && let Value::Object(extra) = load_custom_denylist(vault_root.clone())?
    {
        for (k, v) in extra {
            archetypes.insert(k, v);
        }
    }
    if let Some(Value::Object(custom)) = &custom_anonymizations
        && !custom.is_empty()
    {
        for (k, v) in custom {
            archetypes.insert(k.clone(), v.clone());
        }
    }
    let mut public_entities = public_entities_set();

    let Some(vp) = vault_path.as_ref().filter(|p| is_dir(p)) else {
        return Ok(tuple_value(vec![
            Value::Object(archetypes),
            set_value(public_entities),
        ]));
    };

    // 1. tables/customers.md
    let wl_re = rx(WIKILINK_TABLE_PATTERN)?;
    for (first_col, industry_col) in read_entity_rows(vp)? {
        let derived = format_industry_archetype(&industry_col);
        for caps in wl_re.captures_iter(&first_col).flatten() {
            let target = transform_target(&group(&caps, 1));
            let alias = group_opt(&caps, 2).map(|a| trim(&a).to_string());
            if !target.is_empty() && !public_entities.contains(&target) {
                let sha_arch = lookup_sha256_archetype(target.clone(), None)?;
                let value = sha_arch.unwrap_or_else(|| derived.clone());
                archetypes
                    .entry(target.clone())
                    .or_insert_with(|| Value::String(value));
            }
            if let Some(alias) = alias
                && !alias.is_empty()
                && !public_entities.contains(&alias)
            {
                let sha_alias = lookup_sha256_archetype(alias.clone(), None)?;
                let fallback =
                    archetype_of(&archetypes, &target).unwrap_or_else(|| derived.clone());
                let value = sha_alias.unwrap_or(fallback);
                archetypes
                    .entry(alias)
                    .or_insert_with(|| Value::String(value));
            }
        }
    }

    // 2. wiki/entities/*.md dossiers
    let entities_dir = vp.join("wiki").join("entities");
    if exists(&entities_dir) {
        for file in glob_md_sorted(&entities_dir) {
            let stem = path_stem(&file);
            let Ok(text) = read_text_ignore(&file) else {
                continue;
            };
            let (_fm_raw, fm_opt, _body) = okf_split(&text)?;
            let fm_block = fm_opt.unwrap_or_default();
            let title_re = rx(r#"(?m)^title:\s*['"]?([^'"\n]+)['"]?"#)?;
            let customer_re = rx(r"(?m)^\s*-\s*(?:entity/)?customer\b")?;
            let pe_re = rx(r"(?m)^\s*-\s*private-equity\b")?;
            let industry_re = rx(r"(?m)^\s*-\s*industry/([a-zA-Z0-9_-]+)")?;
            if public_entities.contains(&stem) {
                if let Ok(Some(caps)) = title_re.captures(&fm_block) {
                    let t = group(&caps, 1).trim().to_string();
                    public_entities.insert(t);
                }
                continue;
            }
            let is_customer = search_ok(&customer_re, &fm_block);
            let is_pe = search_ok(&pe_re, &fm_block);
            let m_ind = match industry_re.captures(&fm_block) {
                Ok(Some(caps)) => Some(group(&caps, 1)),
                _ => None,
            };
            let sha_stem = lookup_sha256_archetype(stem.clone(), None)?;
            let resolved_arch = if let Some(v) = archetype_of(&archetypes, &stem) {
                v
            } else if let Some(sha) = sha_stem {
                sha
            } else if is_pe {
                "Private Equity Sponsor".to_string()
            } else if let Some(ind) = m_ind {
                format_industry_archetype(&format!("industry/{ind}"))
            } else if is_customer {
                "Enterprise Commercial Account".to_string()
            } else {
                "Enterprise Organization".to_string()
            };
            archetypes
                .entry(stem.clone())
                .or_insert_with(|| Value::String(resolved_arch.clone()));
            if let Ok(Some(caps)) = title_re.captures(&fm_block) {
                let t_val = group(&caps, 1).trim().to_string();
                if !t_val.is_empty() && !public_entities.contains(&t_val) {
                    archetypes
                        .entry(t_val)
                        .or_insert_with(|| Value::String(resolved_arch.clone()));
                }
            }
            for al in extract_aliases_from_frontmatter(&fm_block)? {
                if !al.is_empty() && !public_entities.contains(&al) {
                    archetypes
                        .entry(al)
                        .or_insert_with(|| Value::String(resolved_arch.clone()));
                }
            }
        }
    }

    Ok(tuple_value(vec![
        Value::Object(archetypes),
        set_value(public_entities),
    ]))
}

/// Port of `discover_customer_entities` (`scripts/sync_patterns.py:493`).
pub fn discover_customer_entities(vault_root: Value) -> Result<Value, String> {
    let _ = require_path_div(&vault_root, "tables")?;
    let root = require_path_operator(&vault_root)?;
    let mut customers: HashSet<String> = HashSet::new();

    let wl_re = rx(WIKILINK_TABLE_PATTERN)?;
    for (first_col, _industry) in read_entity_rows(&root)? {
        for caps in wl_re.captures_iter(&first_col).flatten() {
            let target = transform_target(&group(&caps, 1));
            let alias = group_opt(&caps, 2).map(|a| trim(&a).to_string());
            if !PUBLIC_TECH_ENTITIES.contains(&target.as_str()) {
                customers.insert(target);
            }
            if let Some(alias) = alias
                && !alias.is_empty()
                && !PUBLIC_TECH_ENTITIES.contains(&alias.as_str())
            {
                customers.insert(alias);
            }
        }
    }

    let entities_dir = root.join("wiki").join("entities");
    if exists(&entities_dir) {
        for file in rglob_md(&entities_dir) {
            let stem = path_stem(&file);
            if PUBLIC_TECH_ENTITIES.contains(&stem.as_str()) {
                continue;
            }
            let Ok(text) = read_text_ignore(&file) else {
                continue;
            };
            match has_private_entity_tag(&text) {
                Ok(true) => {
                    customers.insert(stem);
                }
                Ok(false) => {}
                Err(_) => continue,
            }
        }
    }

    if let Value::Object(deny) = load_custom_denylist(Some(vault_root))? {
        for key in deny.keys() {
            customers.insert(key.clone());
        }
    }
    Ok(set_value(customers))
}

/// Port of `is_path_blocked` (`scripts/sync_patterns.py:547`).
pub fn is_path_blocked(rel_path: String) -> Result<Value, String> {
    let norm = format!("/{}", rel_path.trim_start_matches('/'));
    for pat in BLOCKED_PATH_PATTERNS {
        let re = rx(&format!("(?i){pat}"))?;
        if search_ok(&re, &norm) {
            return Ok(tuple_value(vec![
                json!(true),
                json!(format!("Path matched blocked pattern: {pat}")),
            ]));
        }
    }
    Ok(tuple_value(vec![json!(false), json!("")]))
}

/// Port of `check_content_security` (`scripts/sync_patterns.py:556`).
pub fn check_content_security(content: String) -> Result<Vec<String>, String> {
    let mut violations = Vec::new();
    for pat in BLOCKED_KEYWORD_PATTERNS {
        let re = rx(&format!("(?i){pat}"))?;
        let matches = find_all_text(&re, &content);
        if let Some(first) = matches.first() {
            violations.push(format!(
                "Contains blocked sensitive keyword: '{first}' (pattern: {pat})"
            ));
        }
    }
    Ok(violations)
}

fn is_private_target_ref(
    raw_ref: &str,
    archetypes: &Map<String, Value>,
    lower_archetypes: &Map<String, Value>,
    vault_root: Option<&Value>,
    valid_targets: Option<&HashSet<String>>,
) -> Result<bool, String> {
    let ref_raw = trim(&unquote(raw_ref)).trim_start_matches('/').to_string();
    let ref_low = ref_raw.to_lowercase();
    for prefix in [
        "raw/",
        "wiki/entities/",
        "entities/",
        "wiki/sources/",
        "sources/",
        "wiki/synthesis/",
        "synthesis/",
        "wiki/skill-impact",
    ] {
        if ref_low.starts_with(prefix) {
            return Ok(true);
        }
    }
    let no_ext = ref_raw.strip_suffix(".md").unwrap_or(&ref_raw);
    let ref_stem = no_ext.rsplit('/').next().unwrap_or("").trim().to_string();
    if lookup_archetype(&ref_stem, archetypes, lower_archetypes)?.is_some() {
        return Ok(true);
    }
    if let Some(v) = vault_root {
        let root = require_path_div(v, "wiki")?;
        if is_file(&root.join("entities").join(format!("{ref_stem}.md")))
            || is_file(&root.join("synthesis").join(format!("{ref_stem}.md")))
            || is_file(&root.join("sources").join(format!("{ref_stem}.md")))
        {
            return Ok(true);
        }
    }
    if let Some(valid) = valid_targets
        && !valid.contains(&ref_stem)
        && !valid.contains(no_ext)
    {
        return Ok(true);
    }
    Ok(false)
}

fn set_of_strings(value: Option<&Value>) -> Option<HashSet<String>> {
    match value {
        Some(Value::Object(o)) => o.get("$set").and_then(Value::as_array).map(|arr| {
            arr.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        }),
        Some(Value::Array(arr)) => Some(
            arr.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect(),
        ),
        _ => None,
    }
}

/// Port of `is_private_frontmatter_item_block` (`scripts/sync_patterns.py:634`).
///
/// `vault_root` and `valid_targets` default to `None` in the source.
pub fn is_private_frontmatter_item_block(
    item_lines: Vec<String>,
    archetypes: Value,
    lower_archetypes: Value,
    vault_root: Option<Value>,
    valid_targets: Option<Value>,
) -> Result<bool, String> {
    let arch_map = match &archetypes {
        Value::Object(o) => o.clone(),
        _ => Map::new(),
    };
    let lower_map = match &lower_archetypes {
        Value::Object(o) => o.clone(),
        _ => Map::new(),
    };
    let vault_path: Option<&Value> = match &vault_root {
        Some(v) if truthy(v) => Some(v),
        _ => None,
    };
    let valid_set = set_of_strings(valid_targets.as_ref());
    let block_text = item_lines.join("\n");
    let decoded_block = unquote(&block_text);
    let low = decoded_block.to_lowercase();
    if PRIVATE_FM_ITEM_FRAGMENTS
        .iter()
        .any(|frag| low.contains(frag))
    {
        return Ok(true);
    }
    let local_re = local_path_regex()?;
    if search_ok(&local_re, &decoded_block) {
        return Ok(true);
    }

    let wl_re = rx(r"\[\[([^\]|#]+)(?:[|#][^\]]*)?\]\]")?;
    for caps in wl_re.captures_iter(&block_text).flatten() {
        if is_private_target_ref(
            &group(&caps, 1),
            &arch_map,
            &lower_map,
            vault_path,
            valid_set.as_ref(),
        )? {
            return Ok(true);
        }
    }

    let md_re = rx(r"(?<!!)\[[^\]\n]+\]\(([^)\s]+)\)")?;
    let scheme_re = rx(r"^[a-zA-Z][a-zA-Z0-9+.-]*:")?;
    for caps in md_re.captures_iter(&block_text).flatten() {
        let href = group(&caps, 1).trim().to_string();
        if !search_ok(&scheme_re, &href) {
            let before_hash = href.split_once('#').map(|(h, _)| h).unwrap_or(&href);
            if before_hash.to_lowercase().ends_with(".md")
                && is_private_target_ref(
                    before_hash,
                    &arch_map,
                    &lower_map,
                    vault_path,
                    valid_set.as_ref(),
                )?
            {
                return Ok(true);
            }
        }
    }

    let path_re = rx(r#"(?i)['"]?(/wiki/[^'"\n]+\.md)['"]?"#)?;
    for caps in path_re.captures_iter(&decoded_block).flatten() {
        if is_private_target_ref(
            &group(&caps, 1),
            &arch_map,
            &lower_map,
            vault_path,
            valid_set.as_ref(),
        )? {
            return Ok(true);
        }
    }

    let dehyphen_re = rx(r"[-_/]+")?;
    let dehyphen_block = dehyphen_re
        .replace_all(&decoded_block, |_: &fancy_regex::Captures<'_, str>| " ")
        .into_owned();
    for variant in [&decoded_block, &dehyphen_block] {
        if !scan_sha256_hits(variant, None, 6)?.is_empty() {
            return Ok(true);
        }
        for cust_name in arch_map.keys() {
            if char_count(cust_name) <= 3 {
                if MERMAID_DIRECTIONS.contains(&cust_name.as_str()) {
                    continue;
                }
                let re = rx(&format!(r"(?<!\w){}(?!\w)", re_escape(cust_name)))?;
                if search_ok(&re, variant) {
                    return Ok(true);
                }
            } else {
                let re = rx(&format!(r"(?i)(?<!\w){}(?!\w)", re_escape(cust_name)))?;
                if search_ok(&re, variant) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

fn okf_split(content: &str) -> Result<(String, Option<String>, String), String> {
    let value = okf_rs::port::split_frontmatter(content.to_string())?;
    let arr = value
        .get("$tuple")
        .and_then(Value::as_array)
        .ok_or_else(|| "ValueError: split_frontmatter returned no tuple".to_string())?;
    let raw = arr
        .first()
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let yaml = arr.get(1).and_then(Value::as_str).map(str::to_string);
    let body = arr.get(2).and_then(Value::as_str).unwrap_or("").to_string();
    Ok((raw, yaml, body))
}

/// Port of `_anonymize_free_text` (`scripts/sync_patterns.py:600`).
fn anonymize_free_text(text: &str, archetypes: &Map<String, Value>) -> Result<String, String> {
    let mut out = text.to_string();
    let mut names: Vec<&String> = archetypes.keys().collect();
    names.sort_by_key(|a| std::cmp::Reverse(char_count(a)));
    for name in names {
        let arch = archetype_of(archetypes, name).unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let pattern = if char_count(name) <= 3 {
            format!(r"\b{}\b", re_escape(name))
        } else {
            format!(r"(?i)\b{}\b", re_escape(name))
        };
        let re = rx(&pattern)?;
        out = re
            .replace_all(&out, |_: &fancy_regex::Captures<'_, str>| arch.clone())
            .into_owned();
    }
    let hits = scan_sha256_hits(&out, None, 6)?;
    let chars: Vec<char> = out.chars().collect();
    for (start, end, _span, arch) in hits.into_iter().rev() {
        let mut rebuilt: String = chars[..start].iter().collect();
        rebuilt.push_str(&arch);
        rebuilt.extend(chars[end..].iter());
        out = rebuilt;
    }
    Ok(out)
}

fn scrub_fm_identity_in_item_line(line: &str) -> Result<(String, Vec<String>), String> {
    let mut notes: Vec<String> = Vec::new();
    let mut out = line.to_string();

    let human_q = rx(
        r#"(\b(?:by|author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*)(["'])human:([^"'\n]+)\2"#,
    )?;
    out = human_q
        .replace_all(&out, |caps: &fancy_regex::Captures<'_, str>| {
            let handle = group(caps, 3).trim().to_string();
            let full = group(caps, 0);
            if ["cloud-ce", "ce-name", "author"].contains(&handle.as_str()) {
                return full;
            }
            notes.push(
                "Sanitized human identity in frontmatter item to 'human:cloud-ce'".to_string(),
            );
            format!(
                "{}{}human:cloud-ce{}",
                group(caps, 1),
                group(caps, 2),
                group(caps, 2)
            )
        })
        .into_owned();

    let human_unq = rx(
        r#"(\b(?:by|author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*)human:([^\s"'}\],#]+)"#,
    )?;
    out = human_unq
        .replace_all(&out, |caps: &fancy_regex::Captures<'_, str>| {
            let handle = group(caps, 2).trim().to_string();
            let full = group(caps, 0);
            if ["cloud-ce", "ce-name", "author"].contains(&handle.as_str()) {
                return full;
            }
            notes.push(
                "Sanitized human identity in frontmatter item to 'human:cloud-ce'".to_string(),
            );
            format!("{}human:cloud-ce", group(caps, 1))
        })
        .into_owned();

    let agent_q = rx(r#"(\bby:\s*)(["'])agent:([^"'\n]+)\2"#)?;
    out = agent_q
        .replace_all(&out, |caps: &fancy_regex::Captures<'_, str>| {
            let handle = group(caps, 3).trim().to_string();
            let full = group(caps, 0);
            if handle == "knowledge-compiler" {
                return full;
            }
            notes.push(
                "Sanitized agent identity in frontmatter item to 'agent:knowledge-compiler'"
                    .to_string(),
            );
            format!(
                "{}{}agent:knowledge-compiler{}",
                group(caps, 1),
                group(caps, 2),
                group(caps, 2)
            )
        })
        .into_owned();

    let agent_unq = rx(r#"(\bby:\s*)agent:([^\s"'}\],#]+)"#)?;
    out = agent_unq
        .replace_all(&out, |caps: &fancy_regex::Captures<'_, str>| {
            let handle = group(caps, 2).trim().to_string();
            let full = group(caps, 0);
            if handle == "knowledge-compiler" {
                return full;
            }
            notes.push(
                "Sanitized agent identity in frontmatter item to 'agent:knowledge-compiler'"
                    .to_string(),
            );
            format!("{}agent:knowledge-compiler", group(caps, 1))
        })
        .into_owned();

    let flow_id = rx(
        r"^(\s*(?:-\s*)?(?:author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*)\[(.*)\](\s*(?:#.*)?)$",
    )?;
    if let Ok(Some(caps)) = flow_id.captures(&out) {
        let inner = group(&caps, 2).trim().to_string();
        if !inner.is_empty() {
            let raw_items: Vec<String> = okf_rs::port::yaml::split_flow_items(&inner)
                .into_iter()
                .map(|it| trim(&it).to_string())
                .filter(|it| !it.is_empty())
                .collect();
            let new_items: Vec<&str> = raw_items.iter().map(|_| "\"human:cloud-ce\"").collect();
            let rebuilt = format!(
                "{}[{}]{}",
                group(&caps, 1),
                new_items.join(", "),
                group(&caps, 3)
            );
            if rebuilt != out {
                notes.push(
                    "Sanitized inline identity list in frontmatter item to 'human:cloud-ce'"
                        .to_string(),
                );
                out = rebuilt;
            }
        }
        return Ok((out, notes));
    }

    let scalar_id = rx(
        r#"^(\s*(?:-\s*)?(?:author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*)(["']?)([^"'{\[\n#][^"'\n]*?)(["']?)(\s*(?:#.*)?)$"#,
    )?;
    if let Ok(Some(caps)) = scalar_id.captures(&out) {
        let val = group(&caps, 3).trim().to_string();
        if !val.is_empty()
            && !val.starts_with('-')
            && !["human:cloud-ce", "human:ce-name", "human:author"].contains(&val.as_str())
        {
            let q2 = group(&caps, 2);
            let q4 = group(&caps, 4);
            let q = if !q2.is_empty() {
                q2.clone()
            } else {
                q4.clone()
            };
            let q_end = if !q4.is_empty() {
                q4
            } else if !q2.is_empty() {
                q2
            } else {
                q.clone()
            };
            let rebuilt = format!(
                "{}{}human:cloud-ce{}{}",
                group(&caps, 1),
                q,
                q_end,
                group(&caps, 5)
            );
            if rebuilt != out {
                notes
                    .push("Sanitized identity in frontmatter item to 'human:cloud-ce'".to_string());
                out = rebuilt;
            }
        }
        return Ok((out, notes));
    }

    let inline_id = rx(
        r#"(\b(?:author|owner|created_by|maintainer|reviewed_by):\s*)(?:(["'])([^"'\n]+)\2|([^,}\]\s]+))"#,
    )?;
    out = inline_id
        .replace_all(&out, |caps: &fancy_regex::Captures<'_, str>| {
            let raw_val = if caps.get(3).is_some() {
                group(caps, 3)
            } else {
                group(caps, 4)
            };
            let val = raw_val.trim().to_string();
            let full = group(caps, 0);
            if val.is_empty()
                || ["human:cloud-ce", "human:ce-name", "human:author"].contains(&val.as_str())
                || val.starts_with('[')
                || val.starts_with('{')
            {
                return full;
            }
            let q = group(caps, 2);
            notes.push(
                "Sanitized inline mapping identity in frontmatter item to 'human:cloud-ce'"
                    .to_string(),
            );
            format!("{}{}human:cloud-ce{}", group(caps, 1), q, q)
        })
        .into_owned();

    Ok((out, notes))
}

struct FmSanitizer<'a> {
    vault_root: Option<&'a Path>,
    valid_shared_targets: Option<&'a HashSet<String>>,
    archetypes: &'a Map<String, Value>,
    lower_archetypes: &'a Map<String, Value>,
    out_lines: Vec<String>,
    scrub_notes: Vec<String>,
    active_list_key: Option<String>,
    list_key_indent: usize,
    item_dash_indent: Option<usize>,
    buffered_list_header: Option<String>,
    buffered_list_items: Vec<String>,
    current_item_lines: Option<Vec<String>>,
    had_dropped: bool,
    active_id_list_key: Option<String>,
    active_flow_id_list: bool,
}

impl<'a> FmSanitizer<'a> {
    fn flush_current_item(&mut self) -> Result<(), String> {
        let Some(item_lines) = self.current_item_lines.take() else {
            return Ok(());
        };
        if item_lines.is_empty() {
            return Ok(());
        }
        let is_private = is_private_frontmatter_item_block(
            item_lines.clone(),
            Value::Object(self.archetypes.clone()),
            Value::Object(self.lower_archetypes.clone()),
            self.vault_root
                .map(|p| json!({"$path": p.to_string_lossy()})),
            self.valid_shared_targets.map(|s| {
                let mut arr: Vec<String> = s.iter().cloned().collect();
                arr.sort();
                json!({"$set": arr})
            }),
        )?;
        if is_private {
            self.had_dropped = true;
            let active = self.active_list_key.clone().unwrap_or_default();
            let first = item_lines
                .first()
                .map(|l| trim(l).to_string())
                .unwrap_or_default();
            self.scrub_notes.push(format!(
                "Scrubbed private vault reference from frontmatter '{active}': {first}"
            ));
        } else {
            for iline in &item_lines {
                let (cleaned, line_notes) = scrub_fm_identity_in_item_line(iline)?;
                self.scrub_notes.extend(line_notes);
                self.buffered_list_items.push(cleaned);
            }
        }
        Ok(())
    }

    fn flush_list(&mut self) -> Result<(), String> {
        self.flush_current_item()?;
        let Some(active) = self.active_list_key.clone() else {
            return Ok(());
        };
        let Some(header) = self.buffered_list_header.clone() else {
            return Ok(());
        };
        let items = std::mem::take(&mut self.buffered_list_items);
        if active == "sources" {
            if !items.is_empty() {
                self.out_lines.push(header);
                self.out_lines.extend(items);
            } else if self.had_dropped {
                self.out_lines.push("sources: []".to_string());
            } else {
                self.out_lines.push(header);
            }
        } else if !items.is_empty() {
            self.out_lines.push(header);
            self.out_lines.extend(items);
        }
        self.active_list_key = None;
        self.list_key_indent = 0;
        self.item_dash_indent = None;
        self.buffered_list_header = None;
        self.buffered_list_items = Vec::new();
        self.had_dropped = false;
        Ok(())
    }

    fn is_private(&self, lines: Vec<String>) -> Result<bool, String> {
        is_private_frontmatter_item_block(
            lines,
            Value::Object(self.archetypes.clone()),
            Value::Object(self.lower_archetypes.clone()),
            self.vault_root
                .map(|p| json!({"$path": p.to_string_lossy()})),
            self.valid_shared_targets.map(|s| {
                let mut arr: Vec<String> = s.iter().cloned().collect();
                arr.sort();
                json!({"$set": arr})
            }),
        )
    }

    fn run(&mut self, fm_lines: &[String]) -> Result<Vec<String>, String> {
        let mut list_key_set: Vec<&str> = vec!["sources"];
        list_key_set.extend(EPISTEMIC_FRONTMATTER_KEYS.iter().copied());
        let key_alt = list_key_set
            .iter()
            .map(|k| re_escape(k))
            .collect::<Vec<_>>()
            .join("|");
        let list_key_re = rx(&format!(r"^({key_alt}):(.*)$"))?;
        let dash_re = rx(r"^[ \t]*-(?:\s+(.*)|\s*)$")?;
        let blank_dash_re = rx(r"^[ \t]*-(?:\s+.*|\s*)$")?;
        let flow_id_line_re = rx(
            r"^\s*(?:author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*\[",
        )?;
        let lead_re = rx(
            r"(^\s*(?:author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*)\[(.*)\]",
        )?;
        let flow_token_re = rx(r#"([^,\[\]\s"']+(?:\s+[^,\[\]\s"']+)*)"#)?;
        let id_item_re = rx(r#"(-\s*)(["']?)[^"'\n]+(["']?)"#)?;
        let name_re = rx(r#"^\s+name:\s*["']?[^"'{\[\s][^"'\n]*"#)?;
        let name_sub_re = rx(r#"(^\s*name:\s*)(["']?)[^"'\n]+(["']?)"#)?;
        let human_line_re = rx(
            r#"\b(?:by|author|authors|owner|owners|created_by|maintainer|reviewed_by):\s*["']?human:[^"']+"#,
        )?;
        let human_sub_re = rx(
            r#"(\b(?:by|author|authors|owner|owners|created_by|maintainer|reviewed_by):\s*)(["']?)human:[^"'}\],]+(["']?)"#,
        )?;
        let author_line_re = rx(
            r#"^\s*(?:author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*["']?[^"'{\[\s\-][^"'\n]*"#,
        )?;
        let author_sub_re = rx(
            r#"(^\s*(?:author|authors|owner|owners|created_by|maintainer|reviewed_by|contributor|contributors):\s*)(["']?)[^"'\n]+(["']?)"#,
        )?;
        let agent_line_re = rx(r#"\bby:\s*["']?agent:[^"'}\],]+"#)?;
        let agent_sub_re = rx(r#"(\bby:\s*)(["']?)agent:[^"'}\],]+(["']?)"#)?;

        let mut idx = 0usize;
        let n_fm = fm_lines.len();
        while idx < n_fm {
            let line = &fm_lines[idx];
            let stripped_l = trim(line).to_string();
            let line_indent = char_count(line) - char_count(line.trim_start_matches(' '));

            if self.active_list_key.is_some() {
                if stripped_l.is_empty() {
                    let mut peek_idx = idx + 1;
                    while peek_idx < n_fm && trim(&fm_lines[peek_idx]).is_empty() {
                        peek_idx += 1;
                    }
                    if peek_idx < n_fm
                        && self.current_item_lines.is_some()
                        && self.item_dash_indent.is_some()
                    {
                        let p_line = &fm_lines[peek_idx];
                        let p_indent =
                            char_count(p_line) - char_count(p_line.trim_start_matches(' '));
                        let p_dash = search_ok(&blank_dash_re, p_line);
                        let item_dash = self.item_dash_indent.unwrap_or(0);
                        if p_indent > item_dash || (p_dash && p_indent == item_dash) {
                            if p_indent > item_dash
                                && !p_dash
                                && let Some(cur) = self.current_item_lines.as_mut()
                            {
                                cur.push(line.clone());
                            }
                            idx += 1;
                            continue;
                        }
                    }
                    self.flush_list()?;
                    self.out_lines.push(line.clone());
                    idx += 1;
                    continue;
                }

                if stripped_l.starts_with('#') {
                    let item_dash = self.item_dash_indent;
                    if self.current_item_lines.is_some()
                        && item_dash.is_some()
                        && line_indent > item_dash.unwrap_or(0)
                    {
                        if let Some(cur) = self.current_item_lines.as_mut() {
                            cur.push(line.clone());
                        }
                    } else if item_dash.is_none() || line_indent >= item_dash.unwrap_or(0) {
                        self.flush_current_item()?;
                        self.buffered_list_items.push(line.clone());
                    } else {
                        self.flush_list()?;
                        self.out_lines.push(line.clone());
                    }
                    idx += 1;
                    continue;
                }

                if search_ok(&dash_re, line) && line_indent >= self.list_key_indent {
                    match self.item_dash_indent {
                        None => {
                            self.item_dash_indent = Some(line_indent);
                            self.current_item_lines = Some(vec![line.clone()]);
                            idx += 1;
                            continue;
                        }
                        Some(item_dash) if line_indent == item_dash => {
                            self.flush_current_item()?;
                            self.current_item_lines = Some(vec![line.clone()]);
                            idx += 1;
                            continue;
                        }
                        Some(item_dash)
                            if line_indent > item_dash && self.current_item_lines.is_some() =>
                        {
                            if let Some(cur) = self.current_item_lines.as_mut() {
                                cur.push(line.clone());
                            }
                            idx += 1;
                            continue;
                        }
                        _ => {}
                    }
                }

                if self.current_item_lines.is_some()
                    && self.item_dash_indent.is_some()
                    && line_indent > self.item_dash_indent.unwrap_or(0)
                {
                    if let Some(cur) = self.current_item_lines.as_mut() {
                        cur.push(line.clone());
                    }
                    idx += 1;
                    continue;
                }

                self.flush_list()?;
            }

            if let Ok(Some(caps)) = list_key_re.captures(line) {
                self.flush_list()?;
                self.active_id_list_key = None;
                self.active_flow_id_list = false;
                let k_name = group(&caps, 1);
                let raw_rest = group(&caps, 2);
                let val_clean =
                    trim(&okf_rs::port::yaml::strip_inline_comment(&raw_rest)).to_string();
                if val_clean.is_empty() {
                    self.active_list_key = Some(k_name);
                    self.list_key_indent = 0;
                    self.item_dash_indent = None;
                    self.buffered_list_header = Some(line.clone());
                    self.buffered_list_items = Vec::new();
                    self.current_item_lines = None;
                    self.had_dropped = false;
                    idx += 1;
                    continue;
                }
                if val_clean.starts_with('[') {
                    let start_val = raw_rest.trim_start();
                    let (flow_str, next_idx) = okf_rs::port::yaml::accumulate_multiline_flow(
                        fm_lines,
                        start_val,
                        idx + 1,
                        false,
                    )?;
                    let flow_clean =
                        trim(&okf_rs::port::yaml::strip_inline_comment(&flow_str)).to_string();
                    if flow_clean.starts_with('[') && flow_clean.ends_with(']') {
                        let inner = trim(&flow_clean[1..flow_clean.len() - 1]).to_string();
                        if inner.is_empty() {
                            self.out_lines
                                .extend(fm_lines[idx..next_idx].iter().cloned());
                            idx = next_idx;
                            continue;
                        }
                        let raw_items = okf_rs::port::yaml::split_flow_items(&inner);
                        let mut kept_items: Vec<String> = Vec::new();
                        let mut flow_dropped = false;
                        let mut flow_identity_changed = false;
                        for item in raw_items {
                            if self.is_private(vec![item.clone()])? {
                                flow_dropped = true;
                                self.scrub_notes.push(format!(
                                    "Scrubbed private vault reference from frontmatter '{k_name}': {}",
                                    trim(&item)
                                ));
                            } else {
                                let (cleaned_item, inotes) = scrub_fm_identity_in_item_line(&item)?;
                                if cleaned_item != item {
                                    flow_identity_changed = true;
                                    self.scrub_notes.extend(inotes);
                                }
                                kept_items.push(cleaned_item);
                            }
                        }
                        if flow_dropped || flow_identity_changed {
                            if !kept_items.is_empty() {
                                self.out_lines
                                    .push(format!("{k_name}: [{}]", kept_items.join(", ")));
                            } else if k_name == "sources" {
                                self.out_lines.push("sources: []".to_string());
                            }
                        } else {
                            self.out_lines
                                .extend(fm_lines[idx..next_idx].iter().cloned());
                        }
                        idx = next_idx;
                        continue;
                    }
                }
                if self.is_private(vec![val_clean.clone()])? {
                    self.scrub_notes.push(format!(
                        "Scrubbed private vault reference from frontmatter '{k_name}': {val_clean}"
                    ));
                    if k_name == "sources" {
                        self.out_lines.push("sources: []".to_string());
                    }
                    idx += 1;
                    continue;
                }
            }

            if search_ok(&flow_id_line_re, line) {
                if line.contains(']') {
                    if let Ok(Some(caps)) = lead_re.captures(line) {
                        let prefix = group(&caps, 1);
                        let inner = group(&caps, 2).trim().to_string();
                        let subbed_line = if !inner.is_empty() {
                            let items: Vec<&str> = inner
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .collect();
                            let new_items: Vec<&str> =
                                items.iter().map(|_| "\"human:cloud-ce\"").collect();
                            format!("{prefix}[{}]", new_items.join(", "))
                        } else {
                            format!("{prefix}[]")
                        };
                        self.out_lines.push(subbed_line);
                        self.scrub_notes.push(
                            "Sanitized inline identity list in frontmatter to 'human:cloud-ce'"
                                .to_string(),
                        );
                        self.active_id_list_key = None;
                        self.active_flow_id_list = false;
                        idx += 1;
                        continue;
                    }
                } else {
                    self.active_flow_id_list = true;
                    self.out_lines.push(line.clone());
                    idx += 1;
                    continue;
                }
            }

            if self.active_flow_id_list {
                if line.contains(']') {
                    self.active_flow_id_list = false;
                }
                let subbed_line = flow_token_re
                    .replace_all(line, |_: &fancy_regex::Captures<'_, str>| "human:cloud-ce")
                    .into_owned();
                self.out_lines.push(subbed_line);
                self.scrub_notes.push(
                    "Sanitized multi-line flow identity item in frontmatter to 'human:cloud-ce'"
                        .to_string(),
                );
                idx += 1;
                continue;
            }

            let mut matched_id_key: Option<String> = None;
            for ik in [
                "author",
                "authors",
                "owner",
                "owners",
                "created_by",
                "maintainer",
                "reviewed_by",
                "contributor",
                "contributors",
            ] {
                if stripped_l == format!("{ik}:") {
                    matched_id_key = Some(ik.to_string());
                    break;
                }
            }
            if let Some(key) = matched_id_key {
                self.flush_list()?;
                self.active_id_list_key = Some(key);
                self.out_lines.push(line.clone());
                idx += 1;
                continue;
            }

            if let Some(active_key) = self.active_id_list_key.clone() {
                if stripped_l.starts_with("- ") || stripped_l == "-" {
                    let subbed_item = id_item_re
                        .replace_all(line, |caps: &fancy_regex::Captures<'_, str>| {
                            format!(
                                "{}{}human:cloud-ce{}",
                                group(caps, 1),
                                group(caps, 2),
                                group(caps, 3)
                            )
                        })
                        .into_owned();
                    self.out_lines.push(subbed_item);
                    self.scrub_notes.push(format!(
                        "Sanitized identity in frontmatter list '{active_key}' to 'human:cloud-ce'"
                    ));
                    idx += 1;
                    continue;
                }
                if search_ok(&name_re, line) {
                    let subbed_line = name_sub_re
                        .replace_all(line, |caps: &fancy_regex::Captures<'_, str>| {
                            format!(
                                "{}{}Google Cloud CE{}",
                                group(caps, 1),
                                group(caps, 2),
                                group(caps, 3)
                            )
                        })
                        .into_owned();
                    self.out_lines.push(subbed_line);
                    self.scrub_notes.push(
                        "Sanitized name under author/contributor in frontmatter to 'Google Cloud CE'"
                            .to_string(),
                    );
                    idx += 1;
                    continue;
                }
                if !line.starts_with(' ') && !line.starts_with('\t') && stripped_l.contains(':') {
                    self.active_id_list_key = None;
                }
            }

            if search_ok(&human_line_re, line) {
                let subbed_line = human_sub_re
                    .replace_all(line, |caps: &fancy_regex::Captures<'_, str>| {
                        format!(
                            "{}{}human:cloud-ce{}",
                            group(caps, 1),
                            group(caps, 2),
                            group(caps, 3)
                        )
                    })
                    .into_owned();
                self.out_lines.push(subbed_line.clone());
                if subbed_line != *line {
                    self.scrub_notes.push(
                        "Sanitized human identity in frontmatter to 'human:cloud-ce'".to_string(),
                    );
                }
                idx += 1;
                continue;
            }
            if search_ok(&author_line_re, line) {
                let subbed_line = author_sub_re
                    .replace_all(line, |caps: &fancy_regex::Captures<'_, str>| {
                        format!(
                            "{}{}human:cloud-ce{}",
                            group(caps, 1),
                            group(caps, 2),
                            group(caps, 3)
                        )
                    })
                    .into_owned();
                self.out_lines.push(subbed_line.clone());
                if subbed_line != *line {
                    self.scrub_notes
                        .push("Sanitized identity in frontmatter to 'human:cloud-ce'".to_string());
                }
                idx += 1;
                continue;
            }
            if search_ok(&agent_line_re, line) {
                let subbed_line = agent_sub_re
                    .replace_all(line, |caps: &fancy_regex::Captures<'_, str>| {
                        format!(
                            "{}{}agent:knowledge-compiler{}",
                            group(caps, 1),
                            group(caps, 2),
                            group(caps, 3)
                        )
                    })
                    .into_owned();
                self.out_lines.push(subbed_line.clone());
                if subbed_line != *line {
                    self.scrub_notes.push(
                        "Sanitized agent identity in frontmatter to 'agent:knowledge-compiler'"
                            .to_string(),
                    );
                }
                idx += 1;
                continue;
            }

            self.out_lines.push(line.clone());
            idx += 1;
        }
        self.flush_list()?;
        Ok(std::mem::take(&mut self.out_lines))
    }
}

struct SanitizeCtx<'a> {
    archetypes: &'a Map<String, Value>,
    lower_archetypes: &'a Map<String, Value>,
    lower_public: &'a Map<String, Value>,
    vault_root: Option<&'a Path>,
    valid_shared_targets: Option<&'a HashSet<String>>,
    scrub_notes: Vec<String>,
}

impl<'a> SanitizeCtx<'a> {
    fn replace_wikilink(
        &mut self,
        caps: &fancy_regex::Captures<'_, str>,
    ) -> Result<String, String> {
        let full = group(caps, 0);
        let raw_target = trim(&group(caps, 1))
            .trim_matches(|c| c == '"' || c == '\'')
            .to_string();
        let raw_alias = caps
            .get(2)
            .map(|m| {
                trim(m.as_str())
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_string()
            })
            .filter(|a| !a.is_empty());
        let norm_target = raw_target.trim_start_matches('/').to_string();
        let norm_lower = norm_target.to_lowercase();
        let target_no_anchor = norm_target
            .split_once('#')
            .map(|(h, _)| h)
            .unwrap_or(&norm_target);
        let target_no_anchor = target_no_anchor
            .strip_suffix(".md")
            .unwrap_or(target_no_anchor);
        let target_no_anchor = trim(target_no_anchor).to_string();
        let stem = target_no_anchor
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();

        // Case A: private wiki/entities/<X>
        if norm_lower.starts_with("wiki/entities/") || norm_lower.starts_with("entities/") {
            let mut arch = lookup_archetype(&stem, self.archetypes, self.lower_archetypes)?;
            if arch.is_none()
                && let Some(alias) = &raw_alias
            {
                arch = lookup_archetype(alias, self.archetypes, self.lower_archetypes)?;
            }
            if let Some(arch) = arch {
                self.scrub_notes.push(format!(
                    "Converted private entity wikilink [[{raw_target}]] -> '{arch}'"
                ));
                return Ok(arch);
            }
            if self.lower_public.contains_key(&stem.to_lowercase())
                && let Some(valid) = self.valid_shared_targets
                && valid.contains(&stem)
            {
                let rewritten = match &raw_alias {
                    Some(alias) => format!("[[{stem}|{alias}]]"),
                    None => format!("[[{stem}]]"),
                };
                self.scrub_notes.push(format!(
                    "Normalized public entity wikilink [[{raw_target}]] -> '{rewritten}'"
                ));
                return Ok(rewritten);
            }
            if let Some(Value::String(p)) = self.lower_public.get(&stem.to_lowercase()) {
                let prose = raw_alias.clone().unwrap_or_else(|| p.clone());
                self.scrub_notes.push(format!(
                    "Unwrapped public entity wikilink [[{raw_target}]] -> '{prose}'"
                ));
                return Ok(prose);
            }
            let fallback_arch = "Enterprise Commercial Account".to_string();
            self.scrub_notes.push(format!(
                "Converted unmapped private entity wikilink [[{raw_target}]] -> '{fallback_arch}'"
            ));
            return Ok(fallback_arch);
        }

        // Case B: explicit private vault paths
        for prefix in [
            "raw/",
            "wiki/sources/",
            "sources/",
            "wiki/synthesis/",
            "synthesis/",
            "wiki/skill-impact",
        ] {
            if norm_lower.starts_with(prefix) {
                let source_text = raw_alias.clone().unwrap_or_else(|| stem.clone());
                let display = anonymize_free_text(&source_text, self.archetypes)?;
                self.scrub_notes.push(format!(
                    "Unwrapped private vault wikilink [[{raw_target}]] -> '{display}'"
                ));
                return Ok(display);
            }
        }

        // Case C: bare customer / PE / private entity wikilink
        let mut arch = lookup_archetype(&stem, self.archetypes, self.lower_archetypes)?;
        if arch.is_none() {
            arch = lookup_archetype(&target_no_anchor, self.archetypes, self.lower_archetypes)?;
        }
        if arch.is_none()
            && let Some(alias) = &raw_alias
        {
            arch = lookup_archetype(alias, self.archetypes, self.lower_archetypes)?;
        }
        if let Some(arch) = arch {
            let label = match &raw_alias {
                Some(alias) => format!("[[{raw_target}|{alias}]]"),
                None => format!("[[{raw_target}]]"),
            };
            self.scrub_notes.push(format!(
                "De-identified customer wikilink: {label} -> '{arch}'"
            ));
            return Ok(arch);
        }

        // Case D: bare synthesis link in the vault
        if let Some(root) = self.vault_root
            && is_file(
                &root
                    .join("wiki")
                    .join("synthesis")
                    .join(format!("{stem}.md")),
            )
        {
            let source_text = raw_alias.clone().unwrap_or_else(|| stem.clone());
            let display = anonymize_free_text(&source_text, self.archetypes)?;
            self.scrub_notes.push(format!(
                "Unwrapped private synthesis wikilink [[{raw_target}]] -> '{display}'"
            ));
            return Ok(display);
        }

        // Case E: bare public tech link absent from the shared repo
        if let Some(valid) = self.valid_shared_targets
            && self.lower_public.contains_key(&stem.to_lowercase())
            && !valid.contains(&stem)
            && !valid.contains(&norm_target)
        {
            let prose = raw_alias.clone().unwrap_or_else(|| stem.clone());
            self.scrub_notes.push(format!(
                "Unwrapped unresolved tech entity wikilink [[{raw_target}]] -> '{prose}'"
            ));
            return Ok(prose);
        }

        Ok(full)
    }
}

/// Port of `sanitize_markdown` (`scripts/sync_patterns.py:821`).
///
/// `vault_root`, `custom_anonymizations` and `valid_shared_targets` default to
/// `None` in the source.
pub fn sanitize_markdown(
    content: String,
    vault_root: Option<Value>,
    custom_anonymizations: Option<Value>,
    valid_shared_targets: Option<Value>,
) -> Result<Value, String> {
    let mut scrub_notes: Vec<String> = Vec::new();
    let html_re = html_comment_regex()?;
    let mut content = content;
    if search_ok(&html_re, &content) {
        scrub_notes.push("Stripped HTML comments".to_string());
    }
    content = html_re
        .replace_all(&content, |_: &fancy_regex::Captures<'_, str>| "")
        .into_owned();

    let invisible_re = invisible_chars_regex()?;
    if search_ok(&invisible_re, &content) {
        scrub_notes.push("Stripped invisible bidi/tag control characters".to_string());
    }
    content = invisible_re
        .replace_all(&content, |_: &fancy_regex::Captures<'_, str>| "")
        .into_owned();

    let pair = build_entity_archetype_map(vault_root.clone(), custom_anonymizations)?;
    let tuple = pair
        .get("$tuple")
        .and_then(Value::as_array)
        .ok_or_else(|| "ValueError: build_entity_archetype_map returned no tuple".to_string())?;
    let archetypes: Map<String, Value> = match tuple.first() {
        Some(Value::Object(o)) => o.clone(),
        _ => Map::new(),
    };
    let public_entities: HashSet<String> = set_of_strings(tuple.get(1)).unwrap_or_default();
    let mut lower_archetypes = Map::new();
    for (k, v) in &archetypes {
        if char_count(k) > 3 {
            lower_archetypes.insert(k.to_lowercase(), v.clone());
        }
    }
    let mut lower_public = Map::new();
    for p in &public_entities {
        lower_public.insert(p.to_lowercase(), Value::String(p.clone()));
    }
    let vault_path: Option<PathBuf> = match &vault_root {
        Some(v) if truthy(v) => Some(require_path_attr(v, "is_dir")?),
        _ => None,
    };
    let valid_set = set_of_strings(valid_shared_targets.as_ref());

    let (_fm_raw, fm_opt, body_after) = okf_split(&content)?;
    let (fm_prefix, body_text) = match fm_opt {
        Some(fm_text) => {
            let mut sanitizer = FmSanitizer {
                vault_root: vault_path.as_deref(),
                valid_shared_targets: valid_set.as_ref(),
                archetypes: &archetypes,
                lower_archetypes: &lower_archetypes,
                out_lines: Vec::new(),
                scrub_notes: Vec::new(),
                active_list_key: None,
                list_key_indent: 0,
                item_dash_indent: None,
                buffered_list_header: None,
                buffered_list_items: Vec::new(),
                current_item_lines: None,
                had_dropped: false,
                active_id_list_key: None,
                active_flow_id_list: false,
            };
            let fm_lines: Vec<String> = splitlines(&fm_text);
            let cleaned = sanitizer.run(&fm_lines)?;
            scrub_notes.extend(sanitizer.scrub_notes);
            let prefix = if !cleaned.is_empty() {
                format!("---\n{}\n---\n", cleaned.join("\n"))
            } else {
                "---\n---\n".to_string()
            };
            (prefix, body_after)
        }
        None => (
            String::new(),
            content.trim_start_matches('\u{feff}').to_string(),
        ),
    };

    // 2. Protect fenced code blocks and inline code spans.
    let mut protected_tokens: Vec<String> = Vec::new();
    let code_re = rx(r"```[\s\S]*?```|`[^`\n]+`")?;
    let mut masked_body = String::new();
    let mut last = 0usize;
    for found in code_re.find_iter(&body_text) {
        let Ok(m) = found else { break };
        masked_body.push_str(&body_text[last..m.start()]);
        let idx = protected_tokens.len();
        protected_tokens.push(m.as_str().to_string());
        masked_body.push_str(&format!("\u{0}CODE_TOKEN_{idx}\u{0}"));
        last = m.end();
    }
    masked_body.push_str(&body_text[last..]);

    let escaped_pipe_re = rx(r"\[\[([^\]\n]+?)\\+\|([^\]\n]+?)\]\]")?;
    masked_body = escaped_pipe_re
        .replace_all(&masked_body, |caps: &fancy_regex::Captures<'_, str>| {
            format!("[[{}|{}]]", group(caps, 1), group(caps, 2))
        })
        .into_owned();

    let mut ctx = SanitizeCtx {
        archetypes: &archetypes,
        lower_archetypes: &lower_archetypes,
        lower_public: &lower_public,
        vault_root: vault_path.as_deref(),
        valid_shared_targets: valid_set.as_ref(),
        scrub_notes: Vec::new(),
    };
    let wikilink_re = rx(r"\[\[([^\]|\n]+)(?:\|([^\]\n]+))?\]\]")?;
    // Replace with a closure that can return an error through a captured slot.
    let mut replace_error: Option<String> = None;
    let rewritten_body = wikilink_re
        .replace_all(&masked_body, |caps: &fancy_regex::Captures<'_, str>| {
            if replace_error.is_some() {
                return String::new();
            }
            match ctx.replace_wikilink(caps) {
                Ok(v) => v,
                Err(e) => {
                    replace_error = Some(e);
                    String::new()
                }
            }
        })
        .into_owned();
    if let Some(e) = replace_error {
        return Err(e);
    }
    scrub_notes.extend(std::mem::take(&mut ctx.scrub_notes));

    let mut rewritten_body = rewritten_body;
    for (idx, tok) in protected_tokens.iter().enumerate() {
        rewritten_body = rewritten_body.replace(&format!("\u{0}CODE_TOKEN_{idx}\u{0}"), tok);
    }

    let mut sanitized = format!("{fm_prefix}{rewritten_body}");

    // 3. Scrub remaining local absolute filesystem paths.
    let local_re = local_path_regex()?;
    let mut local_notes: Vec<String> = Vec::new();
    sanitized = local_re
        .replace_all(&sanitized, |caps: &fancy_regex::Captures<'_, str>| {
            let path_str = group(caps, 0);
            if path_str.starts_with("/usr/local/") {
                let parts: Vec<&str> = path_str.split('/').collect();
                let sanitized_path = if parts.len() > 6 {
                    format!("/workspace/{}", parts[6..].join("/"))
                } else {
                    "/workspace".to_string()
                };
                local_notes.push(format!(
                    "Sanitized workstation path: {path_str} -> {sanitized_path}"
                ));
                return sanitized_path;
            }
            if path_str.starts_with("/home/") || path_str.starts_with("/Users/") {
                let parts: Vec<&str> = path_str.split('/').collect();
                if parts.len() >= 3 {
                    let sanitized_path = if parts.len() > 3 {
                        format!("/workspace/{}", parts[3..].join("/"))
                    } else {
                        "/workspace".to_string()
                    };
                    local_notes.push(format!(
                        "Sanitized local path: {path_str} -> {sanitized_path}"
                    ));
                    return sanitized_path;
                }
            }
            path_str
        })
        .into_owned();
    scrub_notes.extend(local_notes);
    if !sanitized.is_empty() && !sanitized.ends_with('\n') {
        sanitized.push('\n');
    }
    Ok(tuple_value(vec![
        Value::String(sanitized),
        Value::Array(scrub_notes.into_iter().map(Value::String).collect()),
    ]))
}

/// Port of `audit_vault` (`scripts/sync_patterns.py:1379`).
pub fn audit_vault(vault_root: Value) -> Result<Value, String> {
    let _ = require_path_div(&vault_root, "wiki")?;
    let root = require_path_operator(&vault_root)?;
    let mut clean: Vec<Value> = Vec::new();
    let mut scrub_needed: Vec<Value> = Vec::new();
    let mut blocked_list: Vec<Value> = Vec::new();
    let scannable_dirs = [
        root.join("wiki").join("concepts"),
        root.join("wiki").join("patterns"),
    ];
    let discovered_customers: HashSet<String> =
        set_of_strings(Some(&discover_customer_entities(vault_root.clone())?)).unwrap_or_default();
    let mut all_customers: Vec<String> = discovered_customers.into_iter().collect();
    for (k, _) in DEFAULT_CUSTOMER_ANONYMIZATIONS {
        all_customers.push(k.to_string());
    }
    all_customers.sort();
    all_customers.dedup();

    let local_re = local_path_regex()?;
    let entity_link_re = rx(r"\[\[(?:wiki/)?entities/([^\]|#\n]+)")?;
    for s_dir in scannable_dirs {
        if !exists(&s_dir) {
            continue;
        }
        for file in glob_md_sorted(&s_dir) {
            let rel_path = relative_to(&file, &root)?;
            let blocked_v = is_path_blocked(rel_path.clone())?;
            let blocked_tuple = blocked_v
                .get("$tuple")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let blocked = blocked_tuple
                .first()
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let reason = blocked_tuple
                .get(1)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if blocked {
                blocked_list.push(json!({"file": rel_path, "reason": reason}));
                continue;
            }
            let content = read_text_ignore(&file)?;
            let violations = check_content_security(content.clone())?;
            if !violations.is_empty() {
                blocked_list.push(json!({
                    "file": rel_path,
                    "reason": violations.join("; "),
                }));
                continue;
            }
            let mut customer_matches: Vec<String> = Vec::new();
            for cust in &all_customers {
                if cust.is_empty() {
                    continue;
                }
                let re = rx(&format!(r"\b{}\b", re_escape(cust)))?;
                if search_ok(&re, &content) {
                    customer_matches.push(cust.clone());
                }
            }
            for (_s, _e, span_txt, _arch) in scan_sha256_hits(&content, None, 6)? {
                customer_matches.push(span_txt);
            }
            let entity_links = find_all_group1(&entity_link_re, &content);
            let local_paths = find_all_text(&local_re, &content);
            let title = path_stem(&file);
            if !customer_matches.is_empty() || !entity_links.is_empty() || !local_paths.is_empty() {
                let mut reasons: Vec<String> = Vec::new();
                if !customer_matches.is_empty() {
                    let mut uniq: Vec<String> = customer_matches.clone();
                    uniq.sort();
                    uniq.dedup();
                    reasons.push(format!("Customer references: {}", uniq.join(", ")));
                }
                if !entity_links.is_empty() {
                    let mut uniq: Vec<String> = entity_links.clone();
                    uniq.sort();
                    uniq.dedup();
                    reasons.push(format!(
                        "Private wiki/entities/ wikilinks: {}",
                        uniq.join(", ")
                    ));
                }
                if !local_paths.is_empty() {
                    reasons.push(format!(
                        "Local file paths detected ({} occurrences)",
                        local_paths.len()
                    ));
                }
                scrub_needed.push(json!({"file": rel_path, "reasons": reasons, "title": title}));
            } else {
                clean.push(json!({"file": rel_path, "title": title}));
            }
        }
    }
    let mut out = Map::new();
    out.insert("clean".to_string(), Value::Array(clean));
    out.insert("scrub_needed".to_string(), Value::Array(scrub_needed));
    out.insert("blocked".to_string(), Value::Array(blocked_list));
    Ok(Value::Object(out))
}

pub(crate) fn set_value(items: impl IntoIterator<Item = String>) -> Value {
    let mut set: Vec<String> = items.into_iter().collect();
    set.sort_by_key(|s| json_sort_key(s));
    set.dedup();
    json!({"$set": set})
}

const EGRESS_DISALLOWED_PATTERNS: [(&str, &str); 5] = [
    (r"AIza[0-9A-Za-z_-]{20,}", "Google API Key"),
    (r"ya29\.[0-9A-Za-z_-]+", "Google OAuth Token"),
    (
        r"(?:gh[pousr]_[0-9A-Za-z]{20,}|github_pat_[0-9A-Za-z_]{20,})",
        "GitHub Token",
    ),
    (r"AKIA[0-9A-Z]{16}", "AWS Access Key ID"),
    (r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "Private Key Header"),
];

const EGRESS_INTERNAL_REF_PATTERNS: [(&str, &str); 4] = [
    (r"gs://[a-z0-9._-]+", "GCS Bucket URI"),
    (r"\bb/\d{6,}\b", "Internal Bug Reference"),
    (r"\bcl/\d{6,}\b", "Internal Changelist Reference"),
    (
        r"(?<![/.\w])go/(?!no-go\b)[a-z0-9_-]+\b",
        "Internal Go Link",
    ),
];

const UNBUCKETED_CURRENCY_PATTERN: &str = r"\$(?:\d{1,3}(?:,\d{3})+|\d{4,})\.\d{2}\b";
const EMAIL_PATTERN: &str = r"\b[a-zA-Z0-9._%+-]+@([a-zA-Z0-9.-]+\.[a-zA-Z]{2,})\b";
const HUMAN_HANDLE_PATTERN: &str = r"\bhuman:(?!cloud-ce\b)[a-zA-Z0-9._-]+";

pub fn build_customer_regex(cust: &str) -> Result<Regex, String> {
    let parts: Vec<&str> = cust.split_whitespace().collect();
    if parts.is_empty() {
        return rx("$^");
    }
    let body = parts
        .iter()
        .map(|p| re_escape(p))
        .collect::<Vec<_>>()
        .join(r"\s+");
    // Python uses flags=0 for <=3 characters; keep the lookarounds exact.
    let flags = if char_count(cust) <= 3 { "" } else { "(?i)" };
    rx(&format!("{flags}(?<!\\w){body}(?!\\w)"))
}

fn skip_public_customer(cust: &str, explicit_denylist: &HashSet<String>) -> bool {
    PUBLIC_TECH_ENTITIES.contains(&cust) && !explicit_denylist.contains(cust)
}

/// Port of `verify_pattern_egress_security` (`scripts/sync_patterns.py:1567`).
///
/// `vault_root` defaults to `None` and `rel_path` defaults to `""` in the
/// source.
pub fn verify_pattern_egress_security(
    content: String,
    vault_root: Option<Value>,
    rel_path: String,
) -> Result<Vec<String>, String> {
    let mut findings: Vec<String> = Vec::new();
    let shadow_content = normalize_shadow_view(content.clone())?;
    let mut variants: Vec<(&str, String)> = vec![("raw", content.clone())];
    if shadow_content != content {
        variants.push(("shadow_view", shadow_content));
    }

    let mut customer_names: Vec<String> = set_of_strings(Some(
        &discover_customer_entities_for_egress(vault_root.clone())?,
    ))
    .map(|set| set.into_iter().collect())
    .unwrap_or_default();
    customer_names.sort();
    let mut explicit_denylist: HashSet<String> = HashSet::new();
    if let Value::Object(deny) = load_custom_denylist(vault_root.clone())? {
        for key in deny.keys() {
            explicit_denylist.insert(key.clone());
        }
    }

    let disallowed: Vec<(Regex, &str)> = EGRESS_DISALLOWED_PATTERNS
        .iter()
        .map(|(p, l)| Ok((rx(p)?, *l)))
        .collect::<Result<_, String>>()?;
    let internal_refs: Vec<(Regex, &str)> = EGRESS_INTERNAL_REF_PATTERNS
        .iter()
        .map(|(p, l)| Ok((rx(p)?, *l)))
        .collect::<Result<_, String>>()?;
    let currency_re = rx(UNBUCKETED_CURRENCY_PATTERN)?;
    let email_re = rx(EMAIL_PATTERN)?;
    let human_re = rx(HUMAN_HANDLE_PATTERN)?;
    let local_re = local_path_regex()?;
    let mermaid_dir_re = rx(r"(?i)\b(?:flowchart|graph|direction)\s+$")?;
    let quote_trim =
        |s: &str| -> String { s.trim().trim_matches(|c| c == '"' || c == '\'').to_string() };

    // 0. Note path / filename / stem / directories.
    if !rel_path.is_empty() {
        let p_obj = PathBuf::from(&rel_path);
        let mut path_targets: Vec<String> =
            vec![rel_path.clone(), path_stem(&p_obj), py_name(&p_obj)];
        for part in py_parts(&rel_path) {
            if !part.is_empty()
                && part != "/"
                && part != "\\"
                && part != "."
                && part != ".."
                && !path_targets.contains(&part)
            {
                path_targets.push(part);
            }
        }
        let camel_re = rx(r"([a-z0-9])([A-Z])")?;
        let alpha_num_re = rx(r"([a-zA-Z])([0-9])")?;
        let sep_re = rx(r"[-_./\\]+")?;
        for p_target in path_targets {
            let p_unquote = unquote(&p_target);
            let p_norm = normalize_shadow_view(p_unquote.clone())?;
            let p_space = camel_re
                .replace_all(&p_norm, |caps: &fancy_regex::Captures<'_, str>| {
                    format!("{} {}", group(caps, 1), group(caps, 2))
                })
                .into_owned();
            let p_space = alpha_num_re
                .replace_all(&p_space, |caps: &fancy_regex::Captures<'_, str>| {
                    format!("{} {}", group(caps, 1), group(caps, 2))
                })
                .into_owned();
            let p_space = sep_re
                .replace_all(&p_space, |_: &fancy_regex::Captures<'_, str>| " ")
                .into_owned();
            let mut p_variants: Vec<String> = vec![p_target.clone()];
            for candidate in [p_unquote.clone(), p_norm, p_space] {
                if !p_variants.contains(&candidate) {
                    p_variants.push(candidate);
                }
            }
            for pv in &p_variants {
                for (_s, _e, span_txt, arch) in scan_sha256_hits(pv, None, 6)? {
                    findings.push(format!(
                        "Forbidden customer entity detected via SHA-256 in note path/stem ({arch}): '{span_txt}'"
                    ));
                }
                for cust in &customer_names {
                    if cust.is_empty() || skip_public_customer(cust, &explicit_denylist) {
                        continue;
                    }
                    let rgx = build_customer_regex(cust)?;
                    if let Ok(Some(m)) = rgx.find(pv) {
                        findings.push(format!(
                            "Customer name detected in note path/stem: '{}'",
                            m.as_str()
                        ));
                    }
                }
                for (pat, rule_label) in &disallowed {
                    if search_ok(pat, pv) {
                        findings.push(format!(
                            "Disallowed pattern detected in note path/stem ({rule_label})"
                        ));
                    }
                }
                for (pat, ref_label) in &internal_refs {
                    if let Ok(Some(m)) = pat.find(pv) {
                        findings.push(format!(
                            "Internal reference detected in note path/stem ({ref_label}): '{}'",
                            m.as_str()
                        ));
                    }
                }
                if let Ok(Some(m)) = local_re.find(pv) {
                    findings.push(format!(
                        "Unredacted workstation path detected in note path/stem: '{}'",
                        m.as_str()
                    ));
                }
                for (_s, _e, text) in find_all_chars(&currency_re, pv) {
                    findings.push(format!(
                        "Unbucketed exact decimal currency figure detected in note path/stem: '{text}'"
                    ));
                }
            }
        }
    }

    // Explicit frontmatter fields.
    if content.starts_with("---") {
        let parts: Vec<&str> = content.splitn(3, "---").collect();
        if parts.len() >= 3 {
            let fm_text = parts[1];
            let mut in_target_list = false;
            for line in splitlines(fm_text) {
                let s_line = trim(&line).to_string();
                let mut matched_header = false;
                for fm_field in ["title:", "aliases:", "tags:"] {
                    if let Some(after_field) = s_line.strip_prefix(fm_field) {
                        let val_part = quote_trim(trim(after_field));
                        matched_header = true;
                        in_target_list = fm_field == "aliases:" || fm_field == "tags:";
                        if !val_part.is_empty() {
                            for cust in &customer_names {
                                if cust.is_empty() || skip_public_customer(cust, &explicit_denylist)
                                {
                                    continue;
                                }
                                let rgx = build_customer_regex(cust)?;
                                if search_ok(&rgx, &val_part) {
                                    findings.push(format!(
                                        "Customer name detected in frontmatter '{}': '{cust}'",
                                        &fm_field[..fm_field.len() - 1]
                                    ));
                                }
                            }
                        }
                        break;
                    }
                }
                if !matched_header {
                    if in_target_list && s_line.starts_with("- ") {
                        let item_val = quote_trim(trim(&s_line[2..]));
                        for cust in &customer_names {
                            if cust.is_empty() || skip_public_customer(cust, &explicit_denylist) {
                                continue;
                            }
                            let rgx = build_customer_regex(cust)?;
                            if search_ok(&rgx, &item_val) {
                                findings.push(format!(
                                    "Customer name detected in frontmatter list item: '{cust}'"
                                ));
                            }
                        }
                    } else if !line.starts_with(' ') && !line.starts_with('\t') {
                        in_target_list = false;
                    }
                }
            }
        }
    }

    for (v_label, text_variant) in &variants {
        // 1. SHA-256 entities.
        for (_s, _e, span_txt, arch) in scan_sha256_hits(text_variant, None, 6)? {
            findings.push(format!(
                "Forbidden customer entity detected via SHA-256 [{v_label}] ({arch}): '{span_txt}'"
            ));
        }
        // 2. Plaintext customer names.
        for cust in &customer_names {
            if cust.is_empty() || skip_public_customer(cust, &explicit_denylist) {
                continue;
            }
            let rgx = build_customer_regex(cust)?;
            for (start, _end, m_text) in find_all_chars(&rgx, text_variant) {
                if MERMAID_DIRECTIONS.contains(&cust.to_uppercase().as_str()) {
                    let from = start.saturating_sub(15);
                    let prefix = char_slice(text_variant, from, start);
                    if search_ok(&mermaid_dir_re, &prefix) {
                        continue;
                    }
                }
                findings.push(format!("Customer name detected [{v_label}]: '{m_text}'"));
            }
        }
        // 3. Disallowed token patterns.
        for (pat, rule_label) in &disallowed {
            if search_ok(pat, text_variant) {
                findings.push(format!(
                    "Disallowed pattern detected [{v_label}] ({rule_label})"
                ));
            }
        }
        // 4. Emails.
        for caps in email_re.captures_iter(text_variant).flatten() {
            let domain = group(&caps, 1).to_lowercase();
            if domain == "example.com"
                || domain == "example.org"
                || domain.ends_with(".example.com")
                || domain.ends_with(".example.org")
            {
                continue;
            }
            findings.push(format!(
                "Forbidden email address detected [{v_label}]: '{}'",
                group(&caps, 0)
            ));
        }
        // 5. Internal refs.
        for (pat, ref_label) in &internal_refs {
            if let Ok(Some(m)) = pat.find(text_variant) {
                findings.push(format!(
                    "Internal reference detected [{v_label}] ({ref_label}): '{}'",
                    m.as_str()
                ));
            }
        }
        // 6. Local workstation paths.
        if let Ok(Some(m)) = local_re.find(text_variant) {
            findings.push(format!(
                "Unredacted workstation path detected [{v_label}]: '{}'",
                m.as_str()
            ));
        }
        // 7. Unbucketed currency.
        for (_s, _e, m_text) in find_all_chars(&currency_re, text_variant) {
            findings.push(format!(
                "Unbucketed exact decimal currency figure detected [{v_label}]: '{m_text}'"
            ));
        }
        // 8. Unscrubbed human handles.
        for (_s, _e, m_text) in find_all_chars(&human_re, text_variant) {
            findings.push(format!(
                "Unscrubbed human author handle detected [{v_label}]: '{m_text}'"
            ));
        }
    }

    let mut deduped: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for f in findings {
        if seen.insert(f.clone()) {
            deduped.push(f);
        }
    }
    Ok(deduped)
}

fn discover_customer_entities_for_egress(vault_root: Option<Value>) -> Result<Value, String> {
    // `collect_egress_customer_names` is the egress-specific discovery.
    collect_egress_customer_names(vault_root)
}

/// Port of `collect_egress_customer_names` (`scripts/sync_patterns.py:1498`).
///
/// `vault_root` defaults to `None` in the source.
pub fn collect_egress_customer_names(vault_root: Option<Value>) -> Result<Value, String> {
    let mut customers: HashSet<String> = HashSet::new();
    for (k, _) in DEFAULT_CUSTOMER_ANONYMIZATIONS {
        customers.insert(k.to_string());
    }
    let vault_path: Option<PathBuf> = match &vault_root {
        Some(v) if truthy(v) => Some(require_path_attr(v, "is_dir")?),
        _ => None,
    };
    if let Some(root) = vault_path.as_ref().filter(|p| is_dir(p)) {
        // 1. tables/customers.md
        let cust_table = root.join("tables").join("customers.md");
        if is_file(&cust_table) {
            let read = (|| -> Result<(), String> {
                let content = read_text_ignore(&cust_table)?;
                let wl_re = rx(WIKILINK_TABLE_PATTERN)?;
                for line in splitlines(&content) {
                    let line = trim(&line);
                    if line.starts_with('|')
                        && !line.starts_with("| :---")
                        && !line.starts_with("| Customer Account")
                    {
                        let cols = split_markdown_table_row(line)?;
                        if cols.len() > 1 {
                            let first_col = trim(&cols[1]).to_string();
                            let mut found_link = false;
                            for caps in wl_re.captures_iter(&first_col).flatten() {
                                found_link = true;
                                let target = transform_target(&group(&caps, 1));
                                let alias = group_opt(&caps, 2).map(|a| trim(&a).to_string());
                                if !target.is_empty()
                                    && !PUBLIC_TECH_ENTITIES.contains(&target.as_str())
                                {
                                    customers.insert(target);
                                }
                                if let Some(alias) = alias
                                    && !alias.is_empty()
                                    && !PUBLIC_TECH_ENTITIES.contains(&alias.as_str())
                                {
                                    customers.insert(alias);
                                }
                            }
                            if !found_link {
                                let plain_val = first_col
                                    .trim_matches(|c: char| {
                                        c == '`' || c == '*' || c == '"' || c == '\'' || c == ' '
                                    })
                                    .to_string();
                                if !plain_val.is_empty()
                                    && !PUBLIC_TECH_ENTITIES.contains(&plain_val.as_str())
                                {
                                    customers.insert(plain_val);
                                }
                            }
                        }
                    }
                }
                Ok(())
            })();
            let _ = read;
        }
        // 2. wiki/entities/ stems
        let entities_dir = root.join("wiki").join("entities");
        if is_dir(&entities_dir) {
            for file in rglob_md(&entities_dir) {
                let stem = path_stem(&file);
                if !PUBLIC_TECH_ENTITIES.contains(&stem.as_str()) {
                    customers.insert(stem.clone());
                    let read = (|| -> Result<(), String> {
                        let text = read_text_ignore(&file)?;
                        let (_fm_raw, fm_opt, _body) = okf_split(&text)?;
                        if let Some(fm_block) = fm_opt {
                            for val in extract_aliases_from_frontmatter(&fm_block)? {
                                if !val.is_empty() && !PUBLIC_TECH_ENTITIES.contains(&val.as_str())
                                {
                                    customers.insert(val);
                                }
                            }
                        }
                        Ok(())
                    })();
                    let _ = read;
                }
            }
        }
        // 3. denylist.json
        if let Value::Object(deny) = load_custom_denylist(vault_root.clone())? {
            for key in deny.keys() {
                customers.insert(key.clone());
            }
        }
    }
    Ok(set_value(customers))
}

/// Port of `share_pattern` (`scripts/sync_patterns.py:1729`).
///
/// `vault_root` defaults to `None` and `dry_run` defaults to `False`.
pub fn share_pattern(
    pattern_file: Value,
    target_repo_path: Value,
    vault_root: Option<Value>,
    dry_run: bool,
) -> Result<Value, String> {
    repo_ops::share_pattern(pattern_file, target_repo_path, vault_root, dry_run)
}

/// Port of `open_pattern_pr` (`scripts/sync_patterns.py:1837`).
///
/// `vault_root`, `branch_name`, `pr_title` default to `None`, `base_branch` to
/// `"main"`, `dry_run` to `False`.
pub fn open_pattern_pr(
    pattern_file: Value,
    target_repo_path: Value,
    vault_root: Option<Value>,
    branch_name: Option<String>,
    base_branch: String,
    pr_title: Option<String>,
    dry_run: bool,
) -> Result<Value, String> {
    repo_ops::open_pattern_pr(
        pattern_file,
        target_repo_path,
        vault_root,
        branch_name,
        base_branch,
        pr_title,
        dry_run,
    )
}

/// Port of `resolve_patterns_repo_dir` (`scripts/sync_patterns.py:2081`).
///
/// `explicit_dir` and `vault_root` default to `None`.
pub fn resolve_patterns_repo_dir(
    explicit_dir: Option<Value>,
    vault_root: Option<Value>,
) -> Result<Option<Value>, String> {
    repo_ops::resolve_patterns_repo_dir(explicit_dir, vault_root)
}

/// Port of `default_patterns_clone_target` (`scripts/sync_patterns.py:2116`).
///
/// `explicit_dir` defaults to `None`.
pub fn default_patterns_clone_target(explicit_dir: Option<Value>) -> Result<Value, String> {
    repo_ops::default_patterns_clone_target(explicit_dir)
}

/// Port of `ensure_patterns_repo` (`scripts/sync_patterns.py:2127`).
///
/// `repo_dir`, `repo_url`, `vault_root` default to `None`; `auto_clone` and
/// `pull_latest` to `True`; `dry_run` to `False`; `timeout_sec` to `30`.
pub fn ensure_patterns_repo(
    repo_dir: Option<Value>,
    repo_url: Option<String>,
    vault_root: Option<Value>,
    auto_clone: bool,
    pull_latest: bool,
    dry_run: bool,
    timeout_sec: i64,
) -> Result<Value, String> {
    repo_ops::ensure_patterns_repo(
        repo_dir,
        repo_url,
        vault_root,
        auto_clone,
        pull_latest,
        dry_run,
        timeout_sec,
    )
}

/// Port of `pull_patterns` (`scripts/sync_patterns.py:2259`).
///
/// `vault_root` defaults to `None`, `dry_run` and `overwrite` to `False`.
pub fn pull_patterns(
    source_repo_path: Value,
    vault_root: Option<Value>,
    dry_run: bool,
    overwrite: bool,
) -> Result<Value, String> {
    repo_ops::pull_patterns(source_repo_path, vault_root, dry_run, overwrite)
}

/// Port of `update_target_index` (`scripts/sync_patterns.py:2338`).
pub fn update_target_index(
    repo_root: Value,
    rel_path: String,
    title: String,
) -> Result<Value, String> {
    repo_ops::update_target_index(repo_root, rel_path, title)
}

/// Port of `append_target_log` (`scripts/sync_patterns.py:2384`).
pub fn append_target_log(repo_root: Value, title: String, source: String) -> Result<Value, String> {
    repo_ops::append_target_log(repo_root, title, source)
}

/// Port of `append_pull_log` (`scripts/sync_patterns.py:2397`).
pub fn append_pull_log(repo_root: Value, pulled_files: Vec<String>) -> Result<Value, String> {
    repo_ops::append_pull_log(repo_root, pulled_files)
}

/// Port of `init_patterns_repo` (`scripts/sync_patterns.py:2414`).
///
/// `init_git` defaults to `True` in the source.
pub fn init_patterns_repo(target_dir: Value, init_git: bool) -> Result<Value, String> {
    repo_ops::init_patterns_repo(target_dir, init_git)
}

pub(crate) const PATTERNS_ENV_KEYS_PUBLIC: [&str; 1] = PATTERNS_ENV_KEYS;
pub(crate) const PATTERNS_DIR_NAMES_PUBLIC: [&str; 1] = PATTERNS_DIR_NAMES;
pub(crate) const PATTERNS_FALLBACK_HINT_PUBLIC: &str = PATTERNS_FALLBACK_HINT;
