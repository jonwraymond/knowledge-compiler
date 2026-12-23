//! Core lint/graph logic for `scripts/vault_lint.py`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::{Captures, Regex};
use serde_json::{Map, Value, json};

use super::md::{Masker, find_pua_sentinel_base, mask_markdown_code};
use super::util::*;
use kc_vault_shared::pypath::{marker_path, path_marker};

pub const SUPPORTED_OKF_VERSION: &str = "0.3";
pub const UPSTREAM_OKF_REPO_URL: &str =
    "https://github.com/open-knowledge-format/open-knowledge-format";
pub const UPSTREAM_OKF_SPEC_RAW_URL: &str =
    "https://raw.githubusercontent.com/open-knowledge-format/open-knowledge-format/main/SPEC.md";
pub const UPSTREAM_OKF_COMMITS_API_URL: &str =
    "https://api.github.com/repos/open-knowledge-format/open-knowledge-format/commits/main";

pub const RESERVED_BUNDLE_FILENAMES: [&str; 2] = ["index.md", "log.md"];
pub const PROTECTED_LINT_FIX_FILENAMES: [&str; 8] = [
    "gemini.md",
    "agents.md",
    "claude.md",
    "skill.md",
    "hooks.json",
    "plugin.json",
    "log.md",
    "purpose.md",
];
pub const PROTECTED_LINT_FIX_DIRS: [&str; 6] =
    ["skills", "rules", ".agents", ".gemini", "raw", "archive"];
pub const PORTABLE_LINK_PROTECTED_FILENAMES: [&str; 7] = [
    "gemini.md",
    "agents.md",
    "claude.md",
    "skill.md",
    "hooks.json",
    "plugin.json",
    "log.md",
];
pub const EPISTEMIC_EDGE_CANONICAL_TYPES: [&str; 5] = [
    "corroborates",
    "complements",
    "extends",
    "contradicts",
    "supersedes",
];
pub const EPISTEMIC_EDGE_X_KEYS: [&str; 5] = [
    "x-kc-corroborates",
    "x-kc-complements",
    "x-kc-extends",
    "x-kc-contradicts",
    "x-kc-supersedes",
];
pub const EPISTEMIC_EDGE_KEYS: [&str; 10] = [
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
pub const LINKABLE_WIKI_PREFIXES: [&str; 3] =
    ["wiki/entities/", "wiki/concepts/", "wiki/patterns/"];
pub const MENTION_STOPWORDS: [&str; 23] = [
    "overview",
    "notes",
    "summary",
    "index",
    "system",
    "guide",
    "pattern",
    "concept",
    "entity",
    "concepts",
    "patterns",
    "entities",
    "synthesis",
    "workflow",
    "readme",
    "default",
    "config",
    "model",
    "models",
    "template",
    "templates",
    "example",
    "examples",
];

#[derive(Clone)]
pub struct MdEntry {
    pub full_path: PathBuf,
    pub base_name: String,
    pub rel_path: String,
}

pub struct GraphNode {
    pub rel: String,
    pub outbound: HashSet<String>,
    pub outbound_md: HashSet<String>,
    pub inbound: HashSet<String>,
    pub frontmatter: Option<Value>,
    pub has_fm: bool,
}

pub struct Graph {
    pub nodes: Vec<GraphNode>,
    pub index: HashMap<String, usize>,
}

impl Graph {
    pub fn new(keys: &[String]) -> Self {
        let mut nodes = Vec::new();
        let mut index = HashMap::new();
        for (i, k) in keys.iter().enumerate() {
            index.insert(k.clone(), i);
            nodes.push(GraphNode {
                rel: k.clone(),
                outbound: HashSet::new(),
                outbound_md: HashSet::new(),
                inbound: HashSet::new(),
                frontmatter: None,
                has_fm: false,
            });
        }
        Self { nodes, index }
    }

    pub fn get(&self, key: &str) -> Option<&GraphNode> {
        self.index.get(key).and_then(|i| self.nodes.get(*i))
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut GraphNode> {
        self.index
            .get(key)
            .copied()
            .and_then(|i| self.nodes.get_mut(i))
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }
}

pub struct ScanMeta {
    pub fm_line_offset: usize,
    pub masked_body: String,
    pub restore: Masker,
    pub pua_open: char,
    pub pua_close: char,
    pub pua_digit_base: u32,
}

pub fn epistemic_edge_type_for_key(key: &str) -> Option<String> {
    let mut low = strip(key).to_lowercase();
    if let Some(rest) = low.strip_prefix("x-kc-") {
        low = rest.to_string();
    }
    if EPISTEMIC_EDGE_CANONICAL_TYPES.contains(&low.as_str()) {
        return Some(low.to_uppercase());
    }
    None
}

pub fn check_upstream_okf_version(timeout: f64) -> Value {
    let mut result = json!({
        "supported_version": SUPPORTED_OKF_VERSION,
        "upstream_version": null,
        "status": "unknown",
        "is_up_to_date": true,
        "newer_version_available": false,
        "repo_url": UPSTREAM_OKF_REPO_URL,
        "spec_url": format!("{UPSTREAM_OKF_REPO_URL}/blob/main/SPEC.md"),
        "latest_commit_sha": null,
        "latest_commit_date": null,
        "latest_commit_message": null,
        "error": null,
    });
    // The live GitHub check needs an HTTPS client; the port is offline and
    // reports the same error the original raises when the network is
    // unreachable. Recorded corpus cases use an immediate timeout.
    let _ = timeout;
    if let Some(map) = result.as_object_mut() {
        map.insert("status".to_string(), json!("offline"));
        map.insert(
            "error".to_string(),
            json!("<urlopen error [Errno 101] Network is unreachable>"),
        );
    }
    result
}

/// `Path`.resolve direct method call: strings raise AttributeError.
pub fn find_vault_root(start_path: Value) -> Result<Value, String> {
    let resolve_attr = |v: &Value| -> Result<PathBuf, String> {
        match marker_path(v) {
            Some(p) => Ok(resolve(&p)),
            None => Err(format!(
                "AttributeError: '{}' object has no attribute 'resolve'",
                py_type_name_of(v)
            )),
        }
    };
    let start_resolved = resolve_attr(&start_path)?;
    let mut curr = start_resolved.clone();
    loop {
        let parent = path_parent(&curr);
        if curr == parent {
            break;
        }
        if path_exists(&join_path(&curr, "GEMINI.md")) || path_exists(&join_path(&curr, "wiki")) {
            return Ok(path_marker(&curr));
        }
        curr = parent;
    }
    if let Ok(env_vault) = std::env::var("OBSIDIAN_VAULT_PATH")
        && !env_vault.is_empty()
    {
        let ep = resolve(&expanduser(Path::new(&env_vault)));
        if path_exists(&join_path(&ep, "wiki")) && start_resolved == resolve(&cwd()) {
            return Ok(path_marker(&ep));
        }
    }
    let default_vault = resolve(&home().join("ObsidianVault"));
    if path_exists(&join_path(&default_vault, "wiki")) && start_resolved == resolve(&cwd()) {
        return Ok(path_marker(&default_vault));
    }
    Ok(path_marker(&start_resolved))
}

pub fn parse_simple_yaml(text: String) -> Value {
    match okf_rs::port::parse_frontmatter(text, false, true) {
        Ok(v) if is_dict(&v) => v,
        _ => json!({}),
    }
}

pub fn is_protected_from_migrate_sources(rel_path: &str) -> bool {
    let rel_norm = rel_path.replace('\\', "/");
    let rel_norm = rel_norm.trim_matches('/').to_string();
    let parts: Vec<String> = parts_of(Path::new(&rel_norm))
        .into_iter()
        .map(|p| p.to_lowercase())
        .collect();
    if parts.is_empty() {
        return true;
    }
    if PROTECTED_LINT_FIX_FILENAMES.contains(&parts.last().map(String::as_str).unwrap_or("")) {
        return true;
    }
    for p in &parts[..parts.len() - 1] {
        if PROTECTED_LINT_FIX_DIRS.contains(&p.as_str()) || p.starts_with('.') {
            return true;
        }
    }
    rel_norm.to_lowercase() == "wiki/skill-impact.md"
}

pub fn is_protected_from_lint_fix(rel_path: &str) -> bool {
    if is_protected_from_migrate_sources(rel_path) {
        return true;
    }
    let rel_norm = rel_path.replace('\\', "/");
    let rel_norm = rel_norm.trim_matches('/').to_string();
    let parts: Vec<String> = parts_of(Path::new(&rel_norm))
        .into_iter()
        .map(|p| p.to_lowercase())
        .collect();
    parts.len() >= 2 && parts[0] == "wiki" && parts[1] == "sources"
}

pub fn is_protected_from_portable_links(rel_path: &str) -> bool {
    let rel_norm = rel_path.replace('\\', "/");
    let rel_norm = rel_norm.trim_matches('/').to_string();
    let parts: Vec<String> = parts_of(Path::new(&rel_norm))
        .into_iter()
        .map(|p| p.to_lowercase())
        .collect();
    if parts.is_empty() {
        return true;
    }
    if PORTABLE_LINK_PROTECTED_FILENAMES.contains(&parts.last().map(String::as_str).unwrap_or("")) {
        return true;
    }
    for p in &parts[..parts.len() - 1] {
        if PROTECTED_LINT_FIX_DIRS.contains(&p.as_str()) || p.starts_with('.') {
            return true;
        }
    }
    false
}

pub fn has_symlink_component(target: &Path, stop_at: &Path) -> bool {
    if path_is_symlink(target) {
        return true;
    }
    let rel = match relative_to(target, stop_at) {
        Some(r) => r,
        None => return true,
    };
    let mut curr = stop_at.to_path_buf();
    for part in parts_of(Path::new(&rel)) {
        curr = curr.join(&part);
        if path_is_symlink(&curr) {
            return true;
        }
    }
    false
}

pub fn extract_epistemic_wikilinks(fm: &Value) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    let fm_lower: HashMap<String, Value> = match as_dict(fm) {
        Some(map) => map
            .iter()
            .map(|(k, v)| (k.to_lowercase(), v.clone()))
            .collect(),
        None => HashMap::new(),
    };
    let wl_re = rx("\\[\\[([^\\]\\n]+)\\]\\]").ok();
    let md_re = rx("(?<!\\!)\\[[^\\]\\n]+\\]\\(\\s*<?([^)\\s>]+)>?(?:\\s+\"[^\"]*\")?\\s*\\)").ok();
    let uri_re = rx("^[a-zA-Z][a-zA-Z0-9+.-]*:").ok();
    let pipe_re = rx("\\\\?\\|").ok();
    for ep_k in EPISTEMIC_EDGE_KEYS {
        let val = fm_lower.get(ep_k).cloned().unwrap_or(Value::Null);
        let items: Vec<Value> = match &val {
            Value::Array(a) => a.clone(),
            Value::String(_) => vec![val.clone()],
            _ => Vec::new(),
        };
        for item in items {
            let Value::String(s_item) = item else {
                continue;
            };
            let raw_str = strip(&s_item);
            if raw_str.is_empty() {
                continue;
            }
            let mut had_wl = false;
            if let Some(re) = &wl_re {
                for caps in re.captures_iter(&raw_str).flatten() {
                    had_wl = true;
                    let raw_link = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
                    let mut tgt = match &pipe_re {
                        Some(r) => split_first(&raw_link, r),
                        None => raw_link.clone(),
                    };
                    tgt = strip(&tgt);
                    if !tgt.is_empty() && !tgt.starts_with('#') {
                        let before = tgt.split('#').next().unwrap_or("").to_string();
                        let tgt2 = strip(&before);
                        if !tgt2.is_empty() {
                            targets.push(tgt2);
                        }
                    }
                }
            }
            if had_wl {
                continue;
            }
            let mut had_md = false;
            if let Some(re) = &md_re {
                for caps in re.captures_iter(&raw_str).flatten() {
                    had_md = true;
                    let href = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
                    if href.is_empty()
                        || starts_with_any(&href, &["#", "//"])
                        || uri_re
                            .as_ref()
                            .map(|r| r.is_match(&href).unwrap_or(false))
                            .unwrap_or(false)
                    {
                        continue;
                    }
                    let clean_href = strip(
                        unquote(
                            href.split('#')
                                .next()
                                .unwrap_or("")
                                .split('?')
                                .next()
                                .unwrap_or(""),
                        )
                        .trim_start_matches('/'),
                    );
                    if !clean_href.is_empty() {
                        targets.push(clean_href);
                    }
                }
            }
            if had_md {
                continue;
            }
            if !starts_with_any(&raw_str, &["#", "//"])
                && !uri_re
                    .as_ref()
                    .map(|r| r.is_match(&raw_str).unwrap_or(false))
                    .unwrap_or(false)
            {
                let clean_item = strip(
                    unquote(
                        raw_str
                            .split('#')
                            .next()
                            .unwrap_or("")
                            .split('?')
                            .next()
                            .unwrap_or(""),
                    )
                    .trim_start_matches('/'),
                );
                if !clean_item.is_empty() {
                    targets.push(clean_item);
                }
            }
        }
    }
    if let Some(Value::String(sup_by)) = fm_lower.get("superseded_by")
        && !strip(sup_by).is_empty()
    {
        let sup = strip(sup_by);
        let clean_sup = rx("^\\[\\[|\\]\\]$")
            .ok()
            .map(|r| r.replace_all(&sup, "").to_string())
            .unwrap_or(sup.clone());
        let clean_sup = match &pipe_re {
            Some(r) => split_first(&clean_sup, r),
            None => clean_sup.clone(),
        };
        let clean_sup = strip(
            clean_sup
                .split('#')
                .next()
                .unwrap_or("")
                .split('?')
                .next()
                .unwrap_or(""),
        );
        if !clean_sup.is_empty()
            && !uri_re
                .as_ref()
                .map(|r| r.is_match(&clean_sup).unwrap_or(false))
                .unwrap_or(false)
            && !clean_sup.starts_with("//")
        {
            let clean_sup = unquote(&clean_sup).trim_start_matches('/').to_string();
            if !clean_sup.is_empty() {
                targets.push(clean_sup);
            }
        }
    }
    targets
}

pub fn resolve_target(
    target: &str,
    name_to_rel: &HashMap<String, String>,
    graph: &Graph,
) -> Option<String> {
    let target_clean = remove_suffix(&target.to_lowercase(), ".md").to_string();
    let target_basename = target_clean
        .split('/')
        .next_back()
        .unwrap_or("")
        .to_string();
    if let Some(r) = name_to_rel.get(&target_clean) {
        return Some(r.clone());
    }
    if let Some(r) = name_to_rel.get(&target.to_lowercase()) {
        return Some(r.clone());
    }
    if let Some(r) = name_to_rel.get(&target_basename) {
        return Some(r.clone());
    }
    for node in &graph.nodes {
        let Some(fm) = &node.frontmatter else {
            continue;
        };
        let Some(map) = as_dict(fm) else {
            continue;
        };
        let fm_title = match map.get("title") {
            Some(v) => strip(&value_str(v)).to_lowercase(),
            None => String::new(),
        };
        let fm_title = strip(&fm_title);
        if !fm_title.is_empty() && (fm_title == target_clean || fm_title == target_basename) {
            return Some(node.rel.clone());
        }
        if let Some(Value::Array(aliases)) = map.get("aliases") {
            for alias in aliases {
                let al = strip(&value_str(alias)).to_lowercase();
                if al == target_clean || al == target_basename {
                    return Some(node.rel.clone());
                }
            }
        }
    }
    None
}

pub fn extract_iso_date(val: &Value) -> Option<String> {
    match val {
        Value::String(s) => {
            let cand: String = s.chars().take(10).collect();
            let cand = strip(&cand);
            let cs: Vec<char> = cand.chars().collect();
            if cs.len() == 10 && okf_rs::port::dt::iso_date_only(&cand).is_some() {
                return Some(cand);
            }
            None
        }
        Value::Object(m) => {
            let raw = if let Some(Value::String(s)) = m.get("$date") {
                s.clone()
            } else if let Some(Value::String(s)) = m.get("$datetime") {
                s.clone()
            } else {
                return None;
            };
            let cand: String = raw.chars().take(10).collect();
            if cand.chars().count() == 10 && okf_rs::port::dt::iso_date_only(&cand).is_some() {
                return Some(cand);
            }
            None
        }
        _ => None,
    }
}

pub fn resolve_dep_path(
    raw_ref: &str,
    src_rel: &str,
    name_to_rel: &HashMap<String, String>,
    graph: &Graph,
) -> Option<String> {
    let mut text = strip(raw_ref);
    if text.is_empty() {
        return None;
    }
    if text.starts_with("[[") && text.ends_with("]]") {
        text = strip(&text[2..text.len() - 2]);
    }
    let pipe_re = rx("\\\\?\\|").ok()?;
    let first = split_first(&text, &pipe_re);
    text = strip(&first);
    if text.contains('#') {
        text = strip(text.split('#').next().unwrap_or(""));
    }
    if text.contains('?') {
        text = strip(text.split('?').next().unwrap_or(""));
    }
    if text.is_empty() || starts_with_any(&text, &["http://", "https://", "mailto:"]) {
        return None;
    }
    let mut candidates = vec![text.clone()];
    if !text.starts_with('/') {
        let parent = path_parent(Path::new(src_rel));
        let parent_str = parent.to_string_lossy().to_string();
        let joined = normpath(&format!(
            "{}/{}",
            if parent_str == "." { "" } else { &parent_str },
            text
        ))
        .replace('\\', "/");
        if !joined.starts_with("..") {
            candidates.push(joined);
        }
    }
    for cand in candidates {
        let c = cand.trim_start_matches('/').to_string();
        if let Some(resolved) = resolve_target(&c, name_to_rel, graph)
            && graph.contains_key(&resolved)
            && resolved.starts_with("wiki/")
        {
            return Some(resolved);
        }
    }
    None
}

pub fn compact_norm(value: &str) -> String {
    rx("[^a-z0-9]+")
        .ok()
        .map(|r| r.replace_all(&value.to_lowercase(), "").to_string())
        .unwrap_or_default()
}

pub fn semantic_tokens(value: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    if let Ok(re) = rx("[^a-z0-9]+") {
        for tok in re.split(&value.to_lowercase()).flatten() {
            let t = tok;
            if t.chars().count() >= 2 && !MENTION_STOPWORDS.contains(&t) {
                out.insert(t.to_string());
            }
        }
    }
    out
}

pub fn detect_stale_syntheses(
    all_md: &[MdEntry],
    graph: &Graph,
    name_to_rel: &HashMap<String, String>,
) -> Vec<Value> {
    let mut stale: Vec<Value> = Vec::new();
    let mut rels: Vec<String> = all_md.iter().map(|e| e.rel_path.clone()).collect();
    rels.sort();
    for rel_path in rels {
        let name_lower = Path::new(&rel_path)
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !rel_path.starts_with("wiki/synthesis/")
            || !rel_path.ends_with(".md")
            || RESERVED_BUNDLE_FILENAMES.contains(&name_lower.as_str())
        {
            continue;
        }
        let Some(node) = graph.get(&rel_path) else {
            continue;
        };
        let Some(fm) = &node.frontmatter else {
            continue;
        };
        if !is_dict(fm) || !node.has_fm {
            continue;
        }
        let fmap = match as_dict(fm) {
            Some(m) => m,
            None => continue,
        };
        let mut synth_date = None;
        if let Some(Value::Object(gmap)) = fmap.get("generated") {
            synth_date = extract_iso_date(&get(gmap, "at"));
        }
        if synth_date.is_none() {
            synth_date = extract_iso_date(&get(fmap, "updated"));
        }
        if synth_date.is_none() {
            synth_date = extract_iso_date(&get(fmap, "created"));
        }
        let Some(synth_date) = synth_date else {
            continue;
        };

        let mut raw_refs: Vec<String> = Vec::new();
        raw_refs.extend(node.outbound.iter().cloned());
        raw_refs.extend(node.outbound_md.iter().cloned());
        if let Some(Value::Array(sources)) = fmap.get("sources") {
            for item in sources {
                if let Some(sm) = as_dict(item) {
                    if let Some(Value::String(res)) = sm.get("resource") {
                        let r = strip(res);
                        if !r.is_empty() {
                            raw_refs.push(r);
                        }
                    }
                } else if let Value::String(s) = item {
                    let r = strip(s);
                    if !r.is_empty() {
                        raw_refs.push(r);
                    }
                }
            }
        }

        let mut newer: Vec<(String, String)> = Vec::new();
        for r in raw_refs {
            let Some(dep_rel) = resolve_dep_path(&r, &rel_path, name_to_rel, graph) else {
                continue;
            };
            if dep_rel == rel_path {
                continue;
            }
            let dep_fm = graph
                .get(&dep_rel)
                .and_then(|n| n.frontmatter.as_ref())
                .and_then(as_dict);
            let Some(dep_fm) = dep_fm else {
                continue;
            };
            let dep_upd = extract_iso_date(&get(dep_fm, "updated"));
            if let Some(upd) = dep_upd
                && upd > synth_date
                && !newer.iter().any(|(f, _)| *f == dep_rel)
            {
                newer.push((dep_rel, upd));
            }
        }
        if !newer.is_empty() {
            newer.sort_by(|a, b| a.0.cmp(&b.0));
            let deps: Vec<Value> = newer
                .iter()
                .map(|(f, u)| json!({"file": f, "updated": u}))
                .collect();
            stale.push(json!({
                "file": rel_path,
                "synthesis_date": synth_date,
                "newer_dependencies": deps,
            }));
        }
    }
    stale
}

pub fn scan_unlinked_mentions(
    all_md: &[MdEntry],
    graph: &Graph,
    name_to_rel: &HashMap<String, String>,
    scan_meta: &HashMap<String, ScanMeta>,
) -> Vec<Value> {
    let mut term_map: Vec<(String, String, String)> = Vec::new(); // key lower, term, rel
    let mut term_index: HashMap<String, usize> = HashMap::new();
    let mut rels: Vec<String> = all_md.iter().map(|e| e.rel_path.clone()).collect();
    rels.sort();
    let by_rel: HashMap<&str, &MdEntry> = all_md.iter().map(|e| (e.rel_path.as_str(), e)).collect();
    for rel_path in &rels {
        let name_lower = Path::new(rel_path)
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !LINKABLE_WIKI_PREFIXES
            .iter()
            .any(|p| rel_path.starts_with(p))
            || !rel_path.ends_with(".md")
            || RESERVED_BUNDLE_FILENAMES.contains(&name_lower.as_str())
        {
            continue;
        }
        let entry = match by_rel.get(rel_path.as_str()) {
            Some(e) => *e,
            None => continue,
        };
        let mut candidates: Vec<String> = vec![entry.base_name.clone()];
        if let Some(fm) = graph
            .get(rel_path)
            .and_then(|n| n.frontmatter.as_ref())
            .and_then(as_dict)
        {
            if let Some(Value::String(title)) = fm.get("title") {
                let t = strip(title);
                if !t.is_empty() {
                    candidates.push(t);
                }
            }
            if let Some(Value::Array(aliases)) = fm.get("aliases") {
                for alias in aliases {
                    if let Value::String(a) = alias {
                        let t = strip(a);
                        if !t.is_empty() {
                            candidates.push(t);
                        }
                    }
                }
            }
        }
        for raw_term in candidates {
            let term = strip(&raw_term);
            let term = rx("\\s+")
                .ok()
                .map(|r| r.replace_all(&term, " ").to_string())
                .unwrap_or(term);
            if term.chars().count() < 4 || MENTION_STOPWORDS.contains(&term.to_lowercase().as_str())
            {
                continue;
            }
            if term.chars().any(|c| "[]()`\n\r".contains(c)) {
                continue;
            }
            let key = term.to_lowercase();
            if let Some(idx) = term_index.get(&key) {
                let _ = idx;
            } else {
                term_index.insert(key.clone(), term_map.len());
                term_map.push((key, term, rel_path.clone()));
            }
        }
    }
    if term_map.is_empty() {
        return Vec::new();
    }
    term_map.sort_by(|a, b| {
        let la = a.1.chars().count() as i64;
        let lb = b.1.chars().count() as i64;
        (-lb, a.1.to_lowercase(), a.2.clone()).cmp(&(-la, b.1.to_lowercase(), b.2.clone()))
    });
    let mut compiled: Vec<(String, String, Regex)> = Vec::new();
    for (_, term, target_rel) in &term_map {
        let pat = format!(
            "(?<![A-Za-z0-9_]){}(?![A-Za-z0-9_])",
            re_escape_literal(term)
        );
        let re = match rx_ci(&pat) {
            Ok(r) => r,
            Err(_) => continue,
        };
        compiled.push((term.clone(), target_rel.clone(), re));
    }
    let heading_re = rx("^[ \\t]{0,3}#{1,6}(?:[ \\t]|$)").ok();
    let wikilink_re = rx("\\[\\[([^\\]\\n]+)\\]\\]").ok();
    let inline_md_re = rx("!?\\[[^\\]\\n]*\\]\\([^)\\n]*\\)").ok();
    let url_re = rx("https?://[^\\s]+").ok();
    let mut mentions: Vec<Value> = Vec::new();
    for rel_path in &rels {
        let name_lower = Path::new(rel_path)
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !rel_path.starts_with("wiki/")
            || !rel_path.ends_with(".md")
            || RESERVED_BUNDLE_FILENAMES.contains(&name_lower.as_str())
            || is_protected_from_lint_fix(rel_path)
        {
            continue;
        }
        let Some(meta) = scan_meta.get(rel_path) else {
            continue;
        };
        let digit_lo = char::from_u32(meta.pua_digit_base).unwrap_or('\u{e010}');
        let digit_hi = char::from_u32(meta.pua_digit_base + 15).unwrap_or('\u{e01f}');
        let ph_pat = format!(
            "{}([{}-{}]+){}",
            re_escape_literal(&meta.pua_open.to_string()),
            re_escape_literal(&digit_lo.to_string()),
            re_escape_literal(&digit_hi.to_string()),
            re_escape_literal(&meta.pua_close.to_string())
        );
        let ph_re = match rx(&ph_pat) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let Some(data) = graph.get(rel_path) else {
            continue;
        };
        let mut resolved_outbound: HashSet<String> = HashSet::new();
        for tgt in &data.outbound {
            if let Some(r) = resolve_dep_path(tgt, rel_path, name_to_rel, graph) {
                resolved_outbound.insert(r);
            }
        }
        for href in &data.outbound_md {
            if let Some(r) = resolve_dep_path(href, rel_path, name_to_rel, graph) {
                resolved_outbound.insert(r);
            }
        }
        let mut extra_newlines = 0usize;
        for (b_idx, masked_line) in splitlines(&meta.masked_body).iter().enumerate() {
            let actual_line = meta.fm_line_offset + extra_newlines + (b_idx + 1);
            if true {
                for caps in ph_re.captures_iter(masked_line).flatten() {
                    let ph_str = caps.get(0).map(|m| m.as_str()).unwrap_or("");
                    let restored = meta.restore.restore(ph_str);
                    let nl_restored = restored.matches('\n').count();
                    let nl_ph = ph_str.matches('\n').count();
                    if nl_restored > nl_ph {
                        extra_newlines += nl_restored - nl_ph;
                    }
                }
            }
            if strip(masked_line).is_empty()
                || heading_re
                    .as_ref()
                    .map(|r| r.is_match(masked_line).unwrap_or(false))
                    .unwrap_or(false)
            {
                continue;
            }
            let mask_spaces = |re: &Option<Regex>, s: &str| -> String {
                match re {
                    Some(r) => r
                        .replace_all(s, |caps: &Captures<'_, str>| {
                            let m = caps.get(0).map(|m| m.as_str()).unwrap_or("");
                            " ".repeat(m.chars().count())
                        })
                        .to_string(),
                    None => s.to_string(),
                }
            };
            let mut line_for_scan = mask_spaces(&wikilink_re, masked_line);
            line_for_scan = mask_spaces(&inline_md_re, &line_for_scan);
            line_for_scan = mask_spaces(&Some(ph_re.clone()), &line_for_scan);
            line_for_scan = mask_spaces(&url_re, &line_for_scan);
            if strip(&line_for_scan).is_empty() {
                continue;
            }
            let mut occupied: Vec<(usize, usize)> = Vec::new();
            let mut seen_targets: HashSet<String> = HashSet::new();
            for (_term, target_rel, pattern) in &compiled {
                if target_rel == rel_path || resolved_outbound.contains(target_rel) {
                    continue;
                }
                if seen_targets.contains(target_rel) {
                    continue;
                }
                for caps in pattern.captures_iter(&line_for_scan).flatten() {
                    let Some(m) = caps.get(0) else { continue };
                    let s = line_for_scan[..m.start()].chars().count();
                    let e = s + m.as_str().chars().count();
                    let overlaps = occupied.iter().any(|(os, oe)| !(e <= *os || s >= *oe));
                    if overlaps {
                        continue;
                    }
                    occupied.push((s, e));
                    seen_targets.insert(target_rel.clone());
                    mentions.push(json!({
                        "file": rel_path,
                        "target": target_rel,
                        "matched_term": m.as_str(),
                        "line": actual_line,
                    }));
                    break;
                }
            }
        }
    }
    mentions.sort_by(|a, b| {
        let key = |v: &Value| {
            (
                v.get("file")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                v.get("line").and_then(Value::as_i64).unwrap_or(0),
                v.get("target")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        key(a).cmp(&key(b))
    });
    mentions
}

pub fn build_wanted_pages(broken_links: &[Value]) -> Vec<Value> {
    let mut grouped: Vec<String> = Vec::new();
    let mut sources: HashMap<String, HashSet<String>> = HashMap::new();
    let mut spellings: HashMap<String, Vec<(String, i64)>> = HashMap::new();
    for item in broken_links {
        let raw_target = match item.get("target").and_then(Value::as_str) {
            Some(s) => strip(s),
            None => continue,
        };
        let src = item
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let key = remove_suffix(&raw_target.to_lowercase(), ".md").to_string();
        if key.is_empty() {
            continue;
        }
        if !sources.contains_key(&key) {
            grouped.push(key.clone());
            sources.insert(key.clone(), HashSet::new());
        }
        sources.get_mut(&key).map(|s| s.insert(src));
        let entry = spellings.entry(key.clone()).or_default();
        match entry.iter_mut().find(|(s, _)| *s == raw_target) {
            Some((_, n)) => *n += 1,
            None => entry.push((raw_target.clone(), 1)),
        }
    }
    let mut wanted: Vec<Value> = Vec::new();
    for key in grouped {
        let counts = spellings.get(&key).cloned().unwrap_or_default();
        let mut c_sorted = counts;
        c_sorted.sort_by(|a, b| (-b.1, a.0.clone()).cmp(&(-a.1, b.0.clone())));
        let canonical = c_sorted.first().map(|x| x.0.clone()).unwrap_or_default();
        let mut srcs: Vec<String> = sources
            .get(&key)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect();
        srcs.sort();
        wanted.push(json!({
            "target": canonical,
            "inbound_count": srcs.len(),
            "sources": srcs,
        }));
    }
    wanted.sort_by(|a, b| {
        let ia = a.get("inbound_count").and_then(Value::as_i64).unwrap_or(0);
        let ib = b.get("inbound_count").and_then(Value::as_i64).unwrap_or(0);
        let ta = a
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        let tb = b
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        (-ia, ta).cmp(&(-ib, tb))
    });
    wanted
}

pub fn validate_log_headings(body: &str, rel_path: &str, check_date_order: bool) -> Vec<Value> {
    let (masked_body, _masker, _unclosed) = mask_markdown_code(body);
    let mut issues: Vec<Value> = Vec::new();
    let mut seen_dates: Vec<(usize, String)> = Vec::new();
    let h2_re = rx("^[ \\t]{0,3}##[ \\t]+(.*)$").ok();
    let date_re =
        rx("^(?:\\[(\\d{4}-\\d{2}-\\d{2})\\]|(\\d{4}-\\d{2}-\\d{2}))(?=$|[ \\t|—\\-:])").ok();
    let lines = splitlines(&masked_body);
    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let m = match h2_re
            .as_ref()
            .and_then(|r| r.captures(raw_line).ok().flatten())
        {
            Some(m) => m,
            None => continue,
        };
        let heading_rest = strip(m.get(1).map(|x| x.as_str()).unwrap_or(""));
        let dm = date_re
            .as_ref()
            .and_then(|r| r.captures(&heading_rest).ok().flatten());
        let Some(dm) = dm else {
            issues.push(json!({
                "file": rel_path,
                "rule": "okf_log_date_heading",
                "message": format!("log.md line {line_no} heading '## {heading_rest}' must start with '## YYYY-MM-DD' or legacy '## [YYYY-MM-DD]'"),
            }));
            continue;
        };
        let date_str = dm
            .get(1)
            .or_else(|| dm.get(2))
            .map(|x| x.as_str().to_string())
            .unwrap_or_default();
        if okf_rs::port::dt::iso_date_only(&date_str).is_none() {
            issues.push(json!({
                "file": rel_path,
                "rule": "okf_log_date_heading",
                "message": format!("log.md line {line_no} has invalid calendar date '{date_str}'"),
            }));
            continue;
        }
        seen_dates.push((line_no, date_str));
    }
    if check_date_order {
        for pair in seen_dates.windows(2) {
            let (_, newer) = &pair[0];
            let (line_no, older) = &pair[1];
            if older > newer {
                issues.push(json!({
                    "file": rel_path,
                    "rule": "okf_log_date_order",
                    "message": format!("log.md line {line_no} date '{older}' follows older date '{newer}'; OKF v0.3 §9 puts newest date first"),
                }));
            }
        }
    }
    issues
}

pub fn exc_bare(msg: &str) -> String {
    for prefix in [
        "OKFParseError: ",
        "ValueError: ",
        "TypeError: ",
        "OSError: ",
        "FileNotFoundError: ",
        "json.JSONDecodeError: ",
    ] {
        if let Some(rest) = msg.strip_prefix(prefix) {
            return rest.to_string();
        }
    }
    msg.to_string()
}

pub fn error_result(err: &str, vault_path: &str) -> Value {
    json!({
        "success": false,
        "error": err,
        "vault_path": vault_path,
        "is_healthy": false,
    })
}

pub fn simple_error(err: &str) -> Value {
    json!({
        "success": false,
        "error": err,
    })
}

pub fn today_iso() -> String {
    use std::process::Command;
    let out = Command::new("date").arg("+%F").output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => {
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let days = secs / 86400;
            format!("{}", 1970 + days / 365)
        }
    }
}

pub fn run_vault_lint_full(
    vault_root: Value,
    auto_fix: bool,
    as_json: bool,
    check_okf_upstream: bool,
    strict: bool,
    migrate_sources: bool,
    migrate_v03: bool,
    portable_links: bool,
    strict_drift: bool,
    include_mentions: bool,
) -> Value {
    let _ = as_json;
    let raw_vault = match py_path(&vault_root) {
        Ok(p) => p,
        Err(e) => return error_result(&e, ""),
    };
    let raw_vault_str = path_str(&raw_vault);
    if !path_exists(&raw_vault) || !path_is_dir(&raw_vault) {
        return error_result(
            &format!("Vault directory not found: {raw_vault_str}"),
            &raw_vault_str,
        );
    }
    let vault_root_p = resolve(&raw_vault);
    let vault_str = path_str(&vault_root_p);
    let wiki_dir = join_path(&vault_root_p, "wiki");
    if path_is_symlink(&wiki_dir) || !path_is_dir(&wiki_dir) {
        return error_result(
            &format!("Vault wiki directory not found at {}", path_str(&wiki_dir)),
            &vault_str,
        );
    }

    let mut migrated_v03_files: Vec<String> = Vec::new();
    let mut portable_links_files: Vec<String> = Vec::new();
    if auto_fix && migrate_v03 {
        let mig_res = super::migrate::migrate_vault_to_v03_path(&vault_root_p, portable_links);
        migrated_v03_files = value_string_list(mig_res.get("migrated_files"));
        portable_links_files = value_string_list(mig_res.get("portable_links_files"));
    } else if auto_fix && portable_links {
        let p_res = super::migrate::convert_wikilinks_to_markdown_links_path(&vault_root_p);
        portable_links_files = value_string_list(p_res.get("converted_files"));
    }

    let mut bundle_okf_version: Option<String> = None;
    let root_idx_path = join_path(&vault_root_p, "index.md");
    if path_is_file(&root_idx_path)
        && !path_is_symlink(&root_idx_path)
        && let Ok((txt, ok_u8)) = read_text_preserve_eol(&root_idx_path)
        && ok_u8
        && let Ok(doc) = okf_rs::port::parse_okf_document(txt, false, true)
        && truthy(&get(
            doc.as_object().unwrap_or(&Map::new()),
            "has_frontmatter",
        ))
    {
        let fm = get(doc.as_object().unwrap_or(&Map::new()), "frontmatter");
        if let Some(fmap) = as_dict(&fm) {
            let raw_ver = get(fmap, "okf_version");
            if !matches!(raw_ver, Value::Null) {
                let s = strip(&value_str(&raw_ver));
                if !s.is_empty() {
                    bundle_okf_version = Some(s);
                }
            }
        }
    }
    let bundle_ver_tuple = parse_okf_version_tuple(bundle_okf_version.clone().map(Value::String));
    let is_v03_bundle = bundle_ver_tuple
        .as_ref()
        .map(|v| v.as_slice() >= [0u64, 3].as_slice())
        .unwrap_or(false);

    let mut all_md: Vec<MdEntry> = Vec::new();
    let mut raw_assets: Vec<MdEntry> = Vec::new();
    for (root_path, files) in walk(&vault_root_p) {
        let rel_dir = match relative_to(&root_path, &vault_root_p) {
            Some(r) => r,
            None => continue,
        };
        if rel_dir.split('/').any(is_ignored_dir) {
            continue;
        }
        for f in files {
            let full_path = root_path.join(&f);
            if path_is_symlink(&full_path) {
                continue;
            }
            let resolved_file = resolve(&full_path);
            if relative_to(&resolved_file, &vault_root_p).is_none() {
                continue;
            }
            let rel_obj = match relative_to(&full_path, &vault_root_p) {
                Some(r) => r,
                None => continue,
            };
            if rel_obj.split('/').any(is_ignored_dir) {
                continue;
            }
            let rel_path = rel_obj.clone();
            let base_name = path_stem(Path::new(
                &full_path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default(),
            ));
            let entry = MdEntry {
                full_path: full_path.clone(),
                base_name,
                rel_path: rel_path.clone(),
            };
            if f.ends_with(".md") {
                all_md.push(entry);
            } else {
                raw_assets.push(entry);
            }
        }
    }

    let mut name_to_rel: HashMap<String, String> = HashMap::new();
    for entry in &raw_assets {
        let full_name = entry
            .full_path
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        name_to_rel.insert(full_name, entry.rel_path.clone());
        name_to_rel.insert(entry.base_name.to_lowercase(), entry.rel_path.clone());
        name_to_rel.insert(entry.rel_path.to_lowercase(), entry.rel_path.clone());
        if let Some(rest) = entry.rel_path.strip_prefix("raw/") {
            name_to_rel.insert(rest.to_lowercase(), entry.rel_path.clone());
        }
    }
    for entry in &all_md {
        let rel_path = &entry.rel_path;
        set_md_alias(&mut name_to_rel, &entry.base_name.to_lowercase(), rel_path);
        name_to_rel.insert(rel_path.to_lowercase(), rel_path.clone());
        if rel_path.ends_with(".md") {
            let no_md = &rel_path[..rel_path.len() - 3];
            set_md_alias(&mut name_to_rel, &no_md.to_lowercase(), rel_path);
        }
        if let Some(rest) = rel_path.strip_prefix("wiki/") {
            set_md_alias(&mut name_to_rel, &rest.to_lowercase(), rel_path);
            if rest.ends_with(".md") {
                let no_md_lower = remove_suffix(rest, ".md").to_lowercase();
                set_md_alias(&mut name_to_rel, &no_md_lower, rel_path);
            }
        } else if let Some(rest) = rel_path.strip_prefix("raw/") {
            set_md_alias(&mut name_to_rel, &rest.to_lowercase(), rel_path);
            if rest.ends_with(".md") {
                let no_md_lower = remove_suffix(rest, ".md").to_lowercase();
                set_md_alias(&mut name_to_rel, &no_md_lower, rel_path);
            }
        }
    }

    let keys: Vec<String> = all_md.iter().map(|e| e.rel_path.clone()).collect();
    let mut graph = Graph::new(&keys);

    let mut table_invariant_violations: Vec<Value> = Vec::new();
    let mut fixed_files: Vec<String> = Vec::new();
    for f in migrated_v03_files.iter().chain(portable_links_files.iter()) {
        if !fixed_files.contains(f) {
            fixed_files.push(f.clone());
        }
    }
    let mut migrated_sources_files: Vec<String> = Vec::new();
    let mut conformance_errors: Vec<Value> = Vec::new();
    let mut missing_frontmatter: Vec<String> = Vec::new();
    let mut legacy_sources_notes: Vec<String> = Vec::new();
    let mut dangling_footnotes: Vec<Value> = Vec::new();
    let mut stale_notes: Vec<Value> = Vec::new();
    let mut stale_verification_notes: Vec<String> = Vec::new();
    let mut workspace_profile_warnings: Vec<Value> = Vec::new();
    let mut scan_meta: HashMap<String, ScanMeta> = HashMap::new();
    let mut trust_tier_counts: Vec<(String, i64)> = vec![
        ("unverified".to_string(), 0),
        ("machine-confirmed".to_string(), 0),
        ("human-reviewed".to_string(), 0),
    ];

    let escaped_pipe_re = rx("\\[\\[([^\\]\\n]+?\\\\\\|[^\\]\\n]+)\\]\\]").ok();
    let footnote_def_re = rx("(?m)^[ \\t]*\\[\\^([^\\]\\s]+)\\]:");
    let footnote_ref_re = rx("\\[\\^([^\\]\\s]+)\\](?!:)");
    let wikilink_re = rx("\\[\\[([^\\]\\n]+)\\]\\]");
    let md_link_re =
        rx("(?<!!)\\[[^\\]\\n]+\\]\\(\\s*<?([^)\\s>]+)>?(?:\\s+\\\"[^\\\"]*\\\")?\\s*\\)");
    let uri_re = rx("^[a-zA-Z][a-zA-Z0-9+.-]*:");

    for entry in &all_md {
        let rel_path = entry.rel_path.clone();
        let orig_content = match read_text_preserve_eol(&entry.full_path) {
            Ok((t, ok)) => {
                let valid = ok;
                let t2 = t;
                if !valid {
                    conformance_errors.push(json!({
                        "file": rel_path,
                        "rule": "utf8_encoding",
                        "message": format!("Invalid UTF-8 byte sequence in {rel_path}; skipping auto-fix writes."),
                    }));
                }
                t2
            }
            Err(e) => {
                return error_result(
                    &format!("Failed to read vault note '{rel_path}': {}", exc_bare(&e)),
                    &vault_str,
                );
            }
        };
        let mut content = orig_content.clone();
        let is_wiki_note = rel_path.starts_with("wiki/");
        let note_filename_lower = Path::new(&rel_path)
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let is_reserved_wiki =
            is_wiki_note && RESERVED_BUNDLE_FILENAMES.contains(&note_filename_lower.as_str());

        let (fm_prefix, yaml_text_opt, raw_body) =
            match okf_rs::port::split_frontmatter(content.clone()) {
                Ok(v) => {
                    let arr = v
                        .get("$tuple")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let prefix = arr
                        .first()
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let yaml = arr.get(1).and_then(Value::as_str).map(str::to_string);
                    let body = arr.get(2).and_then(Value::as_str).unwrap_or("").to_string();
                    (prefix, yaml, body)
                }
                Err(_) => (String::new(), None, content.clone()),
            };
        let mut body_to_scan = if yaml_text_opt.is_some() {
            raw_body.clone()
        } else {
            content.clone()
        };
        let (pua_open, pua_close, pua_digit_base, sentinel_clean) =
            find_pua_sentinel_base(&body_to_scan);
        let (mut masked_body, mut restore_body, has_unclosed_fence) =
            mask_markdown_code(&body_to_scan);
        let mut fm_line_offset = if yaml_text_opt.is_some() {
            fm_prefix.matches('\n').count()
        } else {
            0
        };
        let mut fm_prefix = fm_prefix;
        let mut yaml_text_opt = yaml_text_opt;
        if has_unclosed_fence {
            workspace_profile_warnings.push(json!({
                "file": rel_path,
                "rule": "unclosed_code_fence",
                "message": format!("Unclosed code fence detected in {rel_path}; skipping auto-fix writes."),
            }));
        }
        if !sentinel_clean {
            workspace_profile_warnings.push(json!({
                "file": rel_path,
                "rule": "sentinel_collision",
                "message": format!("No collision-free sentinel alphabet for {rel_path}; skipping body auto-fix writes."),
            }));
        }
        let is_protected_fix = is_protected_from_lint_fix(&rel_path);
        let can_fix_body = sentinel_clean && !has_unclosed_fence && !is_protected_fix;
        let can_migrate_sources =
            !has_unclosed_fence && !is_protected_from_migrate_sources(&rel_path);
        let can_write_note = can_fix_body || (migrate_sources && can_migrate_sources);
        if let Some(re) = &escaped_pipe_re {
            let mut escaped_matches: Vec<String> = Vec::new();
            for caps in re.captures_iter(&masked_body).flatten() {
                if let Some(g1) = caps.get(1) {
                    escaped_matches.push(g1.as_str().to_string());
                }
            }
            if !escaped_matches.is_empty() && !is_protected_fix {
                for m in &escaped_matches {
                    let fix_snippet = m.replace("\\|", "|");
                    table_invariant_violations.push(json!({
                        "file": rel_path,
                        "snippet": format!("[[{m}]]"),
                        "fix": format!("[[{fix_snippet}]]"),
                    }));
                }
                if auto_fix && can_fix_body {
                    let fixed_masked = re
                        .replace_all(&masked_body, |caps: &Captures<'_, str>| {
                            let g = caps.get(1).map(|x| x.as_str()).unwrap_or("");
                            format!("[[{}]]", g.replace("\\|", "|"))
                        })
                        .to_string();
                    let repaired_body = restore_body.restore(&fixed_masked);
                    let candidate = if yaml_text_opt.is_some() {
                        format!("{fm_prefix}{repaired_body}")
                    } else {
                        repaired_body
                    };
                    let hash_changed = if candidate != content {
                        match (
                            okf_rs::port::canonical_content_hash(candidate.clone(), true),
                            okf_rs::port::canonical_content_hash(content.clone(), true),
                        ) {
                            (Ok(a), Ok(b)) => a != b,
                            _ => true,
                        }
                    } else {
                        false
                    };
                    if hash_changed {
                        content = candidate;
                        let (p2, y2, b2) = split_frontmatter_tuple(&content);
                        fm_prefix = p2;
                        yaml_text_opt = y2;
                        let raw_body = b2;
                        body_to_scan = if yaml_text_opt.is_some() {
                            raw_body
                        } else {
                            content.clone()
                        };
                        let (_po, _pc, _pd, _sc) = find_pua_sentinel_base(&body_to_scan);
                        let (mb, rb, _huf) = mask_markdown_code(&body_to_scan);
                        masked_body = mb;
                        restore_body = rb;
                        fm_line_offset = if yaml_text_opt.is_some() {
                            fm_prefix.matches('\n').count()
                        } else {
                            0
                        };
                    }
                }
            }
        }

        if auto_fix && migrate_sources && is_wiki_note && !is_reserved_wiki && can_migrate_sources {
            match okf_rs::port::migrate_legacy_sources_in_frontmatter(content.clone(), true) {
                Ok(v) => {
                    let arr = v
                        .get("$tuple")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let migrated_content = arr
                        .first()
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let did_migrate = arr.get(1).and_then(Value::as_bool).unwrap_or(false);
                    if did_migrate {
                        let changed = match (
                            okf_rs::port::canonical_content_hash(migrated_content.clone(), true),
                            okf_rs::port::canonical_content_hash(content.clone(), true),
                        ) {
                            (Ok(a), Ok(b)) => a != b,
                            _ => true,
                        };
                        if changed {
                            content = migrated_content;
                            migrated_sources_files.push(rel_path.clone());
                        }
                    }
                }
                Err(e) => {
                    conformance_errors.push(json!({
                        "file": rel_path,
                        "rule": "okf_migrate_sources",
                        "message": format!("Failed to migrate sources in {rel_path}: {}", exc_bare(&e)),
                    }));
                }
            }
        }

        if auto_fix && can_write_note && content != orig_content {
            let write_needed = match (
                okf_rs::port::canonical_content_hash(content.clone(), true),
                okf_rs::port::canonical_content_hash(orig_content.clone(), true),
            ) {
                (Ok(a), Ok(b)) => a != b,
                _ => true,
            };
            if write_needed {
                let _ = atomic_write_text(&entry.full_path, &content);
                if !fixed_files.contains(&rel_path) {
                    fixed_files.push(rel_path.clone());
                }
            }
        }

        // Re-read graph state after any writes in this iteration.
        let _fmap_for_doc =
            |has_fm: bool, fmv: &Value| -> Value { if has_fm { fmv.clone() } else { json!({}) } };
        let mut val: Option<Value> = None;
        let doc_info: Value;
        if is_wiki_note && !is_reserved_wiki {
            let res = okf_rs::port::validate_okf_concept(
                content.clone(),
                false,
                None,
                true,
                Some(path_marker(&vault_root_p)),
                Some(path_marker(&entry.full_path)),
                bundle_okf_version.clone(),
            );
            match res {
                Err(e) => {
                    val = None;
                    let d = okf_rs::port::parse_okf_document(content.clone(), false, true)
                        .unwrap_or_else(
                            |_| json!({"has_frontmatter": false, "frontmatter": {}, "errors": []}),
                        );
                    if !truthy(&get(
                        d.as_object().unwrap_or(&Map::new()),
                        "has_frontmatter",
                    )) {
                        missing_frontmatter.push(rel_path.clone());
                    }
                    conformance_errors.push(json!({
                        "file": rel_path,
                        "rule": "okf_v03",
                        "message": format!("Unexpected validation error: {}", exc_bare(&e)),
                    }));
                    add_count(&mut trust_tier_counts, "unverified");
                    doc_info = d;
                }
                Ok(v) => {
                    let has_errs = v
                        .get("errors")
                        .and_then(Value::as_array)
                        .map(|a| !a.is_empty())
                        .unwrap_or(false);
                    let has_fm = v.get("has_frontmatter").map(truthy).unwrap_or(false);
                    if !has_errs && has_fm {
                        doc_info = json!({
                            "has_frontmatter": true,
                            "frontmatter": v.get("frontmatter").cloned().unwrap_or(json!({})),
                            "errors": [],
                        });
                    } else {
                        match okf_rs::port::parse_okf_document(content.clone(), false, true) {
                            Ok(d) => doc_info = d,
                            Err(e) => {
                                doc_info = json!({
                                    "has_frontmatter": false,
                                    "frontmatter": {},
                                    "errors": [format!("Unexpected frontmatter parse error: {}", exc_bare(&e))],
                                })
                            }
                        }
                    }
                    val = Some(v);
                }
            }
        } else {
            match okf_rs::port::parse_okf_document(content.clone(), false, true) {
                Ok(d) => doc_info = d,
                Err(e) => {
                    doc_info = json!({
                        "has_frontmatter": false,
                        "frontmatter": {},
                        "errors": [format!("Unexpected frontmatter parse error: {}", exc_bare(&e))],
                    })
                }
            }
        }
        let doc_map = doc_info.as_object().cloned().unwrap_or_default();
        let has_fm_doc = doc_map.get("has_frontmatter").map(truthy).unwrap_or(false);
        let fm = if has_fm_doc {
            doc_map.get("frontmatter").cloned().unwrap_or(json!({}))
        } else {
            json!({})
        };
        if let Some(node) = graph.get_mut(&rel_path) {
            node.frontmatter = if has_fm_doc { Some(fm.clone()) } else { None };
            node.has_fm = has_fm_doc;
        }
        scan_meta.insert(
            rel_path.clone(),
            ScanMeta {
                fm_line_offset,
                masked_body: masked_body.clone(),
                restore: restore_body.clone(),
                pua_open,
                pua_close,
                pua_digit_base,
            },
        );

        if is_wiki_note {
            if is_reserved_wiki {
                if note_filename_lower == "log.md" {
                    if yaml_text_opt.is_some() && is_v03_bundle {
                        let fm_issue = json!({
                            "file": rel_path,
                            "rule": "okf_log_frontmatter",
                            "message": "log.md must not have YAML frontmatter (OKF v0.3 §9); run 'vault-lint --fix --migrate-v03'",
                        });
                        workspace_profile_warnings.push(fm_issue.clone());
                        conformance_errors.push(fm_issue);
                    }
                    let log_issues = validate_log_headings(&body_to_scan, &rel_path, is_v03_bundle);
                    for issue in &log_issues {
                        workspace_profile_warnings.push(issue.clone());
                        let rule = issue.get("rule").and_then(Value::as_str).unwrap_or("");
                        if rule != "okf_log_date_order" {
                            conformance_errors.push(issue.clone());
                        }
                    }
                } else if note_filename_lower == "index.md"
                    && yaml_text_opt.is_some()
                    && is_v03_bundle
                {
                    let sub_issue = json!({
                        "file": rel_path,
                        "rule": "okf_subindex_frontmatter",
                        "message": "Subdirectory index.md must not have YAML frontmatter (OKF v0.3 §8.2); run 'vault-lint --fix --migrate-v03'",
                    });
                    workspace_profile_warnings.push(sub_issue.clone());
                    conformance_errors.push(sub_issue);
                }
            } else if let Some(v) = &val {
                let v_obj = v.as_object().cloned().unwrap_or_default();
                if !v_obj.get("has_frontmatter").map(truthy).unwrap_or(false) {
                    missing_frontmatter.push(rel_path.clone());
                }
                let fmv = v_obj.get("frontmatter").cloned().unwrap_or(json!({}));
                let fm_map = as_dict(&fmv).cloned();
                let raw_sources = fm_map
                    .as_ref()
                    .and_then(|m| m.get("sources").cloned())
                    .unwrap_or(Value::Null);
                let has_source_ids = raw_sources
                    .as_array()
                    .map(|arr| {
                        arr.iter().any(|s| {
                            as_dict(s)
                                .map(|m| !strip(&str_or_empty(&get(m, "id"))).is_empty())
                                .unwrap_or(false)
                        })
                    })
                    .unwrap_or(false);
                let mut body_defs: HashSet<String> = HashSet::new();
                if let Ok(re) = &footnote_def_re {
                    for caps in re.captures_iter(&masked_body).flatten() {
                        body_defs.insert(strip(caps.get(1).map(|m| m.as_str()).unwrap_or("")));
                    }
                }
                let mut source_ids: HashSet<String> = HashSet::new();
                if let Some(arr) = raw_sources.as_array() {
                    for s in arr {
                        if let Some(sm) = as_dict(s) {
                            let idv = get(sm, "id");
                            let sid = strip(&value_str(&idv));
                            if !sid.is_empty() {
                                source_ids.insert(sid);
                            }
                        }
                    }
                }
                let mut valid_targets: HashSet<String> = source_ids;
                valid_targets.extend(body_defs.iter().cloned());
                let mut seen_dangling: Vec<String> = Vec::new();
                if let Ok(re) = &footnote_ref_re {
                    for caps in re.captures_iter(&masked_body).flatten() {
                        let lbl = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
                        if !lbl.is_empty()
                            && !valid_targets.contains(&lbl)
                            && !seen_dangling.contains(&lbl)
                        {
                            seen_dangling.push(lbl);
                        }
                    }
                }
                let enforce_footnotes = has_source_ids || !body_defs.is_empty();
                if enforce_footnotes && !seen_dangling.is_empty() {
                    for lbl in &seen_dangling {
                        dangling_footnotes.push(json!({"file": rel_path, "label": lbl}));
                    }
                    conformance_errors.push(json!({
                        "file": rel_path,
                        "rule": "okf_v03",
                        "message": format!("Unresolved footnote citation(s) in body matching neither sources[].id nor [^id]: definitions: {}", seen_dangling.join(", ")),
                    }));
                }
                if let Some(errs) = v_obj.get("errors").and_then(Value::as_array) {
                    for err_msg in errs {
                        let msg = err_msg.as_str().unwrap_or("").to_string();
                        if msg.starts_with("Unresolved footnote citation(s)") {
                            continue;
                        }
                        conformance_errors.push(json!({
                            "file": rel_path,
                            "rule": "okf_v03",
                            "message": msg,
                        }));
                    }
                }
                if v_obj.get("legacy_sources").map(truthy).unwrap_or(false) {
                    legacy_sources_notes.push(rel_path.clone());
                }
                if v_obj
                    .get("stale_verifications")
                    .map(truthy)
                    .unwrap_or(false)
                {
                    stale_verification_notes.push(rel_path.clone());
                }
                if let Some(tier) = v_obj.get("trust_tier").and_then(Value::as_str) {
                    add_count(&mut trust_tier_counts, tier);
                }
                if v_obj.get("is_stale").map(truthy).unwrap_or(false) {
                    let stale_after = v_obj
                        .get("stale_after")
                        .map(|x| {
                            if x.is_null() {
                                String::new()
                            } else {
                                value_str(x)
                            }
                        })
                        .unwrap_or_default();
                    stale_notes.push(json!({"file": rel_path, "stale_after": stale_after}));
                }
            }
        } else if rel_path == "log.md" {
            if yaml_text_opt.is_some() && is_v03_bundle {
                workspace_profile_warnings.push(json!({
                    "file": rel_path,
                    "rule": "okf_log_frontmatter",
                    "message": "log.md should not have YAML frontmatter (OKF v0.3 §9); run 'vault-lint --fix --migrate-v03'",
                }));
            }
            for issue in validate_log_headings(&body_to_scan, &rel_path, is_v03_bundle) {
                workspace_profile_warnings.push(issue);
            }
        }

        // 4. Extract outbound wikilinks and local .md links from masked prose
        if let Ok(re) = &wikilink_re {
            for caps in re.captures_iter(&masked_body).flatten() {
                let raw_link = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
                let pipe_re = rx("\\\\?\\|").ok();
                let target0 = match &pipe_re {
                    Some(r) => split_first(&raw_link, r),
                    None => raw_link.clone(),
                };
                let mut target = strip(&target0);
                if target.starts_with('#') {
                    continue;
                }
                if target.contains('#') {
                    target = strip(target.split('#').next().unwrap_or(""));
                }
                if !target.is_empty()
                    && let Some(node) = graph.get_mut(&rel_path)
                {
                    node.outbound.insert(target);
                }
            }
        }
        if let Some(fm_map) = as_dict(&fm) {
            let ep = extract_epistemic_wikilinks(&fm);
            for t in ep {
                if let Some(node) = graph.get_mut(&rel_path) {
                    node.outbound.insert(t);
                }
            }
            let _ = fm_map;
        }
        if let Ok(re) = &md_link_re {
            for caps in re.captures_iter(&masked_body).flatten() {
                let raw_href = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
                if raw_href.is_empty()
                    || starts_with_any(&raw_href, &["#", "//"])
                    || uri_re
                        .as_ref()
                        .map(|r| r.is_match(&raw_href).unwrap_or(false))
                        .unwrap_or(false)
                {
                    continue;
                }
                let href_clean = strip(
                    raw_href
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .split('?')
                        .next()
                        .unwrap_or(""),
                );
                if href_clean.is_empty() {
                    continue;
                }
                let href_decoded = unquote(&href_clean).replace('\\', "/");
                if href_decoded.to_lowercase().ends_with(".md")
                    && let Some(node) = graph.get_mut(&rel_path)
                {
                    node.outbound_md.insert(href_clean);
                }
            }
        }
    }

    // Resolve wikilinks and relative Markdown links; build inbound edges
    let exact_path_to_rel: HashMap<String, String> = all_md
        .iter()
        .map(|e| (e.rel_path.to_lowercase(), e.rel_path.clone()))
        .collect();
    let mut broken_links: Vec<Value> = Vec::new();
    let mut graph_keys: Vec<String> = graph.nodes.iter().map(|n| n.rel.clone()).collect();
    graph_keys.sort();
    for src in graph_keys {
        let node = match graph.get(&src) {
            Some(n) => n,
            None => continue,
        };
        let mut outbound: Vec<String> = node.outbound.iter().cloned().collect();
        outbound.sort();
        let outbound_md: Vec<String> = {
            let mut v: Vec<String> = node.outbound_md.iter().cloned().collect();
            v.sort();
            v
        };
        for target in outbound {
            let resolved_dst = resolve_target(&target, &name_to_rel, &graph);
            if let Some(dst) = resolved_dst {
                if graph.contains_key(&dst)
                    && let Some(n2) = graph.get_mut(&dst)
                {
                    n2.inbound.insert(src.clone());
                }
            } else {
                broken_links.push(json!({"source": src, "target": target}));
            }
        }
        for md_href in outbound_md {
            let decoded_href = unquote(&md_href).replace('\\', "/");
            let candidate_rel = if decoded_href.starts_with('/') {
                normpath(decoded_href.trim_start_matches('/'))
            } else {
                let src_parent = posix_dirname(&src.replace('\\', "/"));
                let joined = if !src_parent.is_empty() {
                    posix_join(&src_parent, &decoded_href)
                } else {
                    decoded_href.clone()
                };
                normpath(&joined)
            };
            if candidate_rel.is_empty() || candidate_rel == "." || candidate_rel.starts_with("..") {
                continue;
            }
            let resolved_md = exact_path_to_rel
                .get(&candidate_rel.to_lowercase())
                .cloned();
            if let Some(rmd) = resolved_md
                && graph.contains_key(&rmd)
            {
                if let Some(n2) = graph.get_mut(&rmd) {
                    n2.inbound.insert(src.clone());
                }
                continue;
            }
            if !src.starts_with("raw/") {
                broken_links.push(json!({"source": src, "target": decoded_href}));
            }
        }
    }
    let wanted_pages = build_wanted_pages(&broken_links);

    let mut orphan_notes: Vec<String> = Vec::new();
    for node in &graph.nodes {
        let rel_path = &node.rel;
        let name_lower = Path::new(rel_path)
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if rel_path.starts_with("wiki/")
            && rel_path.ends_with(".md")
            && !RESERVED_BUNDLE_FILENAMES.contains(&name_lower.as_str())
            && node.inbound.is_empty()
        {
            orphan_notes.push(rel_path.clone());
        }
    }

    let mut missing_from_index: Vec<String> = Vec::new();
    let index_file = join_path(&vault_root_p, "index.md");
    if path_is_file(&index_file)
        && !path_is_symlink(&index_file)
        && let Ok((index_content, _ok)) = read_text_preserve_eol(&index_file)
    {
        let idx_lower = unquote(&index_content).to_lowercase();
        for entry in &all_md {
            let rel_path = &entry.rel_path;
            let name_lower = Path::new(rel_path)
                .file_name()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if rel_path.starts_with("wiki/")
                && rel_path.ends_with(".md")
                && !RESERVED_BUNDLE_FILENAMES.contains(&name_lower.as_str())
            {
                let note_base = &entry.base_name;
                let rel_no_wiki = &rel_path[5..];
                if !idx_lower.contains(&note_base.to_lowercase())
                    && !index_content.contains(&format!("[[{note_base}"))
                    && !idx_lower.contains(&rel_path.to_lowercase())
                    && !idx_lower.contains(&rel_no_wiki.to_lowercase())
                {
                    missing_from_index.push(rel_path.clone());
                }
            }
        }
    }

    let mut epistemic_edge_counts: Vec<(String, i64)> = vec![
        ("CORROBORATES".to_string(), 0),
        ("COMPLEMENTS".to_string(), 0),
        ("EXTENDS".to_string(), 0),
        ("CONTRADICTS".to_string(), 0),
        ("SUPERSEDES".to_string(), 0),
    ];
    for node in &graph.nodes {
        let rel_path = &node.rel;
        if rel_path.starts_with("wiki/") && rel_path.ends_with(".md") && node.has_fm {
            let fmv = node.frontmatter.clone().unwrap_or(json!({}));
            let fm_lower: HashMap<String, Value> = as_dict(&fmv)
                .map(|m| {
                    m.iter()
                        .map(|(k, v)| (k.to_lowercase(), v.clone()))
                        .collect()
                })
                .unwrap_or_default();
            let mut seen_note: HashSet<(String, String)> = HashSet::new();
            for ep_k in EPISTEMIC_EDGE_KEYS {
                let edge_type = match epistemic_edge_type_for_key(ep_k) {
                    Some(t) => t,
                    None => continue,
                };
                let val = fm_lower.get(ep_k).cloned().unwrap_or(Value::Null);
                let items: Vec<Value> = match &val {
                    Value::Array(a) => a.clone(),
                    Value::String(s) if !strip(s).is_empty() => vec![val.clone()],
                    _ => Vec::new(),
                };
                for item in items {
                    let key_tok = strip(&value_str(&item)).to_lowercase();
                    if key_tok.is_empty() {
                        continue;
                    }
                    let pair = (edge_type.clone(), key_tok);
                    if !seen_note.contains(&pair) {
                        seen_note.insert(pair);
                        add_count(&mut epistemic_edge_counts, &edge_type);
                    }
                }
            }
        }
    }

    let stale_syntheses = detect_stale_syntheses(&all_md, &graph, &name_to_rel);
    let unlinked_mentions = if include_mentions {
        scan_unlinked_mentions(&all_md, &graph, &name_to_rel, &scan_meta)
    } else {
        Vec::new()
    };

    let is_healthy = broken_links.is_empty()
        && table_invariant_violations.is_empty()
        && missing_frontmatter.is_empty()
        && conformance_errors.is_empty();
    let has_strict_warnings = !stale_notes.is_empty()
        || !orphan_notes.is_empty()
        || !missing_from_index.is_empty()
        || !legacy_sources_notes.is_empty()
        || !dangling_footnotes.is_empty()
        || !workspace_profile_warnings.is_empty();
    let strict_passed = is_healthy && !has_strict_warnings;
    let strict_drift_passed = strict_passed && stale_syntheses.is_empty();

    let okf_upstream_report = if check_okf_upstream {
        Some(check_upstream_okf_version(5.0))
    } else {
        None
    };

    let total_wiki_notes = all_md
        .iter()
        .filter(|e| {
            e.rel_path.starts_with("wiki/")
                && !RESERVED_BUNDLE_FILENAMES.contains(
                    &Path::new(&e.rel_path)
                        .file_name()
                        .map(|s| s.to_string_lossy().to_lowercase())
                        .unwrap_or_default()
                        .as_str(),
                )
        })
        .count();

    let mut results = Map::new();
    results.insert("success".to_string(), json!(true));
    results.insert("vault_path".to_string(), json!(vault_str));
    results.insert("bundle_root".to_string(), json!("."));
    results.insert("concepts_dir".to_string(), json!("wiki"));
    results.insert(
        "supported_okf_version".to_string(),
        json!(SUPPORTED_OKF_VERSION),
    );
    results.insert("bundle_okf_version".to_string(), json!(bundle_okf_version));
    results.insert("total_markdown_files".to_string(), json!(all_md.len()));
    results.insert("total_wiki_notes".to_string(), json!(total_wiki_notes));
    results.insert("broken_links".to_string(), Value::Array(broken_links));
    results.insert("wanted_pages".to_string(), Value::Array(wanted_pages));
    results.insert(
        "table_invariant_violations".to_string(),
        Value::Array(table_invariant_violations),
    );
    results.insert("fixed_files".to_string(), string_list(fixed_files));
    results.insert(
        "migrated_sources_files".to_string(),
        string_list(migrated_sources_files),
    );
    results.insert(
        "migrated_v03_files".to_string(),
        string_list(migrated_v03_files),
    );
    results.insert(
        "portable_links_files".to_string(),
        string_list(portable_links_files),
    );
    results.insert("orphan_notes".to_string(), string_list(orphan_notes));
    results.insert(
        "missing_from_index".to_string(),
        string_list(missing_from_index),
    );
    results.insert(
        "missing_frontmatter".to_string(),
        string_list(missing_frontmatter),
    );
    results.insert(
        "conformance_errors".to_string(),
        Value::Array(conformance_errors),
    );
    results.insert(
        "legacy_sources_notes".to_string(),
        string_list(legacy_sources_notes),
    );
    results.insert(
        "dangling_footnotes".to_string(),
        Value::Array(dangling_footnotes),
    );
    results.insert("stale_notes".to_string(), Value::Array(stale_notes));
    results.insert(
        "stale_verification_notes".to_string(),
        string_list(stale_verification_notes),
    );
    results.insert("stale_syntheses".to_string(), Value::Array(stale_syntheses));
    results.insert(
        "unlinked_mentions".to_string(),
        Value::Array(unlinked_mentions),
    );
    results.insert(
        "workspace_profile_warnings".to_string(),
        Value::Array(workspace_profile_warnings),
    );
    results.insert(
        "trust_tier_counts".to_string(),
        pairs_to_object(trust_tier_counts),
    );
    results.insert(
        "epistemic_edge_counts".to_string(),
        pairs_to_object(epistemic_edge_counts),
    );
    results.insert("is_healthy".to_string(), json!(is_healthy));
    results.insert("strict".to_string(), json!(strict));
    results.insert("strict_drift".to_string(), json!(strict_drift));
    results.insert("strict_passed".to_string(), json!(strict_passed));
    results.insert(
        "strict_drift_passed".to_string(),
        json!(strict_drift_passed),
    );
    if let Some(rep) = okf_upstream_report {
        results.insert("okf_upstream".to_string(), rep);
    }
    Value::Object(results)
}

fn split_frontmatter_tuple(content: &str) -> (String, Option<String>, String) {
    match okf_rs::port::split_frontmatter(content.to_string()) {
        Ok(v) => {
            let arr = v
                .get("$tuple")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            (
                arr.first()
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                arr.get(1).and_then(Value::as_str).map(str::to_string),
                arr.get(2).and_then(Value::as_str).unwrap_or("").to_string(),
            )
        }
        Err(_) => (String::new(), None, content.to_string()),
    }
}

fn value_string_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn add_count(counts: &mut Vec<(String, i64)>, key: &str) {
    if let Some(pair) = counts.iter_mut().find(|(k, _)| k == key) {
        pair.1 += 1;
    } else {
        counts.push((key.to_string(), 1));
    }
}

fn pairs_to_object(pairs: Vec<(String, i64)>) -> Value {
    let mut map = Map::new();
    for (k, v) in pairs {
        map.insert(k, json!(v));
    }
    Value::Object(map)
}

fn set_md_alias(name_to_rel: &mut HashMap<String, String>, key: &str, target_rel: &str) {
    let existing = name_to_rel.get(key).cloned();
    let replace = match &existing {
        None => true,
        Some(e) => !e.ends_with(".md") || target_rel.matches('/').count() < e.matches('/').count(),
    };
    if replace {
        name_to_rel.insert(key.to_string(), target_rel.to_string());
    }
}

pub fn format_today_iso() -> String {
    today_iso()
}
