//! The Rust port of `scripts/federation_provider.py`.
//!
//! Portable OKF v0.2 export helpers (canonical product detection, concept-id
//! normalization, link defanging, markdown polish, caller LDAP resolution,
//! federated query sanitization and shared-pattern isolation checks). The
//! privacy/DLP engine comes from `sync-patterns-rs`, BM25/excerpt helpers from
//! `vault-query-rs` and vault root discovery from `vault-lint-rs`.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use fancy_regex::Regex;
use kc_vault_shared::pypath::{
    marker_path, path_marker, path_method, pure_path_string, py_expanduser, py_home_dir,
    py_resolve, py_type_name,
};
use kc_vault_shared::pystr::py_str;
use serde_json::{Map, Value, json};

const DEFAULT_ALLOWLISTED_DOMAINS: [&str; 8] = [
    "cloud.google.com",
    "docs.google.com",
    "drive.google.com",
    "developers.google.com",
    "goto.google.com",
    "github.com",
    "arxiv.org",
    "okf.md",
];

const CANONICAL_GCP_PRODUCTS: [(&str, &str); 21] = [
    ("spanner", "Cloud Spanner"),
    ("alloydb", "AlloyDB for PostgreSQL"),
    ("cloud sql", "Cloud SQL"),
    ("bigquery", "BigQuery"),
    ("cloud run", "Cloud Run"),
    ("gke", "Google Kubernetes Engine"),
    ("kubernetes", "Google Kubernetes Engine"),
    ("vertex ai", "Vertex AI"),
    ("gemini", "Gemini"),
    ("adk", "Vertex AI"),
    ("model armor", "Model Armor"),
    ("cloud kms", "Cloud KMS"),
    ("cloud storage", "Cloud Storage"),
    ("gcs", "Cloud Storage"),
    ("apigee", "Apigee API Management"),
    ("cloud workstations", "Cloud Workstations"),
    ("dms", "Database Migration Service"),
    ("migration center", "Migration Center"),
    ("security command center", "Security Command Center"),
    ("pub/sub", "Cloud Pub/Sub"),
    ("memorystore", "Memorystore"),
];

const LOCAL_PATH_PATTERN: &str =
    r#"/(?:usr/local/[a-zA-Z0-9._-]+/home|home|Users|users)/[a-zA-Z0-9._-]+(?:/[^\s"'`)\]>]*)?"#;

fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("re.error: {e}"))
}

fn rx_ci(pattern: &str) -> Result<Regex, String> {
    fancy_regex::RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .map_err(|e| format!("re.error: {e}"))
}

fn strip(s: &str) -> String {
    s.trim().to_string()
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn value_str(v: &Value) -> String {
    if let Some(p) = marker_path(v) {
        return p.to_string_lossy().to_string();
    }
    py_str(v)
}

fn set_marker_items(v: &Value) -> Vec<String> {
    match v {
        Value::Object(o) => match o.get("$set") {
            Some(Value::Array(a)) => a.iter().map(value_str).collect(),
            _ => Vec::new(),
        },
        Value::Array(a) => a.iter().map(value_str).collect(),
        _ => Vec::new(),
    }
}

fn tuple_items(v: &Value) -> Vec<Value> {
    match v {
        Value::Object(o) => match o.get("$tuple") {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        },
        Value::Array(a) => a.clone(),
        _ => Vec::new(),
    }
}

fn path_of_marker(v: &Value) -> Result<PathBuf, String> {
    marker_path(v).ok_or_else(|| {
        format!(
            "TypeError: argument should be a str or an os.PathLike object where __fspath__ returns a str, not '{}'",
            py_type_name(v)
        )
    })
}

fn path_name(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn stem_of(p: &Path) -> String {
    let name = path_name(p);
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => name[..i].to_string(),
        _ => name,
    }
}

fn clen(s: &str) -> usize {
    s.chars().count()
}

fn take_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn remove_suffix<'a>(s: &'a str, suffix: &str) -> &'a str {
    s.strip_suffix(suffix).unwrap_or(s)
}

pub fn detect_canonical_products(text: String) -> Result<Vec<String>, String> {
    let lower = text.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    for (key, canonical) in CANONICAL_GCP_PRODUCTS {
        let pattern = format!(r"\b{}\b", key);
        let re = rx(&pattern)?;
        if re.is_match(&lower).map_err(|e| format!("re.error: {e}"))?
            && !found.iter().any(|f| f == canonical)
        {
            found.push(canonical.to_string());
        }
    }
    if found.is_empty() {
        found.push("Google Cloud Platform".to_string());
    }
    Ok(found)
}

pub fn resolve_ce_patterns_root(explicit_path: Option<Value>) -> Result<Value, String> {
    if let Some(v) = &explicit_path
        && !matches!(v, Value::Null)
        && !strip(&value_str(v)).is_empty()
    {
        let p = match marker_path(v) {
            Some(p) => p,
            None => match v {
                Value::String(s) => PathBuf::from(pure_path_string(s)),
                other => {
                    return Err(format!(
                        "TypeError: expected str, bytes or os.PathLike object, not {}",
                        py_type_name(other)
                    ));
                }
            },
        };
        let resolved = py_resolve(&py_expanduser(&p));
        return Ok(path_marker(&resolved));
    }
    for env_key in ["OKF_PATTERNS_PATH"] {
        if let Ok(env_val) = std::env::var(env_key) {
            let env_p = strip(&env_val);
            if !env_p.is_empty() {
                let p = py_expanduser(Path::new(&env_p));
                return Ok(path_marker(&py_resolve(&p)));
            }
        }
    }
    let default_p = py_resolve(&py_expanduser(Path::new("~/shared-okf-patterns")));
    if std::fs::metadata(&default_p).is_ok() {
        return Ok(path_marker(&default_p));
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let script_dir = cwd.join("scripts");
    let sibling = script_dir
        .parent()
        .and_then(|p| p.parent().map(|pp| pp.join("shared-okf-patterns")))
        .unwrap_or_else(|| PathBuf::from("shared-okf-patterns"));
    let script_parent = script_dir.parent().and_then(|p| p.parent()).map(py_resolve);
    if script_parent.as_deref() == Some(py_resolve(&py_home_dir()).as_path())
        && std::fs::metadata(&sibling).is_ok()
    {
        return Ok(path_marker(&py_resolve(&sibling)));
    }
    Ok(path_marker(&default_p))
}

impl Default for FederationDefaults {
    fn default() -> Self {
        Self
    }
}

pub struct FederationDefaults;

fn default_allowlist() -> Vec<String> {
    DEFAULT_ALLOWLISTED_DOMAINS
        .iter()
        .map(|s| s.to_string())
        .collect()
}

pub fn list_ce_patterns_catalog(ce_patterns_root: Option<Value>) -> Result<Vec<Value>, String> {
    let ce_root = path_of_marker(&resolve_ce_patterns_root(ce_patterns_root)?)?;
    if std::fs::metadata(&ce_root).is_err() {
        return Ok(Vec::new());
    }
    let mut catalog: Vec<Value> = Vec::new();
    for folder in ["wiki/concepts", "wiki/patterns"] {
        let dir_path = ce_root.join(folder);
        if !std::fs::metadata(&dir_path)
            .map(|m| m.is_dir())
            .unwrap_or(false)
        {
            continue;
        }
        let mut md_files: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir_path) {
            for entry in rd.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".md") {
                    md_files.push(path);
                }
            }
        }
        md_files.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
        for md_file in md_files {
            let content = match std::fs::read(&md_file) {
                Ok(bytes) => String::from_utf8_lossy(&bytes).to_string(),
                Err(_) => continue,
            };
            let mut fm: Value = json!({});
            let mut yaml_text: Option<String> = None;
            let mut body = content.clone();
            if content.starts_with("---") {
                let parts: Vec<&str> = content.splitn(3, "---").collect();
                if parts.len() >= 3 {
                    yaml_text = Some(parts[1].to_string());
                    let parsed = vault_lint_rs::port::parse_simple_yaml(parts[1].to_string())?;
                    if parsed.is_object() {
                        fm = parsed;
                    }
                    body = strip(parts[2]);
                }
            }
            let fm_title = fm
                .get("title")
                .cloned()
                .filter(truthy)
                .map(|v| value_str(&v))
                .unwrap_or_else(|| stem_of(&md_file));
            let title = strip(&fm_title);
            let plain = vault_query_rs::port::build_plain_excerpt(&body, 260).unwrap_or_default();
            let rel_obj = md_file.strip_prefix(&ce_root).unwrap_or(&md_file);
            let rel_path = pure_path_string(&rel_obj.to_string_lossy()).replace('\\', "/");
            let raw_tags = fm.get("tags").cloned().unwrap_or_else(|| json!([]));
            let tags: Vec<Value> = match &raw_tags {
                Value::Array(arr) => arr
                    .iter()
                    .map(|t| strip(&value_str(t)))
                    .filter(|s| !s.is_empty())
                    .map(Value::String)
                    .collect(),
                _ => Vec::new(),
            };
            let fm_map = fm.as_object().cloned().unwrap_or_default();
            let status_val = fm_map
                .get("status")
                .cloned()
                .filter(truthy)
                .map(|v| value_str(&v))
                .unwrap_or_else(|| "stable".to_string());
            let updated_val = fm_map
                .get("updated")
                .cloned()
                .filter(truthy)
                .or_else(|| fm_map.get("created").cloned().filter(truthy))
                .map(|v| value_str(&v))
                .unwrap_or_default();
            let excerpt = if clen(&plain) > 260 {
                format!("{}...", take_chars(&plain, 260))
            } else {
                take_chars(&plain, 260)
            };
            let markdown = take_chars(&body, 18000);
            let products = detect_canonical_products(content.clone())?;
            catalog.push(json!({
                "id": format!("shared-patterns://{rel_path}"),
                "rel_path": rel_path,
                "full_path": md_file.to_string_lossy(),
                "concept_id": normalize_okf_concept_id(stem_of(&md_file))?,
                "label": title,
                "group": "ce_pattern",
                "type": if folder.ends_with("patterns") { "pattern" } else { "concept" },
                "status": status_val,
                "updated": updated_val,
                "frontmatter": fm,
                "yaml_text": yaml_text,
                "tags": tags,
                "products": products,
                "excerpt": excerpt,
                "markdown": markdown,
            }));
        }
    }
    let _ = FederationDefaults;
    Ok(catalog)
}

pub fn normalize_okf_concept_id(title_or_stem: String) -> Result<String, String> {
    let re = rx_ci(r"\s*\[[^\]]+\]\s*$")?;
    let cleaned = re.replace_all(&title_or_stem, "").to_string();
    let cleaned = remove_suffix(&cleaned, ".md").trim().to_lowercase();
    let sep_re = rx("[^a-z0-9]+")?;
    let cleaned = sep_re.replace_all(&cleaned, "-").to_string();
    let cleaned = cleaned.trim_matches('-').to_string();
    if cleaned.is_empty() {
        Ok("unnamed-concept".to_string())
    } else {
        Ok(cleaned)
    }
}

fn decode_tuple_items(v: &Value) -> Vec<Value> {
    match v {
        Value::Object(o) => match o.get("$tuple") {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        },
        Value::Array(a) => a.clone(),
        _ => Vec::new(),
    }
}

pub fn defang_non_allowlisted_links(
    markdown_text: String,
    allowlisted_domains: Option<Value>,
) -> Result<Value, String> {
    let domains: Vec<String> = match &allowlisted_domains {
        None | Some(Value::Null) => default_allowlist(),
        Some(v) => {
            let items = decode_tuple_items(v);
            let mut out: Vec<String> = Vec::new();
            for item in items {
                match item {
                    Value::String(s) => out.push(s),
                    other => {
                        return Err(format!(
                            "TypeError: can only concatenate str (not \"{}\") to str",
                            py_type_name(&other)
                        ));
                    }
                }
            }
            out
        }
    };
    let notes: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let md_re = rx(r"\[([^\]]+)\]\((https?://[^)\s]+)\)")?;
    let updated = md_re
        .replace_all(&markdown_text, |caps: &fancy_regex::Captures<'_, str>| {
            let label = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let url = strip(caps.get(2).map(|m| m.as_str()).unwrap_or(""));
            if url.starts_with("http://") {
                notes
                    .borrow_mut()
                    .push(format!("Defanged insecure http:// link: {url}"));
                return format!("{label} (`{url}`)");
            }
            if url.starts_with("https://") {
                let domain_re = Regex::new(r"^https://([^/:\s]+)").ok();
                let domain = domain_re
                    .and_then(|r| r.captures(&url).ok().flatten())
                    .and_then(|c| c.get(1).map(|m| m.as_str().to_lowercase()))
                    .unwrap_or_default();
                if domains
                    .iter()
                    .any(|d| domain == *d || domain.ends_with(&format!(".{d}")))
                {
                    return caps
                        .get(0)
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_default();
                }
                notes.borrow_mut().push(format!(
                    "Defanged non-allowlisted external domain: {domain}"
                ));
                return format!("{label} (`{url}`)");
            }
            caps.get(0)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default()
        })
        .to_string();

    let bare_re = rx(r"(^|[\s(])(https?://[^\s)`]+)")?;
    let updated = bare_re
        .replace_all(&updated, |caps: &fancy_regex::Captures<'_, str>| {
            let prefix = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let url0 = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let url = url0.trim_end_matches(['.', ',', ';', ':']).to_string();
            let trailing: String = url0.chars().skip(clen(&url)).collect();
            if url.starts_with("http://") {
                notes
                    .borrow_mut()
                    .push(format!("Defanged insecure bare http:// URL: {url}"));
                return format!("{prefix}`{url}`{trailing}");
            }
            let domain_re = Regex::new(r"^https://([^/:\s]+)").ok();
            let domain = domain_re
                .and_then(|r| r.captures(&url).ok().flatten())
                .and_then(|c| c.get(1).map(|m| m.as_str().to_lowercase()))
                .unwrap_or_default();
            if domains
                .iter()
                .any(|d| domain == *d || domain.ends_with(&format!(".{d}")))
            {
                return caps
                    .get(0)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default();
            }
            notes.borrow_mut().push(format!(
                "Defanged non-allowlisted bare URL domain: {domain}"
            ));
            format!("{prefix}`{url}`{trailing}")
        })
        .to_string();
    let notes = notes.into_inner();
    Ok(json!({"$tuple": [updated, notes]}))
}

fn unwrap_wikilinks_in_segment(segment: &str, count: &RefCell<usize>) -> Result<String, String> {
    let aliased = rx(r"\[\[([^\[\]|\n]{1,512})\\?\|([^\[\]\n]{1,512})\]\]")?;
    let seg = aliased
        .replace_all(segment, |caps: &fancy_regex::Captures<'_, str>| {
            *count.borrow_mut() += 1;
            strip(caps.get(2).map(|m| m.as_str()).unwrap_or(""))
        })
        .to_string();
    let plain = rx(r"\[\[([^\[\]\n]{1,512})\]\]")?;
    let seg = plain
        .replace_all(&seg, |caps: &fancy_regex::Captures<'_, str>| {
            *count.borrow_mut() += 1;
            let raw_target = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
            let last = raw_target.split('/').next_back().unwrap_or("");
            strip(remove_suffix(last, ".md"))
        })
        .to_string();
    Ok(seg)
}

pub fn polish_markdown_for_okf_export(markdown_body: String) -> Result<Value, String> {
    let mut polish_notes: Vec<String> = Vec::new();
    let mut polished = markdown_body;
    let footer_pattern = r"(?:\n+---\s*)?\n+##+\s+(?:[🔗🧭📚]\s*)?Related Notes[^\n]*\n[\s\S]*$";
    let footer = rx_ci(footer_pattern)?;
    if footer
        .is_match(&polished)
        .map_err(|e| format!("re.error: {e}"))?
    {
        polished = footer
            .replace_all(&polished, "")
            .to_string()
            .trim_end()
            .to_string();
        polish_notes.push(
            "Stripped trailing 'Related Notes / Vault Assets' section for standalone OKF export"
                .to_string(),
        );
    }

    let wikilink_count = RefCell::new(0usize);
    let fence_re = rx(r"```[\s\S]*?```")?;
    let mut parts: Vec<String> = Vec::new();
    let mut pos = 0usize;
    for m in fence_re.find_iter(&polished).flatten() {
        parts.push(polished[pos..m.start()].to_string());
        parts.push(m.as_str().to_string());
        pos = m.end();
    }
    parts.push(polished[pos..].to_string());
    let mut idx = 0usize;
    while idx < parts.len() {
        parts[idx] = unwrap_wikilinks_in_segment(&parts[idx], &wikilink_count)?;
        idx += 2;
    }
    let polished = parts.concat().trim().to_string();
    let count = wikilink_count.into_inner();
    if count > 0 {
        polish_notes.push(format!(
            "Unwrapped {count} internal [[wikilink]] reference(s) into standalone prose"
        ));
    }
    Ok(json!({"$tuple": [polished, polish_notes]}))
}

fn getpass_user() -> String {
    for key in ["LOGNAME", "USER", "LNAME", "USERNAME"] {
        if let Ok(val) = std::env::var(key) {
            let v = strip(&val);
            if !v.is_empty() {
                return v;
            }
        }
    }
    String::new()
}

pub fn resolve_caller_ldap() -> Result<String, String> {
    for env_key in ["USER", "LOGNAME", "USERNAME"] {
        if let Ok(val) = std::env::var(env_key) {
            let val = strip(&val);
            if !val.is_empty() && !matches!(val.as_str(), "root" | "nobody" | "cloud-ce") {
                return Ok(val.split('@').next().unwrap_or("").trim().to_lowercase());
            }
        }
    }
    let user = getpass_user();
    if !user.is_empty() && !matches!(user.as_str(), "root" | "nobody" | "cloud-ce") {
        return Ok(user.split('@').next().unwrap_or("").trim().to_lowercase());
    }
    Ok("cloud-ce".to_string())
}

pub fn sanitize_query_for_federation(
    query: String,
    obsidian_vault_root: Option<Value>,
) -> Result<Value, String> {
    let cleaned = vault_query_rs::port::normalize_query_for_dlp(Value::String(query.clone()))?;
    let mut cleaned = strip(&cleaned);
    let mut redactions: Vec<String> = Vec::new();

    let mut anonymizations: Map<String, Value> = Map::new();
    for (k, v) in sync_patterns_rs::port::DEFAULT_CUSTOMER_ANONYMIZATIONS {
        anonymizations.insert(k.to_string(), Value::String(v.to_string()));
    }
    if let Some(v_root) = &obsidian_vault_root
        && truthy(v_root)
    {
        let root = path_method(v_root, "exists")?;
        if std::fs::metadata(&root).is_ok() {
            if let Ok(Value::Object(extra)) =
                sync_patterns_rs::port::load_custom_denylist(Some(v_root.clone()))
            {
                for (k, v) in extra {
                    anonymizations.insert(k, v);
                }
            }
            let entity_map_val =
                sync_patterns_rs::port::build_entity_archetype_map(Some(v_root.clone()), None)?;
            let tuple = tuple_items(&entity_map_val);
            if let Some(Value::Object(entity_map)) = tuple.first() {
                for (cust_name, archetype) in entity_map {
                    if !anonymizations.contains_key(cust_name) {
                        anonymizations.insert(cust_name.clone(), archetype.clone());
                    }
                }
            }
            let discovered = sync_patterns_rs::port::discover_customer_entities(v_root.clone())?;
            for cust in set_marker_items(&discovered) {
                if !anonymizations.contains_key(&cust) {
                    anonymizations.insert(cust, json!("Enterprise Customer"));
                }
            }
            let egress =
                sync_patterns_rs::port::collect_egress_customer_names(Some(v_root.clone()))?;
            for cust in set_marker_items(&egress) {
                if !anonymizations.contains_key(&cust) {
                    anonymizations.insert(cust, json!("Enterprise Customer"));
                }
            }
        }
    }
    let expanded = vault_query_rs::port::expand_customer_anonymization_variants(Value::Object(
        anonymizations,
    ))?;
    let mut pairs: Vec<(String, Value)> = match expanded {
        Value::Object(o) => o.into_iter().collect(),
        _ => Vec::new(),
    };
    pairs.sort_by_key(|p| std::cmp::Reverse(p.0.chars().count()));

    let mut fallback_industry = String::new();
    for (cust_name, replacement_val) in &pairs {
        if cust_name.chars().count() < 2 {
            continue;
        }
        let pattern = sync_patterns_rs::port::build_customer_regex(cust_name)?;
        if pattern
            .is_match(&cleaned)
            .map_err(|e| format!("re.error: {e}"))?
        {
            let replacement = value_str(replacement_val);
            if fallback_industry.is_empty() {
                fallback_industry = replacement;
            }
            cleaned = pattern.replace_all(&cleaned, "").to_string();
            redactions.push(format!(
                "Redacted customer '{cust_name}' (stripped from outbound federated query)"
            ));
        }
    }

    let sha_hits = sync_patterns_rs::port::scan_sha256_entities_in_text(cleaned.clone(), None, 6)?;
    for hit in sha_hits.iter().rev() {
        let parts = tuple_items(hit);
        let start_off = parts.first().and_then(Value::as_i64).unwrap_or(0).max(0) as usize;
        let end_off = parts.get(1).and_then(Value::as_i64).unwrap_or(0).max(0) as usize;
        let span_txt = parts.get(2).map(value_str).unwrap_or_default();
        let arch = parts.get(3).map(value_str).unwrap_or_default();
        if fallback_industry.is_empty() {
            fallback_industry = arch;
        }
        let chars: Vec<char> = cleaned.chars().collect();
        let start = start_off.min(chars.len());
        let end = end_off.min(chars.len()).max(start);
        let mut next: String = chars[..start].iter().collect();
        next.push(' ');
        next.extend(chars[end..].iter());
        cleaned = strip(&next);
        redactions.push(format!(
            "Redacted customer '{span_txt}' (stripped from outbound federated query)"
        ));
    }

    let ws_re = rx(r"\s+")?;
    cleaned = strip(ws_re.replace_all(&cleaned, " ").as_ref());
    if cleaned.is_empty() && !fallback_industry.is_empty() {
        cleaned = fallback_industry;
    }

    let local_re = rx(LOCAL_PATH_PATTERN)?;
    if local_re
        .is_match(&cleaned)
        .map_err(|e| format!("re.error: {e}"))?
    {
        cleaned = strip(local_re.replace_all(&cleaned, "").as_ref());
        redactions.push("Scrubbed local workstation path".to_string());
    }

    let violations = sync_patterns_rs::port::check_content_security(cleaned.clone())?;
    if !violations.is_empty() {
        for pat in sync_patterns_rs::port::BLOCKED_KEYWORD_PATTERNS {
            let re = rx(&format!("(?i){pat}"))?;
            cleaned = strip(re.replace_all(&cleaned, "").as_ref());
        }
        redactions.extend(violations);
    }

    cleaned = strip(ws_re.replace_all(&cleaned, " ").as_ref());
    let triggered = !redactions.is_empty();
    Ok(json!({
        "original_query": query,
        "sanitized_query": cleaned,
        "dlp_triggered": triggered,
        "dlp_modified": triggered,
        "redactions": redactions,
    }))
}

pub fn verify_ce_patterns_isolation(
    note_path: Value,
    ce_patterns_root: Option<Value>,
    obsidian_vault_root: Option<Value>,
) -> Result<Value, String> {
    let note_pathbuf = path_method(&note_path, "expanduser")?;
    let resolved = py_resolve(&py_expanduser(&note_pathbuf));
    let ce_root = path_of_marker(&resolve_ce_patterns_root(ce_patterns_root)?)?;
    let obs_root: PathBuf = match &obsidian_vault_root {
        Some(v) if truthy(v) => {
            let p = path_method(v, "expanduser")?;
            py_resolve(&py_expanduser(&p))
        }
        _ => {
            let cwd_val =
                path_marker(&std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let found = vault_lint_rs::port::find_vault_root(cwd_val)?;
            path_of_marker(&found)?
        }
    };
    if std::fs::metadata(&obs_root).is_ok()
        && (resolved == obs_root || resolved.starts_with(&obs_root))
    {
        return Err(format!(
            "SecurityException: Hard Air-Gap Violation: '{}' is inside personal ObsidianVault ('{}'). Promote patterns via `/vault-share` to the shared patterns repository first.",
            resolved.to_string_lossy(),
            obs_root.to_string_lossy()
        ));
    }
    if resolved != ce_root && !resolved.starts_with(&ce_root) {
        return Err(format!(
            "SecurityException: Source Isolation Violation: '{}' is outside shared patterns repository ('{}').",
            resolved.to_string_lossy(),
            ce_root.to_string_lossy()
        ));
    }
    let rel = resolved
        .strip_prefix(&ce_root)
        .map(|p| pure_path_string(&p.to_string_lossy()))
        .unwrap_or_default();
    let parts: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() < 2 || parts[0] != "wiki" || (parts[1] != "concepts" && parts[1] != "patterns") {
        return Err(format!(
            "SecurityException: Directory Boundary Violation: '{}' must reside under 'wiki/concepts/' or 'wiki/patterns/'.",
            rel
        ));
    }
    Ok(json!({"$tuple": [path_marker(&resolved), path_marker(&ce_root)]}))
}

#[allow(dead_code)]
fn _unused_types(_a: &HashMap<String, String>, _b: &HashSet<String>) {}
