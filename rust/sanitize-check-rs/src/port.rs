//! The Rust port of `scripts/sanitize_check.py`.
//!
//! This is the strict semantic DLP / air-gap / link-integrity scanner for shared
//! OKF pattern repositories. The privacy engine (entity archetypes, SHA-256
//! entity maps, private frontmatter items) comes from `sync-patterns-rs`, the
//! OKF YAML helpers from `okf-rs`, and the path/text helpers from
//! `kc-vault-shared`. Python's `re` patterns use lookaround and
//! backreferences, so the port uses `fancy-regex` and converts match offsets
//! to character indices only where Python slices strings.
//!
//! `main` stays Python: the shadow module re-exports the original.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use fancy_regex::{Captures, Regex, RegexBuilder};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

use kc_vault_shared::pypath::{
    marker_path, path_from_any, path_marker, py_expanduser, py_parts, py_resolve, py_type_name,
};
use kc_vault_shared::pytext::{py_splitlines, py_strip};

fn trim(s: &str) -> &str {
    py_strip(s)
}

const STRICT_ENTITY_PATTERNS: [(&str, &str); 4] = [
    (r"\bAcmeCorp\b", "Synthetic customer name 'AcmeCorp'"),
    (r"\bNorthwind\b", "Synthetic customer name 'Northwind'"),
    (r"\bContoso\b", "Synthetic customer name 'Contoso'"),
    (r"\bFabrikam\b", "Synthetic customer name 'Fabrikam'"),
];

const STRICT_INFRA_PATTERNS: [(&str, &str); 1] = [(
    r"docs\.google\.com/(?:spreadsheets|document)/d/[a-zA-Z0-9_-]{20,}",
    "Private Google Docs/Sheets URL",
)];

const WORKSTATION_AND_IDENTITY_PATTERNS: [(&str, &str); 4] = [
    (
        r"/usr/local/[a-zA-Z0-9._-]+/home/[a-zA-Z0-9._-]+",
        "Workstation home path",
    ),
    (r"/home/[a-zA-Z0-9._-]+", "Local Linux /home/<user> path"),
    (
        r"/(?:Users|users)/[a-zA-Z0-9._-]+",
        "Local macOS /Users/<user> path",
    ),
    (
        r#"\bhuman:(?!(?:cloud-ce|ce-name|author)\b)[a-zA-Z0-9._-]+\b"#,
        "Personal frontmatter verifier handle",
    ),
];

const SYNTHETIC_AWS_ACCOUNT_ALLOWLIST: [&str; 8] = [
    "000000000000",
    "111111111111",
    "111122223333",
    "222233334444",
    "333344445555",
    "444455556666",
    "999988887777",
    "123456789012",
];

const ALLOWED_OKF_STATUSES: [&str; 4] = ["stable", "draft", "deprecated", "proposed"];
const REQUIRED_OKF_KEYS: [&str; 6] = ["title", "type", "status", "tags", "created", "updated"];
const PRIVATE_VAULT_LINK_PREFIXES: [&str; 5] = [
    "raw/",
    "wiki/entities/",
    "wiki/sources/",
    "wiki/synthesis/",
    "wiki/skill-impact",
];

const DEFAULT_CUSTOMER_ANONYMIZATIONS: [&str; 4] = ["AcmeCorp", "Northwind", "Contoso", "Fabrikam"];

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

const BLOCKED_KEYWORD_PATTERNS: [&str; 7] = [
    r"\bPerformance & Business Impact\b",
    r"\bperformance rating\b",
    r"\bpromo packet\b",
    r"\bbase salary\b",
    r"\b(?:total|base|executive|employee|annual|target)\s+compensation\b",
    r"\bpeer bonus\b",
    r"\bdiscretionary bonus\b",
];

/// Port of `normalize_shadow_view` (`scripts/sanitize_check.py:48`).
pub fn normalize_shadow_view(text: String) -> Result<String, String> {
    let norm: String = text.nfkc().collect();
    let no_comments = regex_replace(&rx(r"<!--[\s\S]*?-->")?, &norm, |_: &Captures<'_, str>| {
        String::new()
    });
    Ok(regex_replace(
        &rx(
            "[\u{00ad}\u{034f}\u{061c}\u{180e}\u{200b}-\u{200f}\u{202a}-\u{202e}\u{2060}-\u{2069}\u{feff}\u{e0000}-\u{e007f}]",
        )?,
        &no_comments,
        |_: &Captures<'_, str>| String::new(),
    ))
}

/// Port of `collect_repo_link_targets` (`scripts/sanitize_check.py:186`).
pub fn collect_repo_link_targets(repo_root: Value) -> Result<Value, String> {
    let root = require_path_attr(&repo_root, "is_dir")?;
    collect_repo_link_targets_inner(&root)
}

fn collect_repo_link_targets_inner(repo_root: &Path) -> Result<Value, String> {
    let mut valid: HashSet<String> = HashSet::new();
    if !is_dir(repo_root) {
        return Ok(set_value(valid));
    }

    for md in walk_md(&repo_root.join("wiki"), true)? {
        let rel = relative_to_display(&md, repo_root)?;
        valid.insert(rel.clone());
        valid.insert(rel.strip_suffix(".md").unwrap_or(&rel).to_string());
        valid.insert(file_name(&md));
        valid.insert(file_stem(&md));
        let txt = read_text_ignore(&md)?;
        let (fm, _errors) = parse_frontmatter_stdlib(&txt)?;
        if let Some(data) = fm
            && let Some(Value::String(title)) = data.get("title")
        {
            valid.insert(trim(title).to_string());
        }
    }

    for root_doc in ["index.md", "GEMINI.md", "README.md", "log.md"] {
        if is_file(&repo_root.join(root_doc)) {
            valid.insert(root_doc.to_string());
            valid.insert(root_doc.strip_suffix(".md").unwrap_or(root_doc).to_string());
        }
    }

    Ok(set_value(valid))
}

fn resolve_entity_archetype(
    stem: &str,
    alias: Option<&str>,
    archetypes: &Map<String, Value>,
    lower_archetypes: &Map<String, Value>,
) -> Result<Option<String>, String> {
    for cand in [Some(stem), alias] {
        let Some(cand) = cand else { continue };
        let clean = trim(cand).to_string();
        if clean.is_empty() {
            continue;
        }
        if let Some(Value::String(v)) = archetypes.get(&clean) {
            return Ok(Some(v.clone()));
        }
        if clean.chars().count() > 3
            && let Some(Value::String(v)) = lower_archetypes.get(&clean.to_lowercase())
        {
            return Ok(Some(v.clone()));
        }
        if let Some(sha_arch) =
            sync_patterns_rs::port::lookup_sha256_archetype(clean.clone(), None)?
        {
            return Ok(Some(sha_arch));
        }
    }
    Ok(None)
}

type ArchetypeMaps = (
    Map<String, Value>,
    Map<String, Value>,
    HashMap<String, String>,
);

fn archetype_parts(vault_root: &Option<Value>) -> Result<ArchetypeMaps, String> {
    let built = sync_patterns_rs::port::build_entity_archetype_map(vault_root.clone(), None)?;
    let (arch_val, pub_val) = tuple_parts(&built);
    let archetypes = match arch_val {
        Value::Object(o) => o,
        _ => Map::new(),
    };
    let mut lower_archetypes: Map<String, Value> = Map::new();
    for (k, v) in &archetypes {
        if k.chars().count() > 3 {
            lower_archetypes.insert(k.to_lowercase(), v.clone());
        }
    }
    let mut lower_public: HashMap<String, String> = HashMap::new();
    if let Some(items) = set_items(&pub_val) {
        for p in items {
            lower_public.insert(p.to_lowercase(), p);
        }
    }
    Ok((archetypes, lower_archetypes, lower_public))
}

/// Port of `detect_private_entity_wikilinks` (`scripts/sanitize_check.py:232`).
///
/// `vault_root` and `valid_targets` default to `None` in the source.
pub fn detect_private_entity_wikilinks(
    content: Value,
    vault_root: Option<Value>,
    valid_targets: Option<Value>,
) -> Result<Vec<Value>, String> {
    let content = require_str_attr(&content, "splitlines")?;
    detect_private_entity_wikilinks_str(&content, vault_root, valid_targets.as_ref())
}

fn detect_private_entity_wikilinks_str(
    content: &str,
    vault_root: Option<Value>,
    valid_targets: Option<&Value>,
) -> Result<Vec<Value>, String> {
    let (archetypes, lower_archetypes, lower_public) = archetype_parts(&vault_root)?;

    let mut findings: Vec<Value> = Vec::new();
    let mut in_fence = false;
    let code_re = rx(r"`[^`\n]+`")?;
    let escaped_pipe_re = rx(r"\[\[([^\]\n]+?)\\+\|([^\]\n]+?)\]\]")?;
    let wikilink_re = rx(r"\[\[([^\]|#\n]+)(?:#[^\]|\n]*)?(?:\|([^\]\n]+))?\]\]")?;

    for (line_no, raw_line) in py_splitlines(content).iter().enumerate() {
        let line_no = line_no + 1;
        let stripped = trim(raw_line);
        if stripped.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }

        let line_no_code = regex_replace(&code_re, raw_line, |_: &Captures<'_, str>| String::new());
        let line_norm = regex_replace(
            &escaped_pipe_re,
            &line_no_code,
            |caps: &Captures<'_, str>| format!("[[{}|{}]]", group(caps, 1), group(caps, 2)),
        );

        for caps in wikilink_re.captures_iter(&line_norm).flatten() {
            let raw_target = unquote(&group(&caps, 1));
            let raw_alias_val = group(&caps, 2);
            let raw_alias = if raw_alias_val.is_empty() {
                None
            } else {
                Some(unquote(&raw_alias_val))
            };
            if raw_target.is_empty()
                || raw_target.starts_with("http://")
                || raw_target.starts_with("https://")
                || raw_target.starts_with("file:")
            {
                continue;
            }

            let norm_target = raw_target.trim_start_matches('/').to_string();
            let norm_lower = norm_target.to_lowercase();
            let stem = norm_target
                .strip_suffix(".md")
                .unwrap_or(&norm_target)
                .rsplit('/')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let full = group(&caps, 0);

            if norm_lower.starts_with("wiki/entities/") || norm_lower.starts_with("entities/") {
                let arch = resolve_entity_archetype(
                    &stem,
                    raw_alias.as_deref(),
                    &archetypes,
                    &lower_archetypes,
                )?;
                let (suggested, kind) = if let Some(arch) = arch {
                    (arch, "private_customer_entity")
                } else if let Some(public) = lower_public.get(&stem.to_lowercase()) {
                    let in_valid = match valid_targets {
                        Some(v) if truthy(v) => target_contains(v, &stem)?,
                        _ => false,
                    };
                    let suggested = if in_valid {
                        format!("[[{stem}]]")
                    } else {
                        raw_alias.clone().unwrap_or_else(|| public.clone())
                    };
                    (suggested, "public_tech_entity_path")
                } else {
                    (
                        "Enterprise Commercial Account".to_string(),
                        "unmapped_private_entity",
                    )
                };
                findings.push(json!({
                    "line": line_no,
                    "wikilink": full,
                    "target": raw_target,
                    "suggested_archetype": suggested,
                    "kind": kind,
                }));
                continue;
            }

            if let Some(arch) = resolve_entity_archetype(
                &stem,
                raw_alias.as_deref(),
                &archetypes,
                &lower_archetypes,
            )? {
                findings.push(json!({
                    "line": line_no,
                    "wikilink": full,
                    "target": raw_target,
                    "suggested_archetype": arch,
                    "kind": "bare_customer_entity",
                }));
            }
        }
    }

    Ok(findings)
}

fn scrub_free_text(txt: &str, archetypes: &Map<String, Value>) -> Result<String, String> {
    let mut out = txt.to_string();
    let mut names: Vec<&String> = archetypes.keys().collect();
    names.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    for name in names {
        let replacement = match archetypes.get(name) {
            Some(Value::String(v)) => v.clone(),
            Some(v) => py_str(v),
            None => continue,
        };
        let pattern = format!(r"\b{}\b", re_escape(name));
        let re = if name.chars().count() <= 3 {
            rx(&pattern)?
        } else {
            rxi(&pattern)?
        };
        out = regex_replace(&re, &out, |_: &Captures<'_, str>| replacement.clone());
    }
    let sha_hits = sync_patterns_rs::port::scan_sha256_entities_in_text(out.clone(), None, 6)?;
    let mut hits: Vec<(usize, usize, String)> = Vec::new();
    for item in &sha_hits {
        let parts = tuple_vec(item);
        if parts.len() >= 4 {
            let s = value_to_int(&parts[0]);
            let e = value_to_int(&parts[1]);
            let arch = value_str(&parts[3]);
            if s >= 0 && e >= s {
                hits.push((s as usize, e as usize, arch));
            }
        }
    }
    for (start_off, end_off, arch) in hits.into_iter().rev() {
        let sb = char_to_byte(&out, start_off);
        let eb = char_to_byte(&out, end_off);
        if sb <= eb && eb <= out.len() {
            out = format!("{}{}{}", &out[..sb], arch, &out[eb..]);
        }
    }
    Ok(out)
}

fn scrub_human_handle_line(fl: &str, conversions: &mut Vec<Value>) -> Result<String, String> {
    let quoted_re = rx(r#"(["\'])human:([^"\'\n]+)\1"#)?;
    let mut owned = fl.to_string();
    owned = regex_replace(&quoted_re, &owned, |caps: &Captures<'_, str>| {
        let handle = trim(&group(caps, 2)).to_string();
        if handle == "cloud-ce" || handle == "ce-name" || handle == "author" {
            return group(caps, 0);
        }
        conversions.push(json!({
            "original": trim(fl),
            "replacement": "human:cloud-ce",
            "kind": "frontmatter_verifier",
        }));
        format!("{}human:cloud-ce{}", group(caps, 1), group(caps, 1))
    });
    let unquoted_re = rx(r"\bhuman:([a-zA-Z0-9._-]+)")?;
    owned = regex_replace(&unquoted_re, &owned, |caps: &Captures<'_, str>| {
        let handle = group(caps, 1);
        if handle == "cloud-ce" || handle == "ce-name" || handle == "author" {
            return group(caps, 0);
        }
        conversions.push(json!({
            "original": trim(fl),
            "replacement": "human:cloud-ce",
            "kind": "frontmatter_verifier",
        }));
        "human:cloud-ce".to_string()
    });
    Ok(owned)
}

/// Port of `rewrite_private_entity_wikilinks` (`scripts/sanitize_check.py:309`).
///
/// `vault_root` and `valid_targets` default to `None` in the source.
pub fn rewrite_private_entity_wikilinks(
    content: Value,
    vault_root: Option<Value>,
    valid_targets: Option<Value>,
) -> Result<Value, String> {
    let content = require_str_attr(&content, "startswith")?;
    let (text, conversions) =
        rewrite_private_entity_wikilinks_str(&content, vault_root, valid_targets.as_ref())?;
    Ok(json!({"$tuple": [text, Value::Array(conversions)]}))
}

fn rewrite_private_entity_wikilinks_str(
    content: &str,
    vault_root: Option<Value>,
    valid_targets: Option<&Value>,
) -> Result<(String, Vec<Value>), String> {
    let (archetypes, lower_archetypes, lower_public) = archetype_parts(&vault_root)?;
    let mut conversions: Vec<Value> = Vec::new();

    let (fm_raw, fm_opt, body_after) = split_frontmatter_raw(content);
    let mut fm_prefix = String::new();
    let mut body_text = content.to_string();
    if let Some(fm_text) = fm_opt {
        let fm_lines = py_splitlines(&fm_text);
        let mut cleaned_fm: Vec<String> = Vec::new();
        let mut active_key: Option<String> = None;
        let mut list_key_indent: usize = 0;
        let mut item_dash_indent: Option<usize> = None;
        let mut buf_header: Option<String> = None;
        let mut buf_items: Vec<String> = Vec::new();
        let mut cur_item_lines: Option<Vec<String>> = None;
        let mut had_dropped = false;

        let mut list_keys: Vec<String> = vec!["sources".to_string()];
        list_keys.extend(EPISTEMIC_FRONTMATTER_KEYS.iter().map(|s| s.to_string()));
        let list_key_pattern = format!(
            "^({}):(.*)$",
            list_keys
                .iter()
                .map(|k| re_escape(k))
                .collect::<Vec<_>>()
                .join("|")
        );
        let list_key_re = rx(&list_key_pattern)?;
        let dash_line_re = rx(r"^[ \t]*-(?:\s+.*|\s*)$")?;
        let dash_re = rx(r"^[ \t]*-(?:\s+(.*)|\s*)$")?;

        let flush_item = |cur: &mut Option<Vec<String>>,
                          had_dropped: &mut bool,
                          buf_items: &mut Vec<String>,
                          active_key: &Option<String>,
                          conversions: &mut Vec<Value>|
         -> Result<(), String> {
            let Some(lines) = cur.clone() else {
                return Ok(());
            };
            if lines.is_empty() {
                *cur = None;
                return Ok(());
            }
            let private = sync_patterns_rs::port::is_private_frontmatter_item_block(
                lines.clone(),
                Value::Object(archetypes.clone()),
                Value::Object(lower_archetypes.clone()),
                vault_root.clone(),
                valid_targets.cloned(),
            )?;
            if private {
                *had_dropped = true;
                let key = active_key.clone().unwrap_or_default();
                conversions.push(json!({
                    "original": trim(&lines[0]),
                    "replacement": "<pruned private frontmatter link>",
                    "kind": format!("frontmatter_{key}"),
                }));
            } else {
                for il in &lines {
                    buf_items.push(scrub_human_handle_line(il, conversions)?);
                }
            }
            *cur = None;
            Ok(())
        };

        let flush_fm = |active_key: &mut Option<String>,
                        list_key_indent: &mut usize,
                        item_dash_indent: &mut Option<usize>,
                        buf_header: &mut Option<String>,
                        buf_items: &mut Vec<String>,
                        cur_item_lines: &mut Option<Vec<String>>,
                        had_dropped: &mut bool,
                        cleaned_fm: &mut Vec<String>,
                        conversions: &mut Vec<Value>|
         -> Result<(), String> {
            flush_item(
                cur_item_lines,
                had_dropped,
                buf_items,
                active_key,
                conversions,
            )?;
            let (Some(key), Some(header)) = (active_key.clone(), buf_header.clone()) else {
                return Ok(());
            };
            if key == "sources" {
                if !buf_items.is_empty() {
                    cleaned_fm.push(header);
                    cleaned_fm.extend(buf_items.iter().cloned());
                } else if *had_dropped {
                    cleaned_fm.push("sources: []".to_string());
                } else {
                    cleaned_fm.push(header);
                }
            } else if !buf_items.is_empty() {
                cleaned_fm.push(header);
                cleaned_fm.extend(buf_items.iter().cloned());
            }
            *active_key = None;
            *list_key_indent = 0;
            *item_dash_indent = None;
            *buf_header = None;
            buf_items.clear();
            *had_dropped = false;
            Ok(())
        };

        let mut idx = 0usize;
        let n_fm = fm_lines.len();
        while idx < n_fm {
            let fl = fm_lines[idx].clone();
            let s_fl = trim(&fl).to_string();
            let line_indent = fl.len() - fl.trim_start_matches(' ').len();

            if active_key.is_some() {
                if s_fl.is_empty() {
                    let mut peek_idx = idx + 1;
                    while peek_idx < n_fm && trim(&fm_lines[peek_idx]).is_empty() {
                        peek_idx += 1;
                    }
                    if peek_idx < n_fm
                        && cur_item_lines.is_some()
                        && let Some(dash_indent) = item_dash_indent
                    {
                        let p_line = &fm_lines[peek_idx];
                        let p_indent = p_line.len() - p_line.trim_start_matches(' ').len();
                        let p_dash = search_ok(&dash_line_re, p_line);
                        if p_indent > dash_indent || (p_dash && p_indent == dash_indent) {
                            if p_indent > dash_indent
                                && !p_dash
                                && let Some(cur) = cur_item_lines.as_mut()
                            {
                                cur.push(fl);
                            }
                            idx += 1;
                            continue;
                        }
                    }
                    flush_fm(
                        &mut active_key,
                        &mut list_key_indent,
                        &mut item_dash_indent,
                        &mut buf_header,
                        &mut buf_items,
                        &mut cur_item_lines,
                        &mut had_dropped,
                        &mut cleaned_fm,
                        &mut conversions,
                    )?;
                    cleaned_fm.push(fl);
                    idx += 1;
                    continue;
                }

                if s_fl.starts_with('#') {
                    if cur_item_lines.is_some()
                        && item_dash_indent.is_some()
                        && line_indent > item_dash_indent.unwrap_or(0)
                    {
                        if let Some(cur) = cur_item_lines.as_mut() {
                            cur.push(fl);
                        }
                    } else if item_dash_indent.is_none()
                        || line_indent >= item_dash_indent.unwrap_or(0)
                    {
                        flush_item(
                            &mut cur_item_lines,
                            &mut had_dropped,
                            &mut buf_items,
                            &active_key,
                            &mut conversions,
                        )?;
                        buf_items.push(fl);
                    } else {
                        flush_fm(
                            &mut active_key,
                            &mut list_key_indent,
                            &mut item_dash_indent,
                            &mut buf_header,
                            &mut buf_items,
                            &mut cur_item_lines,
                            &mut had_dropped,
                            &mut cleaned_fm,
                            &mut conversions,
                        )?;
                        cleaned_fm.push(fl);
                    }
                    idx += 1;
                    continue;
                }

                if search_ok(&dash_re, &fl) && line_indent >= list_key_indent {
                    if item_dash_indent.is_none() {
                        item_dash_indent = Some(line_indent);
                        cur_item_lines = Some(vec![fl]);
                        idx += 1;
                        continue;
                    }
                    if line_indent == item_dash_indent.unwrap_or(usize::MAX) {
                        flush_item(
                            &mut cur_item_lines,
                            &mut had_dropped,
                            &mut buf_items,
                            &active_key,
                            &mut conversions,
                        )?;
                        cur_item_lines = Some(vec![fl]);
                        idx += 1;
                        continue;
                    }
                    if line_indent > item_dash_indent.unwrap_or(usize::MAX)
                        && cur_item_lines.is_some()
                    {
                        if let Some(cur) = cur_item_lines.as_mut() {
                            cur.push(fl);
                        }
                        idx += 1;
                        continue;
                    }
                }

                if cur_item_lines.is_some()
                    && item_dash_indent.is_some()
                    && line_indent > item_dash_indent.unwrap_or(0)
                {
                    if let Some(cur) = cur_item_lines.as_mut() {
                        cur.push(fl);
                    }
                    idx += 1;
                    continue;
                }

                flush_fm(
                    &mut active_key,
                    &mut list_key_indent,
                    &mut item_dash_indent,
                    &mut buf_header,
                    &mut buf_items,
                    &mut cur_item_lines,
                    &mut had_dropped,
                    &mut cleaned_fm,
                    &mut conversions,
                )?;
            }

            if let Ok(Some(m_lk)) = list_key_re.captures(&fl) {
                flush_fm(
                    &mut active_key,
                    &mut list_key_indent,
                    &mut item_dash_indent,
                    &mut buf_header,
                    &mut buf_items,
                    &mut cur_item_lines,
                    &mut had_dropped,
                    &mut cleaned_fm,
                    &mut conversions,
                )?;
                let k_name = group(&m_lk, 1);
                let raw_rest = group(&m_lk, 2);
                let val_clean = trim(&split_inline_comment(&raw_rest)).to_string();
                if val_clean.is_empty() {
                    active_key = Some(k_name);
                    list_key_indent = 0;
                    item_dash_indent = None;
                    buf_header = Some(fl);
                    buf_items = Vec::new();
                    cur_item_lines = None;
                    had_dropped = false;
                    idx += 1;
                    continue;
                }
                if val_clean.starts_with('[') {
                    let (flow_str, next_idx) = accumulate_multiline_flow(
                        &fm_lines,
                        raw_rest.trim_start(),
                        idx + 1,
                        false,
                    )?;
                    let flow_clean = trim(&split_inline_comment(&flow_str)).to_string();
                    if flow_clean.starts_with('[') && flow_clean.ends_with(']') {
                        let inner = trim(&flow_clean[1..flow_clean.len() - 1]).to_string();
                        if inner.is_empty() {
                            cleaned_fm.extend(fm_lines[idx..next_idx.min(n_fm)].iter().cloned());
                            idx = next_idx;
                            continue;
                        }
                        let raw_items = split_flow_items(&inner);
                        let mut kept_items: Vec<String> = Vec::new();
                        let mut flow_dropped = false;
                        let mut flow_changed = false;
                        for item in raw_items {
                            let private =
                                sync_patterns_rs::port::is_private_frontmatter_item_block(
                                    vec![item.clone()],
                                    Value::Object(archetypes.clone()),
                                    Value::Object(lower_archetypes.clone()),
                                    vault_root.clone(),
                                    valid_targets.cloned(),
                                )?;
                            if private {
                                flow_dropped = true;
                                conversions.push(json!({
                                    "original": trim(&item),
                                    "replacement": "<pruned private frontmatter link>",
                                    "kind": format!("frontmatter_{k_name}"),
                                }));
                            } else {
                                let scrubbed = scrub_human_handle_line(&item, &mut conversions)?;
                                if scrubbed != item {
                                    flow_changed = true;
                                }
                                kept_items.push(scrubbed);
                            }
                        }
                        if flow_dropped || flow_changed {
                            if !kept_items.is_empty() {
                                cleaned_fm.push(format!("{k_name}: [{}]", kept_items.join(", ")));
                            } else if k_name == "sources" {
                                cleaned_fm.push("sources: []".to_string());
                            }
                        } else {
                            cleaned_fm.extend(fm_lines[idx..next_idx.min(n_fm)].iter().cloned());
                        }
                        idx = next_idx;
                        continue;
                    }
                }
                let private = sync_patterns_rs::port::is_private_frontmatter_item_block(
                    vec![val_clean.clone()],
                    Value::Object(archetypes.clone()),
                    Value::Object(lower_archetypes.clone()),
                    vault_root.clone(),
                    valid_targets.cloned(),
                )?;
                if private {
                    conversions.push(json!({
                        "original": val_clean,
                        "replacement": "<pruned private frontmatter link>",
                        "kind": format!("frontmatter_{k_name}"),
                    }));
                    if k_name == "sources" {
                        cleaned_fm.push("sources: []".to_string());
                    }
                    idx += 1;
                    continue;
                }
            }

            cleaned_fm.push(scrub_human_handle_line(&fl, &mut conversions)?);
            idx += 1;
        }

        flush_fm(
            &mut active_key,
            &mut list_key_indent,
            &mut item_dash_indent,
            &mut buf_header,
            &mut buf_items,
            &mut cur_item_lines,
            &mut had_dropped,
            &mut cleaned_fm,
            &mut conversions,
        )?;

        if cleaned_fm == fm_lines {
            fm_prefix = fm_raw.clone();
        } else {
            let bom = if fm_raw.starts_with('\u{feff}') {
                "\u{feff}"
            } else {
                ""
            };
            let close_eol = if fm_raw.ends_with("\r\n") {
                "\r\n"
            } else if fm_raw.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            let eol = if fm_raw.contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            };
            let inner_yaml = if cleaned_fm.is_empty() {
                String::new()
            } else {
                format!("{}{eol}", cleaned_fm.join(eol))
            };
            fm_prefix = format!("{bom}---{eol}{inner_yaml}---{close_eol}");
        }
        body_text = body_after;
    }

    let mut protected_spans: Vec<String> = Vec::new();
    let span_re = rx(r"```[\s\S]*?```|`[^`\n]+`")?;
    let masked_body = regex_replace(&span_re, &body_text, |caps: &Captures<'_, str>| {
        let idx = protected_spans.len();
        protected_spans.push(group(caps, 0));
        format!("\u{0}SPAN_{idx}\u{0}")
    });
    let escaped_pipe_re = rx(r"\[\[([^\]\n]+?)\\+\|([^\]\n]+?)\]\]")?;
    let masked_body = regex_replace(
        &escaped_pipe_re,
        &masked_body,
        |caps: &Captures<'_, str>| format!("[[{}|{}]]", group(caps, 1), group(caps, 2)),
    );

    let wikilink_re = rx(r"\[\[([^\]|\n]+)(?:\|([^\]\n]+))?\]\]")?;
    let vault_path: Option<PathBuf> = match &vault_root {
        Some(v) if truthy(v) => marker_path(v),
        _ => None,
    };
    let rewritten_body = regex_replace(&wikilink_re, &masked_body, |caps: &Captures<'_, str>| {
        let orig = group(caps, 0);
        let raw_target = unquote(&group(caps, 1));
        let raw_alias_val = group(caps, 2);
        let raw_alias = if raw_alias_val.is_empty() {
            None
        } else {
            Some(unquote(&raw_alias_val))
        };
        if raw_target.is_empty()
            || raw_target.starts_with("http://")
            || raw_target.starts_with("https://")
            || raw_target.starts_with("file:")
        {
            return orig;
        }
        let norm_target = raw_target.trim_start_matches('/').to_string();
        let norm_lower = norm_target.to_lowercase();
        let no_anchor = norm_target
            .split('#')
            .next()
            .unwrap_or("")
            .strip_suffix(".md")
            .unwrap_or_else(|| norm_target.split('#').next().unwrap_or(""))
            .trim()
            .to_string();
        let stem = no_anchor
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();

        if norm_lower.starts_with("wiki/entities/") || norm_lower.starts_with("entities/") {
            let arch = resolve_entity_archetype(
                &stem,
                raw_alias.as_deref(),
                &archetypes,
                &lower_archetypes,
            )
            .unwrap_or_default();
            if let Some(arch) = arch {
                conversions.push(json!({
                    "original": orig,
                    "replacement": arch,
                    "kind": "private_entity_archetype",
                }));
                return arch;
            }
            if let Some(public) = lower_public.get(&stem.to_lowercase()) {
                let in_valid = match valid_targets {
                    Some(v) if truthy(v) => target_contains(v, &stem).unwrap_or(false),
                    _ => false,
                };
                let rep = if in_valid {
                    match &raw_alias {
                        Some(alias) if !alias.is_empty() => format!("[[{stem}|{alias}]]"),
                        _ => format!("[[{stem}]]"),
                    }
                } else {
                    raw_alias
                        .clone()
                        .filter(|a| !a.is_empty())
                        .unwrap_or_else(|| public.clone())
                };
                conversions.push(json!({
                    "original": orig,
                    "replacement": rep,
                    "kind": "public_tech_entity",
                }));
                return rep;
            }
            let fallback = "Enterprise Commercial Account".to_string();
            conversions.push(json!({
                "original": orig,
                "replacement": fallback,
                "kind": "unmapped_private_entity",
            }));
            return fallback;
        }

        if [
            "raw/",
            "wiki/sources/",
            "sources/",
            "wiki/synthesis/",
            "synthesis/",
            "wiki/skill-impact",
        ]
        .iter()
        .any(|prefix| norm_lower.starts_with(prefix))
        {
            let source_text = raw_alias
                .clone()
                .filter(|a| !a.is_empty())
                .unwrap_or_else(|| stem.clone());
            let rep = scrub_free_text(&source_text, &archetypes).unwrap_or(source_text);
            conversions.push(json!({
                "original": orig,
                "replacement": rep,
                "kind": "private_plane1_unwrap",
            }));
            return rep;
        }

        let mut arch =
            resolve_entity_archetype(&stem, raw_alias.as_deref(), &archetypes, &lower_archetypes)
                .unwrap_or(None);
        if arch.is_none() {
            arch = resolve_entity_archetype(
                &no_anchor,
                raw_alias.as_deref(),
                &archetypes,
                &lower_archetypes,
            )
            .unwrap_or(None);
        }
        if let Some(arch) = arch {
            conversions.push(json!({
                "original": orig,
                "replacement": arch,
                "kind": "bare_customer_archetype",
            }));
            return arch;
        }

        if let Some(root) = &vault_path
            && (is_file(
                &root
                    .join("wiki")
                    .join("synthesis")
                    .join(format!("{stem}.md")),
            ) || is_file(&root.join("wiki").join("sources").join(format!("{stem}.md"))))
        {
            let source_text = raw_alias
                .clone()
                .filter(|a| !a.is_empty())
                .unwrap_or_else(|| stem.clone());
            let rep = scrub_free_text(&source_text, &archetypes).unwrap_or(source_text);
            conversions.push(json!({
                "original": orig,
                "replacement": rep,
                "kind": "private_synthesis_unwrap",
            }));
            return rep;
        }

        if let Some(valid) = valid_targets
            && lower_public.contains_key(&stem.to_lowercase())
        {
            let ok_stem = target_contains(valid, &stem).unwrap_or(false);
            let ok_norm = target_contains(valid, &norm_target).unwrap_or(false);
            if !ok_stem && !ok_norm {
                let rep = raw_alias
                    .clone()
                    .filter(|a| !a.is_empty())
                    .unwrap_or_else(|| stem.clone());
                conversions.push(json!({
                    "original": orig,
                    "replacement": rep,
                    "kind": "unresolved_tech_unwrap",
                }));
                return rep;
            }
        }

        orig
    });

    let mut rewritten_body = rewritten_body;
    for (idx, span) in protected_spans.iter().enumerate() {
        let marker = format!("\u{0}SPAN_{idx}\u{0}");
        rewritten_body = rewritten_body.replace(&marker, span);
    }

    Ok((format!("{fm_prefix}{rewritten_body}"), conversions))
}

type FrontmatterParse = (Option<Map<String, Value>>, Vec<String>);

fn parse_frontmatter_stdlib(content: &str) -> Result<FrontmatterParse, String> {
    if !content.starts_with("---") {
        return Ok((None, vec!["Missing frontmatter opening '---'".to_string()]));
    }
    let parts: Vec<&str> = content.splitn(3, "---").collect();
    if parts.len() < 3 {
        return Ok((
            None,
            vec!["Malformed frontmatter (closing '---' missing)".to_string()],
        ));
    }

    let raw_yaml = parts[1];
    let mut data: Map<String, Value> = Map::new();
    let mut current_list_key: Option<String> = None;

    for raw_line in py_splitlines(raw_yaml) {
        let stripped = trim(&raw_line).to_string();
        if stripped.is_empty() || stripped.starts_with('#') {
            continue;
        }
        if stripped.starts_with("- ")
            && let Some(key) = &current_list_key
        {
            let val = stripped[2..]
                .trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .to_string();
            if let Some(Value::Array(existing)) = data.get_mut(key) {
                existing.push(Value::String(val));
            }
            continue;
        }
        if raw_line.contains(':') && !raw_line.starts_with(' ') && !raw_line.starts_with('\t') {
            let (key, val_part) = raw_line.split_once(':').unwrap_or((&raw_line, ""));
            let key = trim(key).to_string();
            let mut val_clean = trim(val_part).to_string();
            if !val_clean.is_empty()
                && !val_clean.starts_with('"')
                && !val_clean.starts_with('\'')
                && val_clean.contains(" #")
            {
                val_clean = val_clean
                    .split_once(" #")
                    .map(|(a, _)| a)
                    .unwrap_or("")
                    .trim()
                    .to_string();
            }
            if val_clean.is_empty() {
                data.insert(key.clone(), Value::Array(Vec::new()));
                current_list_key = Some(key);
            } else if val_clean.starts_with('[') && val_clean.ends_with(']') {
                let inner = trim(&val_clean[1..val_clean.len() - 1]).to_string();
                let items: Vec<Value> = if inner.is_empty() {
                    Vec::new()
                } else {
                    inner
                        .split(',')
                        .map(|x| trim(x).to_string())
                        .filter(|x| !x.is_empty())
                        .map(|x| {
                            Value::String(x.trim_matches(|c| c == '"' || c == '\'').to_string())
                        })
                        .collect()
                };
                data.insert(key, Value::Array(items));
                current_list_key = None;
            } else {
                data.insert(
                    key,
                    Value::String(
                        val_clean
                            .trim_matches(|c| c == '"' || c == '\'')
                            .to_string(),
                    ),
                );
                current_list_key = None;
            }
        }
    }

    let mut errors: Vec<String> = Vec::new();
    for req in REQUIRED_OKF_KEYS {
        if !data.contains_key(req) || data.get(req) == Some(&Value::String(String::new())) {
            errors.push(format!("Missing required OKF v0.2 frontmatter key '{req}'"));
        }
    }

    let status_val = match data.get("status") {
        None => String::new(),
        Some(v) => py_str(v),
    };
    if !status_val.is_empty() && !ALLOWED_OKF_STATUSES.contains(&status_val.as_str()) {
        errors.push(format!(
            "Invalid OKF status '{status_val}' (expected one of ['deprecated', 'draft', 'proposed', 'stable'])"
        ));
    }
    if let Some(tags) = data.get("tags")
        && !matches!(tags, Value::Array(_))
    {
        errors.push("Frontmatter 'tags' must be a YAML list".to_string());
    }

    Ok((Some(data), errors))
}

fn strip_code_blocks_and_inline_spans(content: &str) -> Result<String, String> {
    let fenced = regex_replace(&rx(r"```[\s\S]*?```")?, content, |_: &Captures<'_, str>| {
        String::new()
    });
    Ok(regex_replace(
        &rx(r"`[^`\n]+`")?,
        &fenced,
        |_: &Captures<'_, str>| String::new(),
    ))
}

/// Port of `scan_markdown_file` (`scripts/sanitize_check.py:720`).
///
/// `repo_root`, `valid_targets`, `dynamic_customers` and `vault_root` default to
/// `None` in the source; `strict` defaults to `True`.
pub fn scan_markdown_file(
    file_path: Value,
    repo_root: Option<Value>,
    valid_targets: Option<Value>,
    dynamic_customers: Option<Value>,
    vault_root: Option<Value>,
    strict: bool,
) -> Result<Vec<Value>, String> {
    let fp = require_path_attr(&file_path, "read_text")?;
    let repo_path: Option<PathBuf> = match &repo_root {
        Some(v) if truthy(v) => Some(loose_path(v)?),
        _ => None,
    };
    let valid = validate_valid_targets(valid_targets.as_ref())?;
    scan_markdown_path(
        &fp,
        repo_path.as_deref(),
        valid.as_ref(),
        dynamic_customers.as_ref(),
        vault_root.as_ref(),
        strict,
    )
}

fn validate_valid_targets(v: Option<&Value>) -> Result<Option<Value>, String> {
    match v {
        None => Ok(None),
        Some(Value::Null) => Ok(None),
        Some(Value::String(_)) | Some(Value::Array(_)) | Some(Value::Object(_)) => Ok(v.cloned()),
        Some(other) => Err(format!(
            "TypeError: argument of type '{}' is not iterable",
            py_type_name(other)
        )),
    }
}

fn scan_markdown_path(
    file_path: &Path,
    repo_root: Option<&Path>,
    valid_targets: Option<&Value>,
    dynamic_customers: Option<&Value>,
    vault_root: Option<&Value>,
    strict: bool,
) -> Result<Vec<Value>, String> {
    let mut violations: Vec<Value> = Vec::new();
    let content = read_text_ignore(file_path)?;
    let file_display = path_display(file_path);
    let rel_display = match repo_root {
        Some(root) if is_relative_to(file_path, root) => relative_to_display(file_path, root)?,
        _ => file_display.clone(),
    };
    let is_wiki_pattern = rel_display.starts_with("wiki/concepts/")
        || rel_display.starts_with("wiki/patterns/")
        || file_display.contains("/wiki/concepts/")
        || file_display.contains("/wiki/patterns/");

    let add = |violations: &mut Vec<Value>, category: &str, message: &str, line: usize| {
        violations.push(json!({
            "file": rel_display,
            "line": line,
            "category": category,
            "message": message,
        }));
    };

    if is_wiki_pattern {
        let (_fm, fm_errors) = parse_frontmatter_stdlib(&content)?;
        for err in fm_errors {
            add(&mut violations, "okf_frontmatter", &err, 1);
        }
    }

    let mut in_fence = false;
    let table_pipe_re = rx(r"\[\[[^\]]+\\+\|[^\]]+\]\]")?;
    for (line_no, raw_line) in py_splitlines(&content).iter().enumerate() {
        let line_no = line_no + 1;
        let stripped = trim(raw_line);
        if stripped.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if stripped.starts_with('|')
            && stripped.ends_with('|')
            && search_ok(&table_pipe_re, raw_line)
        {
            add(
                &mut violations,
                "table_pipe_invariant",
                "Escaped pipe inside Markdown table wikilink (use [[Target|Alias]])",
                line_no,
            );
        }
    }

    let shadow_content = normalize_shadow_view(content.clone())?;
    // Python compares `text_variant is shadow_content`; `re.sub` returns the
    // original string object when nothing matched, so a file with no hidden
    // characters/comments is scanned once and counts as the shadow variant.
    let text_variants: Vec<(String, bool)> = if shadow_content == content {
        vec![(content.clone(), true)]
    } else {
        vec![(content.clone(), false), (shadow_content, true)]
    };

    let mut all_customers: HashSet<String> = DEFAULT_CUSTOMER_ANONYMIZATIONS
        .iter()
        .map(|s| s.to_string())
        .collect();
    if let Some(dyn_customers) = dynamic_customers
        && truthy(dyn_customers)
    {
        for name in iterable_strings(dyn_customers)? {
            all_customers.insert(name);
        }
    }
    let mut raw_detected_signatures: HashSet<String> = HashSet::new();

    for (text_variant, is_shadow) in &text_variants {
        let line_for = |byte_off: usize| -> usize { line_of(text_variant, byte_off) };
        let v_line = |byte_off: usize| -> usize { if *is_shadow { 1 } else { line_for(byte_off) } };

        for (pat, label) in STRICT_ENTITY_PATTERNS {
            let re = rxi(pat)?;
            for caps in re.captures_iter(text_variant).flatten() {
                let m0 = group(&caps, 0);
                let sig = format!("entity:{m0}");
                if !is_shadow {
                    raw_detected_signatures.insert(sig);
                } else if raw_detected_signatures.contains(&sig) {
                    continue;
                }
                let suffix = if *is_shadow {
                    " [shadow_view evasion]"
                } else {
                    ""
                };
                let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                add(
                    &mut violations,
                    "customer_dlp",
                    &format!("Forbidden identifier detected ({label}){suffix}: '{m0}'"),
                    v_line(start),
                );
            }
        }

        let empty_sha = Value::Object(Map::new());
        let sha_strict_hits = sync_patterns_rs::port::scan_sha256_entities_in_text(
            text_variant.clone(),
            Some(empty_sha.clone()),
            6,
        )?;
        for item in &sha_strict_hits {
            let parts = tuple_vec(item);
            if parts.len() < 4 {
                continue;
            }
            let span_txt = value_str(&parts[2]);
            let s_label = value_str(&parts[3]);
            let sig = format!("sha_strict:{span_txt}");
            if !is_shadow {
                raw_detected_signatures.insert(sig);
            } else if raw_detected_signatures.contains(&sig) {
                continue;
            }
            let suffix = if *is_shadow {
                " [shadow_view evasion]"
            } else {
                ""
            };
            let start = value_to_int(&parts[0]);
            add(
                &mut violations,
                "customer_dlp",
                &format!("Forbidden identifier detected ({s_label}){suffix}: '{span_txt}'"),
                v_line(start.max(0) as usize),
            );
        }

        let sha_hits =
            sync_patterns_rs::port::scan_sha256_entities_in_text(text_variant.clone(), None, 6)?;
        for item in &sha_hits {
            let parts = tuple_vec(item);
            if parts.len() < 4 {
                continue;
            }
            let span_txt = value_str(&parts[2]);
            let sig = format!("sha_entity:{span_txt}");
            if !is_shadow {
                raw_detected_signatures.insert(sig);
            } else if raw_detected_signatures.contains(&sig) {
                continue;
            }
            let suffix = if *is_shadow {
                " [shadow_view evasion]"
            } else {
                ""
            };
            let start = value_to_int(&parts[0]);
            add(
                &mut violations,
                "customer_dlp",
                &format!("Customer entity detected{suffix}: '{span_txt}'"),
                v_line(start.max(0) as usize),
            );
        }

        let mut customers: Vec<String> = all_customers.iter().cloned().collect();
        customers.sort();
        for cust in customers {
            let pattern = format!(r"\b{}\b", re_escape(&cust));
            if cust.chars().count() <= 3 {
                let re = rx(&pattern)?;
                for caps in re.captures_iter(text_variant).flatten() {
                    let m0 = group(&caps, 0);
                    let sig = format!("cust:{m0}");
                    if !is_shadow {
                        raw_detected_signatures.insert(sig);
                    } else if raw_detected_signatures.contains(&sig) {
                        continue;
                    }
                    let suffix = if *is_shadow {
                        " [shadow_view evasion]"
                    } else {
                        ""
                    };
                    let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                    add(
                        &mut violations,
                        "customer_dlp",
                        &format!("Customer acronym detected{suffix}: '{m0}'"),
                        v_line(start),
                    );
                }
            } else {
                let re = rxi(&pattern)?;
                for caps in re.captures_iter(text_variant).flatten() {
                    let m0 = group(&caps, 0);
                    let sig = format!("cust:{}", m0.to_lowercase());
                    if !is_shadow {
                        raw_detected_signatures.insert(sig);
                    } else if raw_detected_signatures.contains(&sig) {
                        continue;
                    }
                    let suffix = if *is_shadow {
                        " [shadow_view evasion]"
                    } else {
                        ""
                    };
                    let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                    add(
                        &mut violations,
                        "customer_dlp",
                        &format!("Customer entity detected{suffix}: '{m0}'"),
                        v_line(start),
                    );
                }
            }
        }

        for (pat, label) in STRICT_INFRA_PATTERNS {
            let re = rxi(pat)?;
            for caps in re.captures_iter(text_variant).flatten() {
                let m0 = group(&caps, 0);
                let sig = format!("infra:{m0}");
                if !is_shadow {
                    raw_detected_signatures.insert(sig);
                } else if raw_detected_signatures.contains(&sig) {
                    continue;
                }
                let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                add(
                    &mut violations,
                    "infra_dlp",
                    &format!("{label}: '{m0}'"),
                    v_line(start),
                );
            }
        }

        let token_re = rx(r"\b([a-zA-Z0-9_-]{7,64})\b")?;
        for caps in token_re.captures_iter(text_variant).flatten() {
            let tok = group(&caps, 1);
            let sig = format!("tok:{tok}");
            if !is_shadow {
                raw_detected_signatures.insert(sig);
            } else if raw_detected_signatures.contains(&sig) {
                continue;
            }
            let exact_prefix = sha24(&tok);
            let lower_prefix = sha24(&tok.to_lowercase());
            let _ = exact_prefix;
            let _ = lower_prefix;
            // INFRA_SHA256_PREFIXES and IDENTITY_SHA256_PREFIXES are empty in
            // the source; the hashes are computed for parity only.
        }

        let aws_re = rx(r"\b(\d{12})\b")?;
        for caps in aws_re.captures_iter(text_variant).flatten() {
            let acct = group(&caps, 1);
            let sig = format!("aws:{acct}");
            if !is_shadow {
                raw_detected_signatures.insert(sig);
            } else if raw_detected_signatures.contains(&sig) {
                continue;
            }
            if !SYNTHETIC_AWS_ACCOUNT_ALLOWLIST.contains(&acct.as_str()) {
                let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                add(
                    &mut violations,
                    "aws_account_id",
                    &format!(
                        "Non-allowlisted 12-digit number (potential AWS Account ID): '{acct}'"
                    ),
                    v_line(start),
                );
            }
        }

        for (pat, label) in WORKSTATION_AND_IDENTITY_PATTERNS {
            let re = rxi(pat)?;
            for caps in re.captures_iter(text_variant).flatten() {
                let m0 = group(&caps, 0);
                let sig = format!("path:{m0}");
                if !is_shadow {
                    raw_detected_signatures.insert(sig);
                } else if raw_detected_signatures.contains(&sig) {
                    continue;
                }
                let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                add(
                    &mut violations,
                    "identity_or_path",
                    &format!("{label}: '{m0}'"),
                    v_line(start),
                );
            }
        }

        for pat in BLOCKED_KEYWORD_PATTERNS {
            let re = rxi(pat)?;
            for caps in re.captures_iter(text_variant).flatten() {
                let m0 = group(&caps, 0);
                let sig = format!("hr:{}", m0.to_lowercase());
                if !is_shadow {
                    raw_detected_signatures.insert(sig);
                } else if raw_detected_signatures.contains(&sig) {
                    continue;
                }
                let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
                add(
                    &mut violations,
                    "hr_sensitive_keyword",
                    &format!("Blocked HR/compensation keyword: '{m0}'"),
                    v_line(start),
                );
            }
        }
    }

    if is_wiki_pattern || rel_display == "index.md" {
        let entity_findings =
            detect_private_entity_wikilinks_str(&content, vault_root.cloned(), valid_targets)?;
        for ef in entity_findings {
            let kind = ef.get("kind").and_then(Value::as_str).unwrap_or("");
            if kind == "private_customer_entity"
                || kind == "public_tech_entity_path"
                || kind == "unmapped_private_entity"
            {
                let wikilink = ef.get("wikilink").and_then(Value::as_str).unwrap_or("");
                let suggested = ef
                    .get("suggested_archetype")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let line = ef.get("line").and_then(Value::as_u64).unwrap_or(1) as usize;
                add(
                    &mut violations,
                    "private_vault_link",
                    &format!(
                        "Wikilink points to private vault entity: '{wikilink}' (auto-rewrite -> '{suggested}')"
                    ),
                    line,
                );
            }
        }
    }

    if strict && (is_wiki_pattern || rel_display == "index.md") {
        let prose_only = strip_code_blocks_and_inline_spans(&content)?;
        let wiki_re = rx(r"\[\[([^\]|#\n]+)(?:[|#][^\]\n]*)?\]\]")?;
        for caps in wiki_re.captures_iter(&prose_only).flatten() {
            let raw_target = unquote(&group(&caps, 1));
            if raw_target.is_empty()
                || raw_target.starts_with("http://")
                || raw_target.starts_with("https://")
                || raw_target.starts_with("file:")
            {
                continue;
            }
            let norm_target = raw_target.trim_start_matches('/').to_string();
            let norm_lower = norm_target.to_lowercase();
            for priv_prefix in PRIVATE_VAULT_LINK_PREFIXES {
                if norm_lower.starts_with(priv_prefix)
                    && !(norm_lower.starts_with("wiki/entities/")
                        || norm_lower.starts_with("entities/"))
                {
                    add(
                        &mut violations,
                        "private_vault_link",
                        &format!("Wikilink points to private vault path: '[[{raw_target}]]'"),
                        1,
                    );
                }
            }
            if let Some(valid) = valid_targets {
                let stem_candidate = norm_target
                    .strip_suffix(".md")
                    .unwrap_or(&norm_target)
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let ok_norm = target_contains(valid, &norm_target)?;
                let ok_stem = target_contains(valid, &stem_candidate)?;
                let ok_pattern = target_contains(valid, &format!("Pattern: {stem_candidate}"))?;
                if !ok_norm && !ok_stem && !ok_pattern {
                    add(
                        &mut violations,
                        "broken_wikilink",
                        &format!(
                            "Unresolved wikilink in shared patterns repository: '[[{raw_target}]]'"
                        ),
                        1,
                    );
                }
            }
        }
    }

    let mut deduped: Vec<Value> = Vec::new();
    let mut seen: HashSet<(String, u64, String, String)> = HashSet::new();
    for v in violations {
        let key = (
            v.get("file")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            v.get("line").and_then(Value::as_u64).unwrap_or(0),
            v.get("category")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            v.get("message")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        );
        if seen.insert(key) {
            deduped.push(v);
        }
    }
    Ok(deduped)
}

/// Port of `run_sanitize_check` (`scripts/sanitize_check.py:990`).
///
/// `repo_root`, `vault_root` default to `None`; `strict` defaults to `True`,
/// `fix` to `False`.
pub fn run_sanitize_check(
    targets: Value,
    repo_root: Option<Value>,
    vault_root: Option<Value>,
    strict: bool,
    fix: bool,
) -> Result<Value, String> {
    let target_count = value_len(&targets)?;
    let mut resolved_repo: Option<PathBuf> = None;
    if let Some(rr) = &repo_root
        && truthy(rr)
    {
        let p = require_path_attr(rr, "resolve")?;
        resolved_repo = Some(py_resolve(&p));
    }
    if resolved_repo.is_none()
        && target_count == 1
        && let Some(first) = value_index(&targets, 0)?
    {
        let p = require_path_attr(&first, "is_dir")?;
        if is_dir(&p) {
            resolved_repo = Some(py_resolve(&p));
        }
    }

    let target_items: Vec<Value> = match &targets {
        Value::Array(arr) => arr.clone(),
        Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        Value::Object(o) if o.get("$tuple").is_some() => o
            .get("$tuple")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                py_type_name(other)
            ));
        }
    };

    let mut md_files: Vec<PathBuf> = Vec::new();
    for t in &target_items {
        let expanded = require_path_attr(t, "expanduser")?;
        let tp = py_resolve(&py_expanduser(&expanded));
        if is_file(&tp) && path_suffix(&tp).to_lowercase() == ".md" {
            md_files.push(tp);
        } else if is_dir(&tp) {
            if is_dir(&tp.join("wiki")) {
                md_files.extend(walk_md(&tp.join("wiki"), true)?);
                for root_md in ["index.md", "README.md", "GEMINI.md"] {
                    if is_file(&tp.join(root_md)) {
                        md_files.push(tp.join(root_md));
                    }
                }
            } else {
                md_files.extend(walk_md(&tp, true)?);
            }
        }
    }

    let mut unique_files: Vec<PathBuf> = Vec::new();
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    for f in md_files {
        if seen_paths.insert(f.clone()) {
            unique_files.push(f);
        }
    }

    let valid_targets: Option<Value> = match &resolved_repo {
        Some(root) => Some(collect_repo_link_targets_inner(root)?),
        None => None,
    };
    let mut fixed_files: Vec<Value> = Vec::new();
    let mut rewritten_links: Vec<Value> = Vec::new();

    if fix {
        for f in &unique_files {
            let rel_f = match &resolved_repo {
                Some(root) if is_relative_to(f, root) => relative_to_display(f, root)?,
                _ => path_display(f),
            };
            let f_display = path_display(f);
            let is_wiki = rel_f.starts_with("wiki/concepts/")
                || rel_f.starts_with("wiki/patterns/")
                || f_display.contains("/wiki/concepts/")
                || f_display.contains("/wiki/patterns/");
            if !is_wiki {
                continue;
            }
            let orig_txt = read_text_ignore(f)?;
            let (new_txt, convs) = rewrite_private_entity_wikilinks_str(
                &orig_txt,
                vault_root.clone(),
                valid_targets.as_ref(),
            )?;
            if new_txt != orig_txt {
                fs::write(f, new_txt.as_bytes()).map_err(|e| os_err(f, &e))?;
                fixed_files.push(Value::String(rel_f.clone()));
                for c in convs {
                    if let Value::Object(map) = c {
                        let mut merged = Map::new();
                        merged.insert("file".to_string(), Value::String(rel_f.clone()));
                        for (k, v) in map {
                            merged.insert(k, v);
                        }
                        rewritten_links.push(Value::Object(merged));
                    }
                }
            }
        }
    }

    let mut dynamic_customers: Value = Value::Object(Map::new());
    if let Some(vr) = &vault_root
        && truthy(vr)
    {
        let vp = require_path_attr(vr, "is_dir")?;
        if is_dir(&vp) {
            let vmarker = path_marker(&vp);
            dynamic_customers = sync_patterns_rs::port::discover_customer_entities(vmarker)?;
        }
    }

    let mut all_violations: Vec<Value> = Vec::new();
    for f in &unique_files {
        let violations = scan_markdown_path(
            f,
            resolved_repo.as_deref(),
            valid_targets.as_ref(),
            if truthy(&dynamic_customers) {
                Some(&dynamic_customers)
            } else {
                None
            },
            vault_root.as_ref(),
            strict,
        )?;
        all_violations.extend(violations);
    }

    let violation_count = all_violations.len();
    Ok(json!({
        "ok": violation_count == 0,
        "strict": strict,
        "fix": fix,
        "scanned_files": unique_files.len(),
        "fixed_files": fixed_files,
        "rewritten_links": rewritten_links,
        "violation_count": violation_count,
        "violations": all_violations,
    }))
}

// --- helpers -------------------------------------------------------------

fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("ValueError: {e}"))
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

fn search_ok(re: &Regex, text: &str) -> bool {
    re.is_match(text).unwrap_or(false)
}

fn group<S: fancy_regex::Input + ?Sized>(caps: &Captures<'_, S>, idx: usize) -> String
where
    for<'a> S::Match<'a>: Into<&'a str>,
{
    caps.get(idx)
        .map(|m| m.into().to_string())
        .unwrap_or_default()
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

fn set_items(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::Object(o) => o.get("$set").and_then(Value::as_array).map(|arr| {
            arr.iter()
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => py_str(other),
                })
                .collect()
        }),
        Value::Array(arr) => Some(
            arr.iter()
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => py_str(other),
                })
                .collect(),
        ),
        _ => None,
    }
}

fn set_value(items: impl IntoIterator<Item = String>) -> Value {
    let mut set: Vec<String> = items.into_iter().collect();
    set.sort();
    set.dedup();
    json!({"$set": set})
}

fn tuple_parts(value: &Value) -> (Value, Value) {
    if let Value::Object(o) = value
        && let Some(Value::Array(arr)) = o.get("$tuple")
        && arr.len() >= 2
    {
        return (arr[0].clone(), arr[1].clone());
    }
    (Value::Null, Value::Null)
}

fn tuple_vec(value: &Value) -> Vec<Value> {
    match value {
        Value::Object(o) => match o.get("$tuple") {
            Some(Value::Array(arr)) => arr.clone(),
            _ => Vec::new(),
        },
        Value::Array(arr) => arr.clone(),
        _ => Vec::new(),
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
        Value::Object(o) => format!(
            "{{'{}'}}",
            o.keys().cloned().collect::<Vec<_>>().join("', '")
        ),
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_str(other),
    }
}

fn value_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => py_str(other),
    }
}

fn value_to_int(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n.as_i64().unwrap_or(0),
        Value::String(s) => s.parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn value_len(value: &Value) -> Result<usize, String> {
    match value {
        Value::Array(a) => Ok(a.len()),
        Value::String(s) => Ok(s.chars().count()),
        Value::Object(o) => {
            if let Some(Value::Array(a)) = o.get("$tuple") {
                Ok(a.len())
            } else {
                Ok(o.len())
            }
        }
        other => Err(format!(
            "TypeError: object of type '{}' has no len()",
            py_type_name(other)
        )),
    }
}

fn value_index(value: &Value, idx: usize) -> Result<Option<Value>, String> {
    match value {
        Value::Array(a) => Ok(a.get(idx).cloned()),
        Value::String(s) => Ok(s.chars().nth(idx).map(|c| Value::String(c.to_string()))),
        other => Err(format!(
            "TypeError: '{}' object is not subscriptable",
            py_type_name(other)
        )),
    }
}

fn iterable_strings(value: &Value) -> Result<Vec<String>, String> {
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
            if let Some(arr) = o.get("$set").and_then(Value::as_array) {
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

/// `key in valid_targets` for the source's `set[str] | str | list` values.
fn target_contains(valid: &Value, key: &str) -> Result<bool, String> {
    match valid {
        Value::String(s) => Ok(s.contains(key)),
        Value::Array(arr) => Ok(arr.iter().any(|v| v.as_str() == Some(key))),
        Value::Object(o) => {
            if let Some(arr) = o.get("$set").and_then(Value::as_array) {
                Ok(arr.iter().any(|v| v.as_str() == Some(key)))
            } else {
                Ok(false)
            }
        }
        other => Err(format!(
            "TypeError: argument of type '{}' is not iterable",
            py_type_name(other)
        )),
    }
}

fn require_str_attr(value: &Value, method: &str) -> Result<String, String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute '{method}'",
            py_type_name(other)
        )),
    }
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

fn loose_path(value: &Value) -> Result<PathBuf, String> {
    path_from_any(value)
}

fn unquote(text: &str) -> String {
    trim(text)
        .trim_matches(|c| c == '"' || c == '\'')
        .to_string()
}

fn is_dir(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false)
}

fn is_file(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.is_file()).unwrap_or(false)
}

fn path_display(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

fn is_relative_to(path: &Path, root: &Path) -> bool {
    let pp = py_parts(&pure_path(path));
    let rp = py_parts(&pure_path(root));
    rp.len() <= pp.len() && pp[..rp.len()] == rp[..]
}

fn relative_to_display(path: &Path, root: &Path) -> Result<String, String> {
    let pp = py_parts(&pure_path(path));
    let rp = py_parts(&pure_path(root));
    if rp.len() <= pp.len() && pp[..rp.len()] == rp[..] {
        let tail = &pp[rp.len()..];
        if tail.is_empty() {
            return Ok(".".to_string());
        }
        return Ok(tail.join("/"));
    }
    Err(format!(
        "ValueError: '{}' is not in the subpath of '{}' OR one path is relative and the other is absolute.",
        pure_path(path),
        pure_path(root)
    ))
}

fn pure_path(path: &Path) -> String {
    kc_vault_shared::pypath::pure_path_string(&path.to_string_lossy())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn file_stem(path: &Path) -> String {
    let name = file_name(path);
    if name == "." || name == ".." || name.ends_with('.') {
        return name;
    }
    match name.rfind('.') {
        Some(0) | None => name,
        Some(i) => name[..i].to_string(),
    }
}

fn path_suffix(path: &Path) -> String {
    let name = file_name(path);
    if name == "." || name == ".." {
        return String::new();
    }
    match name.rfind('.') {
        Some(0) | None => String::new(),
        Some(i) => name[i..].to_string(),
    }
}

fn walk_md(root: &Path, recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = Vec::new();
    fn visit(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> Result<(), String> {
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return Ok(()),
        };
        let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort_by_key(|p| py_parts(&pure_path(p)));
        for p in paths {
            if is_dir(&p) {
                if recursive {
                    visit(&p, recursive, out)?;
                }
            } else if is_file(&p) && file_name(&p).ends_with(".md") {
                out.push(p);
            }
        }
        Ok(())
    }
    visit(root, recursive, &mut out)?;
    out.sort_by_key(|p| py_parts(&pure_path(p)));
    Ok(out)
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
        path_display(path)
    )
}

fn sha24(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    hex[..24].to_string()
}

fn line_of(text: &str, byte_offset: usize) -> usize {
    let end = byte_offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

fn char_to_byte(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .nth(char_idx)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

fn split_inline_comment(raw: &str) -> String {
    okf_rs::port::yaml::strip_inline_comment(raw)
}

fn accumulate_multiline_flow(
    fm_lines: &[String],
    raw_rest: &str,
    next_idx: usize,
    strict: bool,
) -> Result<(String, usize), String> {
    okf_rs::port::yaml::accumulate_multiline_flow(fm_lines, raw_rest, next_idx, strict)
}

fn split_flow_items(inner: &str) -> Vec<String> {
    okf_rs::port::yaml::split_flow_items(inner)
}

fn split_frontmatter_raw(content: &str) -> (String, Option<String>, String) {
    let (fm_prefix, fm_opt, body) = okf_rs::port::docs::split_frontmatter_raw(content);
    (fm_prefix, fm_opt, body)
}
