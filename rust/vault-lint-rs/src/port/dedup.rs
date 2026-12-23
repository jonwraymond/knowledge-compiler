//! Dedup manifest generation and application for `scripts/vault_lint.py`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;
use serde_json::{Map, Value, json};

use super::lint::simple_error;
use super::lint::*;
use super::md::mask_markdown_code;
use super::util::*;
use kc_vault_shared::pystr::py_repr;

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

fn py_round4(x: f64) -> f64 {
    let s = format!("{x:.4}");
    s.parse::<f64>().unwrap_or(x)
}

fn lookup_fm(fm: &Value, key: &str) -> Value {
    as_dict(fm).map(|m| get(m, key)).unwrap_or(Value::Null)
}

fn str_or(v: &Value, default: &str) -> String {
    if truthy(v) {
        value_str(v)
    } else {
        default.to_string()
    }
}

pub fn generate_dedup_manifest(vault_root: Value, out_path: Value) -> Value {
    let raw_vault = match py_path(&vault_root) {
        Ok(p) => p,
        Err(e) => return simple_error(&e),
    };
    let raw_vault_str = path_str(&raw_vault);
    if !path_exists(&raw_vault) || !path_is_dir(&raw_vault) {
        return simple_error(&format!("Vault directory not found: {raw_vault_str}"));
    }
    let v_root = resolve(&raw_vault);
    let wiki_dir = join_path(&v_root, "wiki");
    if path_is_symlink(&wiki_dir) || !path_is_dir(&wiki_dir) {
        return simple_error(&format!(
            "Vault wiki directory not found at {}",
            path_str(&wiki_dir)
        ));
    }
    let dest = match py_path(&out_path) {
        Ok(p) => p,
        Err(e) => return simple_error(&e),
    };
    if path_is_symlink(&dest) {
        return simple_error(&format!(
            "Refusing symlink manifest path: {}",
            path_str(&dest)
        ));
    }
    let _ = mkdir_p(&parent_or_dot(&dest));
    if path_is_symlink(&parent_or_dot(&dest)) {
        return simple_error(&format!(
            "Refusing symlink manifest parent: {}",
            path_str(&parent_or_dot(&dest))
        ));
    }

    // Collect all markdown notes for link counting.
    let mut all_notes_for_links: Vec<PathBuf> = Vec::new();
    for (root_path, files) in walk(&v_root) {
        for f in files {
            if f.ends_with(".md") {
                let fp = root_path.join(&f);
                if !path_is_symlink(&fp) {
                    all_notes_for_links.push(fp);
                }
            }
        }
    }

    struct Record {
        rel: String,
        sha256: String,
        bytes_len: usize,
        primary_keys: HashSet<String>,
        alias_keys: HashSet<String>,
        sem_tokens: HashSet<String>,
    }
    let mut records: Vec<Record> = Vec::new();
    let mut stem_lookup: HashMap<String, Vec<String>> = HashMap::new();

    for prefix_rel in LINKABLE_WIKI_PREFIXES {
        let base_dir = join_path(&v_root, prefix_rel.trim_end_matches('/'));
        if !path_is_dir(&base_dir) || path_is_symlink(&base_dir) {
            continue;
        }
        for (root_path, files) in walk(&base_dir) {
            for fname in files {
                if !fname.ends_with(".md") {
                    continue;
                }
                let fname_lower = fname.to_lowercase();
                if RESERVED_BUNDLE_FILENAMES.contains(&fname_lower.as_str()) {
                    continue;
                }
                let fp = root_path.join(&fname);
                if path_is_symlink(&fp) {
                    continue;
                }
                let rel = match relative_to(&fp, &v_root) {
                    Some(r) => r,
                    None => continue,
                };
                if is_protected_from_lint_fix(&rel) {
                    continue;
                }
                let raw_bytes = match read_bytes(&fp) {
                    Ok(b) => b,
                    Err(_) => continue,
                };
                let sha = sha256_hex(&raw_bytes);
                let text = String::from_utf8_lossy(&raw_bytes).to_string();
                let (p1, yaml_opt, raw_body) = split_fm(&text);
                let _ = p1;
                let body = if yaml_opt.is_some() { raw_body } else { text };
                let fm = match &yaml_opt {
                    Some(y) if !y.is_empty() => {
                        okf_rs::port::parse_frontmatter(y.clone(), false, true).unwrap_or(json!({}))
                    }
                    _ => json!({}),
                };
                let title = if is_dict(&fm) {
                    strip(&str_or(&lookup_fm(&fm, "title"), ""))
                } else {
                    String::new()
                };
                let mut aliases: Vec<String> = Vec::new();
                if is_dict(&fm)
                    && let Some(Value::Array(arr)) =
                        as_dict(&fm).and_then(|m| m.get("aliases")).cloned()
                {
                    for a in arr {
                        if let Value::String(s) = a {
                            let t = strip(&s);
                            if !t.is_empty() {
                                aliases.push(t);
                            }
                        }
                    }
                }
                let (masked_body, _masker, _unclosed) = mask_markdown_code(&body);
                let heading_re = rx("(?m)^[ \\t]{0,3}#{1,2}[ \\t]+(.+)$").ok();
                let mut headings: Vec<String> = Vec::new();
                if let Some(re) = &heading_re {
                    for caps in re.captures_iter(&masked_body).flatten() {
                        headings.push(strip(caps.get(1).map(|m| m.as_str()).unwrap_or("")));
                    }
                }
                let stem = path_stem(Path::new(
                    &fp.file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                ));
                let mut primary_keys: HashSet<String> = HashSet::new();
                for k in [compact_norm(&stem), compact_norm(&title)] {
                    if !k.is_empty() {
                        primary_keys.insert(k);
                    }
                }
                let mut alias_keys: HashSet<String> = HashSet::new();
                for a in &aliases {
                    let k = compact_norm(a);
                    if !k.is_empty() {
                        alias_keys.insert(k);
                    }
                }
                let mut joined: Vec<String> = Vec::new();
                joined.push(if title.is_empty() {
                    stem.clone()
                } else {
                    title.clone()
                });
                joined.extend(aliases.iter().cloned());
                joined.extend(headings.iter().cloned());
                let sem_tokens = semantic_tokens(&joined.join(" "));
                records.push(Record {
                    rel: rel.clone(),
                    sha256: sha,
                    bytes_len: raw_bytes.len(),
                    primary_keys,
                    alias_keys,
                    sem_tokens,
                });
                stem_lookup
                    .entry(stem.to_lowercase())
                    .or_default()
                    .push(rel);
            }
        }
    }

    let record_rels: HashSet<String> = records.iter().map(|r| r.rel.clone()).collect();
    let mut inbound_counts: HashMap<String, i64> = HashMap::new();
    let wikilink_re = rx("\\[\\[([^\\]\\n]+)\\]\\]");
    let pipe_re = rx("\\\\?\\|").ok();
    for note_fp in &all_notes_for_links {
        let note_rel = match relative_to(note_fp, &v_root) {
            Some(r) => r,
            None => continue,
        };
        let (txt, ok_utf8) = match read_text_preserve_eol(note_fp) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if !ok_utf8 {
            continue;
        }
        if let Ok(re) = &wikilink_re {
            for caps in re.captures_iter(&txt).flatten() {
                let inner = strip(caps.get(1).map(|m| m.as_str()).unwrap_or(""));
                let first = match &pipe_re {
                    Some(r) => split_first(&inner, r),
                    None => inner.clone(),
                };
                let tgt = strip(first.split('#').next().unwrap_or(""));
                let tgt_clean = remove_suffix(&tgt.to_lowercase(), ".md").to_string();
                let mut matched_rel: Option<String> = None;
                let cand_paths = [format!("{tgt_clean}.md"), format!("wiki/{tgt_clean}.md")];
                let mut rels_sorted: Vec<String> = record_rels.iter().cloned().collect();
                rels_sorted.sort();
                for cp in &cand_paths {
                    for rec_rel in &rels_sorted {
                        if rec_rel.to_lowercase() == *cp {
                            matched_rel = Some(rec_rel.clone());
                            break;
                        }
                    }
                    if matched_rel.is_some() {
                        break;
                    }
                }
                if matched_rel.is_none() {
                    let last = tgt_clean.split('/').next_back().unwrap_or("");
                    if let Some(list) = stem_lookup.get(last)
                        && list.len() == 1
                    {
                        matched_rel = Some(list[0].clone());
                    }
                }
                if let Some(m) = matched_rel
                    && m != note_rel
                {
                    *inbound_counts.entry(m).or_insert(0) += 1;
                }
            }
        }
    }

    records.sort_by(|a, b| a.rel.cmp(&b.rel));
    let mut raw_proposals: Vec<Value> = Vec::new();
    for i in 0..records.len() {
        for j in (i + 1)..records.len() {
            let a = &records[i];
            let b = &records[j];
            let mut reason = String::new();
            let mut similarity = 0.0f64;
            if !a.primary_keys.is_disjoint(&b.primary_keys) {
                reason = "normalized_stem_or_title_collision".to_string();
                similarity = 1.0;
            } else if !a.alias_keys.is_disjoint(&b.alias_keys)
                || !a.alias_keys.is_disjoint(&b.primary_keys)
                || !b.alias_keys.is_disjoint(&a.primary_keys)
            {
                reason = "shared_alias".to_string();
                similarity = 1.0;
            } else if a.sem_tokens.len() >= 2 && b.sem_tokens.len() >= 2 {
                let union: HashSet<&String> = a.sem_tokens.union(&b.sem_tokens).collect();
                if !union.is_empty() {
                    let inter = a.sem_tokens.intersection(&b.sem_tokens).count();
                    let jaccard = inter as f64 / union.len() as f64;
                    if jaccard >= 0.75 {
                        reason = "high_title_heading_similarity".to_string();
                        similarity = py_round4(jaccard);
                    }
                }
            }
            if reason.is_empty() {
                continue;
            }
            let ia = *inbound_counts.get(&a.rel).unwrap_or(&0);
            let ib = *inbound_counts.get(&b.rel).unwrap_or(&0);
            let score_a = (-ia, -(a.bytes_len as i64), a.rel.clone());
            let score_b = (-ib, -(b.bytes_len as i64), b.rel.clone());
            let (keep, merge) = if score_a <= score_b { (a, b) } else { (b, a) };
            raw_proposals.push(json!({
                "keep_target": keep.rel,
                "merge_source": merge.rel,
                "reason": reason,
                "similarity": similarity,
                "approved": false,
                "keep_sha256": keep.sha256,
                "merge_sha256": merge.sha256,
            }));
        }
    }
    raw_proposals.sort_by(|a, b| {
        let sa = a.get("similarity").and_then(Value::as_f64).unwrap_or(0.0);
        let sb = b.get("similarity").and_then(Value::as_f64).unwrap_or(0.0);
        let ka = a.get("keep_target").and_then(Value::as_str).unwrap_or("");
        let kb = b.get("keep_target").and_then(Value::as_str).unwrap_or("");
        let ma = a.get("merge_source").and_then(Value::as_str).unwrap_or("");
        let mb = b.get("merge_source").and_then(Value::as_str).unwrap_or("");
        (-sa, ka, ma)
            .partial_cmp(&(-sb, kb, mb))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut proposals: Vec<Value> = Vec::new();
    for (idx, prop) in raw_proposals.into_iter().enumerate() {
        let mut map = Map::new();
        map.insert("id".to_string(), json!(format!("dedup-{:03}", idx + 1)));
        if let Value::Object(pm) = prop {
            for (k, v) in pm {
                map.insert(k, v);
            }
        }
        proposals.push(Value::Object(map));
    }
    let manifest = json!({
        "version": "1.0",
        "vault_path": path_str(&v_root),
        "proposals": proposals,
    });
    let text = serde_json::to_string_pretty(&manifest).unwrap_or_default() + "\n";
    let _ = atomic_write_text(&dest, &text);
    json!({
        "success": true,
        "vault_path": path_str(&v_root),
        "manifest_path": path_str(&dest),
        "proposal_count": proposals.len(),
        "proposals": proposals,
    })
}

fn parent_or_dot(p: &Path) -> PathBuf {
    path_parent(p)
}

fn split_fm(content: &str) -> (String, Option<String>, String) {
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

pub fn update_merged_frontmatter(
    keep_content: &str,
    keep_stem: &str,
    merge_content: &str,
    merge_stem: &str,
) -> String {
    let bom = if keep_content.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let text = &keep_content[bom.len()..];
    let fm_match = frontmatter_match(text);
    let (_merge_prefix, merge_yaml, merge_raw_body) = split_fm(merge_content);
    let merge_fm = match &merge_yaml {
        Some(y) if !y.is_empty() => {
            okf_rs::port::parse_frontmatter(y.clone(), false, true).unwrap_or(json!({}))
        }
        Some(_) => json!({}),
        None => json!({}),
    };
    let merge_fm = if is_dict(&merge_fm) {
        merge_fm
    } else {
        json!({})
    };
    let merge_body = strip(if merge_yaml.is_some() {
        &merge_raw_body
    } else {
        merge_content
    });
    let merge_title = strip(&str_or(&lookup_fm(&merge_fm, "title"), merge_stem));

    let (nl, yaml_text, close_nl, keep_body, keep_fm): (String, String, String, String, Value) =
        if let Some((g1, g2, g3, g4)) = fm_match {
            let yaml = g2.unwrap_or_default();
            let keep_fm =
                okf_rs::port::parse_frontmatter(yaml.clone(), false, true).unwrap_or(json!({}));
            let keep_fm = if is_dict(&keep_fm) {
                keep_fm
            } else {
                json!({})
            };
            (g1, yaml, g3, g4, keep_fm)
        } else {
            let nl = if keep_content.contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            };
            let yaml_text = format!(
                "title: {}",
                format_yaml_value(&Value::String(keep_stem.to_string()))
            ) + &format!("{nl}type: concept{nl}status: draft");
            let keep_fm = json!({"title": keep_stem, "type": "concept", "status": "draft"});
            (
                nl.to_string(),
                yaml_text,
                nl.to_string(),
                text.to_string(),
                keep_fm,
            )
        };

    let keep_title = strip(&str_or(&lookup_fm(&keep_fm, "title"), keep_stem));
    let keep_ident_lower: HashSet<String> = [keep_title.to_lowercase(), keep_stem.to_lowercase()]
        .into_iter()
        .collect();

    let mut merged_aliases: Vec<String> = Vec::new();
    let mut seen_alias_low: HashSet<String> = HashSet::new();
    let mut raw_alias_candidates: Vec<Value> = Vec::new();
    if let Some(Value::Array(a)) = as_dict(&keep_fm).and_then(|m| m.get("aliases")).cloned() {
        raw_alias_candidates.extend(a);
    }
    if let Some(Value::Array(a)) = as_dict(&merge_fm).and_then(|m| m.get("aliases")).cloned() {
        raw_alias_candidates.extend(a);
    }
    raw_alias_candidates.push(Value::String(merge_title.clone()));
    raw_alias_candidates.push(Value::String(merge_stem.to_string()));
    for item in raw_alias_candidates {
        let Value::String(s0) = item else { continue };
        let s = strip(&s0);
        if s.is_empty()
            || keep_ident_lower.contains(&s.to_lowercase())
            || seen_alias_low.contains(&s.to_lowercase())
        {
            continue;
        }
        seen_alias_low.insert(s.to_lowercase());
        merged_aliases.push(s);
    }

    let mut merged_tags: Vec<String> = Vec::new();
    let mut seen_tag_low: HashSet<String> = HashSet::new();
    for fm_obj in [&keep_fm, &merge_fm] {
        if let Some(Value::Array(tags)) = as_dict(fm_obj).and_then(|m| m.get("tags")).cloned() {
            for t in tags {
                if let Value::String(s) = t {
                    let st = strip(&s);
                    if !st.is_empty() && !seen_tag_low.contains(&st.to_lowercase()) {
                        seen_tag_low.insert(st.to_lowercase());
                        merged_tags.push(st);
                    }
                }
            }
        }
    }

    let mut merged_sources: Vec<Value> = Vec::new();
    let mut seen_sources: HashSet<String> = HashSet::new();
    for fm_obj in [&keep_fm, &merge_fm] {
        if let Some(Value::Array(sources)) = as_dict(fm_obj).and_then(|m| m.get("sources")).cloned()
        {
            for src in sources {
                let key = if let Some(sm) = as_dict(&src) {
                    format!(
                        "dict:{}:{}",
                        str_or(&get(sm, "resource"), ""),
                        str_or(&get(sm, "id"), "")
                    )
                } else {
                    format!("str:{}", strip(&value_str(&src)))
                };
                if seen_sources.contains(&key) || key.trim_end_matches(':').is_empty() {
                    continue;
                }
                seen_sources.insert(key);
                merged_sources.push(src);
            }
        }
    }

    let mut new_yaml = yaml_text.clone();
    let keep_has_aliases_list = matches!(
        as_dict(&keep_fm).and_then(|m| m.get("aliases")),
        Some(Value::Array(_))
    );
    if !merged_aliases.is_empty() || keep_has_aliases_list {
        let repl = format!(
            "aliases: {}",
            format_yaml_value(&Value::Array(
                merged_aliases.iter().cloned().map(Value::String).collect()
            ))
        );
        new_yaml = replace_top_level_key_block(&new_yaml, "aliases", &repl, &nl);
    }
    if !merged_tags.is_empty() {
        let repl = format!(
            "tags: {}",
            format_yaml_value(&Value::Array(
                merged_tags.iter().cloned().map(Value::String).collect()
            ))
        );
        new_yaml = replace_top_level_key_block(&new_yaml, "tags", &repl, &nl);
    }
    if !merged_sources.is_empty() {
        let mut src_lines = vec!["sources:".to_string()];
        for entry in &merged_sources {
            if let Some(em) = as_dict(entry) {
                let mut ordered: Vec<String> = Vec::new();
                for k in ["id", "resource"] {
                    if em.contains_key(k) {
                        ordered.push(k.to_string());
                    }
                }
                for k in em.keys() {
                    if k != "id" && k != "resource" {
                        ordered.push(k.clone());
                    }
                }
                let mut first_kv = true;
                for k in ordered {
                    let pfx = if first_kv { "  - " } else { "    " };
                    src_lines.push(format!("{pfx}{k}: {}", format_yaml_value(&get(em, &k))));
                    first_kv = false;
                }
            } else {
                src_lines.push(format!(
                    "  - {}",
                    format_yaml_value(&Value::String(value_str(entry)))
                ));
            }
        }
        new_yaml = replace_top_level_key_block(&new_yaml, "sources", &src_lines.join(&nl), &nl);
    }

    let today = today_iso();
    let repl = format!("updated: {}", format_yaml_value(&Value::String(today)));
    new_yaml = replace_top_level_key_block(&new_yaml, "updated", &repl, &nl);

    let mut updated_body = keep_body.clone();
    if !merge_body.is_empty() && !keep_body.contains(&merge_body) {
        let mut sep = if updated_body.is_empty()
            || updated_body.ends_with("\n\n")
            || updated_body.ends_with("\r\n\r\n")
        {
            String::new()
        } else {
            format!("{nl}{nl}")
        };
        if !updated_body.is_empty()
            && !updated_body.ends_with('\n')
            && !updated_body.ends_with("\r\n")
        {
            sep = format!("{nl}{nl}");
        }
        updated_body =
            format!("{updated_body}{sep}## Merged from {merge_title}{nl}{nl}{merge_body}{nl}");
    }

    format!("{bom}---{nl}{new_yaml}{nl}---{close_nl}{updated_body}")
}

pub fn rewrite_wikilinks_for_merge(
    note_text: &str,
    merge_rel: &str,
    merge_stem: &str,
    merge_title: &str,
    keep_rel: &str,
    keep_stem: &str,
) -> (String, bool) {
    let (fm_prefix, yaml_text, raw_body) = split_fm(note_text);
    let body = if yaml_text.is_some() {
        raw_body
    } else {
        note_text.to_string()
    };
    let (masked_body, restore_body, has_unclosed) = mask_markdown_code(&body);
    let (_o, _c, _b, sentinel_clean) = super::md::find_pua_sentinel_base(&body);
    if has_unclosed || !sentinel_clean {
        return (note_text.to_string(), false);
    }
    let mut merge_aliases: HashSet<String> = HashSet::new();
    merge_aliases.insert(merge_stem.to_lowercase());
    merge_aliases.insert(merge_rel.to_lowercase());
    merge_aliases.insert(remove_suffix(&merge_rel.to_lowercase(), ".md").to_string());
    if let Some(rest) = merge_rel.strip_prefix("wiki/") {
        merge_aliases.insert(rest.to_lowercase());
        merge_aliases.insert(remove_suffix(&rest.to_lowercase(), ".md").to_string());
    }
    if !strip(merge_title).is_empty() {
        merge_aliases.insert(strip(merge_title).to_lowercase());
    }
    let mut changed = false;
    let re = match rx("\\[\\[([^\\]\\n]+)\\]\\]") {
        Ok(r) => r,
        Err(_) => return (note_text.to_string(), false),
    };
    let rewritten = re
        .replace_all(&masked_body, |caps: &fancy_regex::Captures<'_, str>| {
            let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let (left, alias_part) = match inner.split_once('|') {
                Some((l, r)) => (l.to_string(), format!("|{r}")),
                None => (inner.to_string(), String::new()),
            };
            let (tgt, sec_part) = match left.split_once('#') {
                Some((t, s)) => (t.to_string(), format!("#{s}")),
                None => (left.clone(), String::new()),
            };
            let tgt_norm = remove_suffix(&strip(&tgt), "\\").trim().to_lowercase();
            let tgt_norm = strip(&tgt_norm).to_lowercase();
            let tgt_norm_no_md = remove_suffix(&tgt_norm, ".md").to_string();
            if merge_aliases.contains(&tgt_norm) || merge_aliases.contains(&tgt_norm_no_md) {
                changed = true;
                let new_ref = if tgt_norm.starts_with("wiki/") {
                    remove_suffix(keep_rel, ".md").to_string()
                } else if tgt_norm.contains('/') && keep_rel.starts_with("wiki/") {
                    remove_suffix(&keep_rel[5..], ".md").to_string()
                } else {
                    keep_stem.to_string()
                };
                format!("[[{new_ref}{sec_part}{alias_part}]]")
            } else {
                caps.get(0)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default()
            }
        })
        .to_string();
    if !changed {
        return (note_text.to_string(), false);
    }
    let rebuilt_body = restore_body.restore(&rewritten);
    let updated_text = if yaml_text.is_some() {
        format!("{fm_prefix}{rebuilt_body}")
    } else {
        rebuilt_body
    };
    let differs = updated_text != note_text;
    (updated_text, differs)
}

fn validate_dedup_note_rel(v_root: &Path, wiki_root: &Path, rel_str: &Value) -> Option<PathBuf> {
    let Value::String(raw) = rel_str else {
        return None;
    };
    if strip(raw).is_empty() {
        return None;
    }
    let clean = raw.replace('\\', "/");
    let clean = strip(&clean);
    if clean.is_empty() {
        return None;
    }
    let rel_p = PathBuf::from(&clean);
    if clean.starts_with('/') || parts_of(&rel_p).iter().any(|p| p == "..") {
        return None;
    }
    if is_protected_from_lint_fix(&clean) {
        return None;
    }
    let name_lower = path_name(&rel_p).to_lowercase();
    if RESERVED_BUNDLE_FILENAMES.contains(&name_lower.as_str()) {
        return None;
    }
    if path_suffix_lower(&rel_p) != ".md" {
        return None;
    }
    let cand = join_pathbuf(v_root, &rel_p);
    if has_symlink_component(&cand, v_root) {
        return None;
    }
    let resolved = resolve(&cand);
    relative_to(&resolved, wiki_root)?;
    if !path_is_file(&resolved) {
        return None;
    }
    Some(resolved)
}

fn py_list_repr(items: &[String]) -> String {
    let inner: Vec<String> = items
        .iter()
        .map(|s| py_repr(&Value::String(s.clone())))
        .collect();
    format!("[{}]", inner.join(", "))
}

pub fn apply_dedup_manifest(vault_root: Value, manifest_path: Value) -> Value {
    let raw_vault = match py_path(&vault_root) {
        Ok(p) => p,
        Err(e) => return simple_error(&e),
    };
    let raw_vault_str = path_str(&raw_vault);
    if !path_exists(&raw_vault) || !path_is_dir(&raw_vault) {
        return simple_error(&format!("Vault directory not found: {raw_vault_str}"));
    }
    let v_root = resolve(&raw_vault);
    let vault_str = path_str(&v_root);
    let wiki_dir = join_path(&v_root, "wiki");
    if path_is_symlink(&wiki_dir) || !path_is_dir(&wiki_dir) {
        return simple_error(&format!(
            "Vault wiki directory not found at {}",
            path_str(&wiki_dir)
        ));
    }
    let wiki_root = resolve(&wiki_dir);

    let m_path = match py_path(&manifest_path) {
        Ok(p) => p,
        Err(e) => return simple_error(&e),
    };
    if path_is_symlink(&m_path) || !path_is_file(&m_path) {
        return simple_error(&format!("Dedup manifest not found: {}", path_str(&m_path)));
    }
    let manifest_text = match fs::read_to_string(&m_path) {
        Ok(t) => t,
        Err(e) => return simple_error(&format!("Invalid dedup manifest JSON: {e}")),
    };
    let manifest_obj: Value = match serde_json::from_str(&manifest_text) {
        Ok(v) => v,
        Err(e) => return simple_error(&format!("Invalid dedup manifest JSON: {e}")),
    };
    let proposals_val = if let Some(m) = manifest_obj.as_object() {
        m.get("proposals").cloned().unwrap_or(Value::Null)
    } else {
        return simple_error("Dedup manifest must contain a 'proposals' list");
    };
    let proposals = match proposals_val {
        Value::Array(a) => a,
        _ => return simple_error("Dedup manifest must contain a 'proposals' list"),
    };
    let approved_props: Vec<Value> = proposals
        .iter()
        .filter(|p| {
            p.as_object()
                .map(|m| matches!(m.get("approved"), Some(Value::Bool(true))))
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    if approved_props.is_empty() {
        return json!({
            "success": true,
            "vault_path": vault_str,
            "applied_count": 0,
            "skipped_count": proposals.len(),
            "applied": [],
        });
    }

    let mut seen_merges: HashSet<String> = HashSet::new();
    let mut keep_rels: HashSet<String> = HashSet::new();
    let mut verified_ops: Vec<(Value, PathBuf, PathBuf)> = Vec::new();
    for prop in &approved_props {
        let pmap = prop.as_object().cloned().unwrap_or_default();
        let keep_rel = strip(&str_or(
            &pmap.get("keep_target").cloned().unwrap_or(Value::Null),
            "",
        ));
        let merge_rel = strip(&str_or(
            &pmap.get("merge_source").cloned().unwrap_or(Value::Null),
            "",
        ));
        if keep_rel.is_empty() || merge_rel.is_empty() || keep_rel == merge_rel {
            return simple_error(&format!(
                "Invalid dedup proposal endpoints: {}",
                py_repr(prop)
            ));
        }
        if seen_merges.contains(&merge_rel) {
            return simple_error(&format!("Duplicate merge_source in manifest: {merge_rel}"));
        }
        seen_merges.insert(merge_rel.clone());
        keep_rels.insert(keep_rel.clone());
        let keep_resolved =
            validate_dedup_note_rel(&v_root, &wiki_root, &Value::String(keep_rel.clone()));
        let merge_resolved =
            validate_dedup_note_rel(&v_root, &wiki_root, &Value::String(merge_rel.clone()));
        let (Some(keep_resolved), Some(merge_resolved)) = (keep_resolved, merge_resolved) else {
            return simple_error(&format!(
                "Proposal escapes writable wiki/ or hits symlink/protected path: {keep_rel} <- {merge_rel}"
            ));
        };
        let exp_keep_sha = strip(&str_or(
            &pmap.get("keep_sha256").cloned().unwrap_or(Value::Null),
            "",
        ));
        let exp_merge_sha = strip(&str_or(
            &pmap.get("merge_sha256").cloned().unwrap_or(Value::Null),
            "",
        ));
        let cur_keep_sha = sha256_hex(&fs::read(&keep_resolved).unwrap_or_default());
        let cur_merge_sha = sha256_hex(&fs::read(&merge_resolved).unwrap_or_default());
        if exp_keep_sha.is_empty() || cur_keep_sha != exp_keep_sha {
            let mut map = Map::new();
            map.insert("success".to_string(), json!(false));
            map.insert("cas_conflict".to_string(), json!(true));
            map.insert(
                "error".to_string(),
                json!(format!("SHA-256 CAS conflict on keep_target '{keep_rel}'")),
            );
            return Value::Object(map);
        }
        if exp_merge_sha.is_empty() || cur_merge_sha != exp_merge_sha {
            let mut map = Map::new();
            map.insert("success".to_string(), json!(false));
            map.insert("cas_conflict".to_string(), json!(true));
            map.insert(
                "error".to_string(),
                json!(format!(
                    "SHA-256 CAS conflict on merge_source '{merge_rel}'"
                )),
            );
            return Value::Object(map);
        }
        verified_ops.push((prop.clone(), keep_resolved, merge_resolved));
    }

    let overlap: Vec<String> = seen_merges.intersection(&keep_rels).cloned().collect();
    if !overlap.is_empty() {
        let mut sorted = overlap;
        sorted.sort();
        return simple_error(&format!(
            "Conflicting chain where note is both keep_target and merge_source: {}",
            py_list_repr(&sorted)
        ));
    }

    let mut applied: Vec<Value> = Vec::new();
    let mut log_entries: Vec<String> = Vec::new();
    let today = today_iso();

    for (prop, keep_resolved, merge_resolved) in verified_ops {
        let pmap = prop.as_object().cloned().unwrap_or_default();
        let keep_rel = strip(&value_str(
            &pmap.get("keep_target").cloned().unwrap_or(Value::Null),
        ));
        let merge_rel = strip(&value_str(
            &pmap.get("merge_source").cloned().unwrap_or(Value::Null),
        ));
        let (keep_content, keep_utf8) = read_text_preserve_eol(&keep_resolved).unwrap_or_default();
        let (merge_content, merge_utf8) =
            read_text_preserve_eol(&merge_resolved).unwrap_or_default();
        if !keep_utf8 || !merge_utf8 {
            return simple_error(&format!(
                "Refusing merge on non-UTF-8 note ({keep_rel} / {merge_rel})"
            ));
        }
        let (_mp, merge_yaml, _mrb) = split_fm(&merge_content);
        let merge_fm = match &merge_yaml {
            Some(y) if !y.is_empty() => {
                okf_rs::port::parse_frontmatter(y.clone(), false, true).unwrap_or(json!({}))
            }
            _ => json!({}),
        };
        let merge_title = if is_dict(&merge_fm) {
            strip(&str_or(&lookup_fm(&merge_fm, "title"), ""))
        } else {
            String::new()
        };
        let keep_stem = path_stem(&keep_resolved);
        let merge_stem = path_stem(&merge_resolved);
        let merged_text =
            update_merged_frontmatter(&keep_content, &keep_stem, &merge_content, &merge_stem);
        let _ = atomic_write_text(&keep_resolved, &merged_text);

        let mut rewritten_files: Vec<String> = Vec::new();
        let mut candidate_files: Vec<PathBuf> = Vec::new();
        for (root_path, files) in walk(&wiki_root) {
            for fname in files {
                if fname.ends_with(".md") {
                    let fp = root_path.join(&fname);
                    if !path_is_symlink(&fp) {
                        candidate_files.push(fp);
                    }
                }
            }
        }
        let root_index = join_path(&v_root, "index.md");
        if path_is_file(&root_index) && !path_is_symlink(&root_index) {
            candidate_files.push(root_index);
        }
        for target_fp in candidate_files {
            let rel_t = match relative_to(&target_fp, &v_root) {
                Some(r) => r,
                None => continue,
            };
            if target_fp == merge_resolved {
                continue;
            }
            let base_lower = Path::new(&rel_t)
                .file_name()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if rel_t != "index.md"
                && (is_protected_from_lint_fix(&rel_t)
                    || RESERVED_BUNDLE_FILENAMES.contains(&base_lower.as_str()))
            {
                continue;
            }
            let (orig_t, ok_u8) = match read_text_preserve_eol(&target_fp) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if !ok_u8 {
                continue;
            }
            let (new_t, did_rewrite) = rewrite_wikilinks_for_merge(
                &orig_t,
                &merge_rel,
                &merge_stem,
                &merge_title,
                &keep_rel,
                &keep_stem,
            );
            if did_rewrite {
                let _ = atomic_write_text(&target_fp, &new_t);
                rewritten_files.push(rel_t);
            }
        }
        let _ = remove_file_quiet(&merge_resolved);
        applied.push(json!({
            "id": pmap.get("id").cloned().unwrap_or(json!("")),
            "keep_target": keep_rel,
            "merge_source": merge_rel,
            "rewritten_files": rewritten_files,
        }));
        log_entries.push(format!(
            "## [{today}] dedup | Merged [[{merge_stem}]] into [[{keep_stem}]]\n- Removed `{merge_rel}` into `{keep_rel}` and updated {} referencing file(s).\n",
            rewritten_files.len()
        ));
    }

    let log_path = join_path(&v_root, "log.md");
    if !path_is_symlink(&log_path) {
        let mut nl = "\n".to_string();

        let existing_log = if path_is_file(&log_path) {
            let (txt, _) = read_text_preserve_eol(&log_path).unwrap_or_default();
            if txt.contains("\r\n") {
                nl = "\r\n".to_string();
            }
            txt
        } else {
            "# Audit Log\n\n".to_string()
        };
        let entries_block = log_entries.join(&nl).replace('\n', &nl);
        let lines = splitlines_keepends(&existing_log);
        let new_log = if !lines.is_empty() && lines[0].trim_start().starts_with("# ") {
            let mut idx = 1usize;
            while idx < lines.len() && strip(&lines[idx]).is_empty() {
                idx += 1;
            }
            let mut s = lines[..idx].concat();
            s.push_str(&entries_block);
            s.push_str(&nl);
            s.push_str(&lines[idx..].concat());
            s
        } else {
            format!("# Audit Log{nl}{nl}{entries_block}{nl}{existing_log}")
        };
        let _ = atomic_write_text(&log_path, &new_log);
    }

    json!({
        "success": true,
        "vault_path": vault_str,
        "applied_count": applied.len(),
        "skipped_count": proposals.len() - approved_props.len(),
        "applied": applied,
    })
}

fn remove_file_quiet(p: &Path) -> Result<(), String> {
    fs::remove_file(p).map_err(|e| format!("OSError: {e}"))
}

// Keep unused imports from warning.
#[allow(dead_code)]
fn _unused(_a: &Regex, _b: &HashMap<String, HashSet<String>>) {}
