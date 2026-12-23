//! OKF v0.3 migration and portable-link conversion for `scripts/vault_lint.py`.

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::lint::*;
use super::md::mask_markdown_code;
use super::util::*;

const SUBDIR_TITLES: [(&str, &str); 5] = [
    ("sources", "Source Summaries"),
    ("entities", "Entities"),
    ("concepts", "Core Concepts"),
    ("patterns", "Architectural Patterns"),
    ("synthesis", "Synthesis"),
];

fn lstrip_crlf(s: &str) -> String {
    s.trim_start_matches(['\r', '\n']).to_string()
}

fn py_title(s: &str) -> String {
    let mut out = String::new();
    let mut prev_cased = false;
    for ch in s.chars() {
        if ch.is_ascii_alphabetic() || ch.is_alphabetic() {
            if prev_cased {
                out.extend(ch.to_lowercase());
            } else {
                out.extend(ch.to_uppercase());
            }
            prev_cased = true;
        } else {
            out.push(ch);
            prev_cased = false;
        }
    }
    out
}

pub fn migrate_log_content_to_v03(content: &str) -> (String, bool) {
    let bom = if content.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let text = &content[bom.len()..];
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let (_fm_prefix, yaml_text, body) = split_fm_tuple(text);
    let has_fm = yaml_text.is_some();
    let raw_body = if has_fm { body } else { text.to_string() };

    if !has_fm {
        let (masked_check, _masker, _unclosed) = mask_markdown_code(&raw_body);
        let mut all_v03 = true;
        let mut dates_seen: Vec<String> = Vec::new();
        let v03_re = rx("^##\\s+(\\d{4}-\\d{2}-\\d{2})\\s*$");
        for raw_ln in splitlines(&masked_check) {
            if raw_ln.starts_with("## ") {
                let m = v03_re
                    .as_ref()
                    .ok()
                    .and_then(|r| r.captures(&raw_ln).ok().flatten());
                let Some(m) = m else {
                    all_v03 = false;
                    break;
                };
                let d_str = m.get(1).map(|x| x.as_str().to_string()).unwrap_or_default();
                if okf_rs::port::dt::iso_date_only(&d_str).is_none() {
                    all_v03 = false;
                    break;
                }
                dates_seen.push(d_str);
            }
        }
        if all_v03 && dates_seen.windows(2).all(|w| w[0] >= w[1]) {
            return (content.to_string(), false);
        }
    }

    let lines = splitlines(&raw_body);
    let mut preamble: Vec<String> = Vec::new();
    let mut entries_by_date: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current_date: Option<String> = None;
    let mut in_fence: Option<String> = None;
    let mut seen_first_h2 = false;
    let fallback_date = today_iso();

    let v03_re = rx("^##\\s+(\\d{4}-\\d{2}-\\d{2})\\s*$");
    let leg_re = rx("^##\\s+\\[(\\d{4}-\\d{2}-\\d{2})\\]\\s*(.*)$");
    let gen_re = rx("^##\\s+(.+?)\\s*$");

    for line in lines {
        let stripped = line.trim_start();
        if in_fence.is_none() && (stripped.starts_with("```") || stripped.starts_with("~~~")) {
            in_fence = Some(stripped.chars().take(3).collect());
        } else if let Some(fence) = in_fence.clone() {
            if stripped.starts_with(&fence) {
                in_fence = None;
            }
            if seen_first_h2 {
                if let Some(cur) = &current_date {
                    entries_by_date.entry(cur.clone()).or_default().push(line);
                } else {
                    preamble.push(line);
                }
            } else {
                preamble.push(line);
            }
            continue;
        }

        if in_fence.is_none() && line.starts_with("## ") {
            seen_first_h2 = true;
            let mv = v03_re
                .as_ref()
                .ok()
                .and_then(|r| r.captures(&line).ok().flatten());
            let ml = leg_re
                .as_ref()
                .ok()
                .and_then(|r| r.captures(&line).ok().flatten());
            if let Some(m) = mv {
                let d_str = m.get(1).map(|x| x.as_str().to_string()).unwrap_or_default();
                current_date = Some(d_str.clone());
                entries_by_date.entry(d_str).or_default();
            } else if let Some(m) = ml {
                let d_str = m.get(1).map(|x| x.as_str().to_string()).unwrap_or_default();
                let rest = strip(m.get(2).map(|x| x.as_str()).unwrap_or(""));
                current_date = Some(d_str.clone());
                let bucket = entries_by_date.entry(d_str).or_default();
                if !rest.is_empty() {
                    if let Some((op_part, title_part)) = rest.split_once(" | ") {
                        bucket.push(format!("- **{}** | {}", strip(op_part), strip(title_part)));
                    } else {
                        bucket.push(format!("- {rest}"));
                    }
                }
            } else {
                let heading = gen_re
                    .as_ref()
                    .ok()
                    .and_then(|r| r.captures(&line).ok().flatten())
                    .and_then(|m| m.get(1).map(|x| strip(x.as_str())))
                    .unwrap_or_else(|| strip(line.trim_start_matches("## ")));
                let d = current_date
                    .clone()
                    .unwrap_or_else(|| fallback_date.clone());
                current_date = Some(d.clone());
                entries_by_date
                    .entry(d)
                    .or_default()
                    .push(format!("- {heading}"));
            }
            continue;
        }

        if !seen_first_h2 {
            preamble.push(line);
        } else if let Some(cur) = &current_date {
            entries_by_date.entry(cur.clone()).or_default().push(line);
        }
    }

    while preamble.first().is_some_and(|l| strip(l).is_empty()) {
        preamble.remove(0);
    }
    while preamble.last().is_some_and(|l| strip(l).is_empty()) {
        preamble.pop();
    }

    let mut out_chunks: Vec<String> = Vec::new();
    if !preamble.is_empty() {
        out_chunks.push(preamble.join(nl));
    } else {
        out_chunks.push("# Audit Log".to_string());
    }
    for (d_str, body_lines) in entries_by_date.iter().rev() {
        let mut body_lines = body_lines.clone();
        while body_lines.first().is_some_and(|l| strip(l).is_empty()) {
            body_lines.remove(0);
        }
        while body_lines.last().is_some_and(|l| strip(l).is_empty()) {
            body_lines.pop();
        }
        if !body_lines.is_empty() {
            out_chunks.push(format!("## {d_str}{nl}{nl}{}", body_lines.join(nl)));
        } else {
            out_chunks.push(format!("## {d_str}"));
        }
    }
    let new_text = format!("{bom}{}{nl}", out_chunks.join(&format!("{nl}{nl}")));
    let changed = new_text != content;
    (new_text, changed)
}

fn split_fm_tuple(content: &str) -> (String, Option<String>, String) {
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

fn upgrade_bare_bundle_path(
    raw_val: &Value,
    vault_root: &Path,
    file_path: &Path,
) -> Option<String> {
    let Value::String(raw) = raw_val else {
        return None;
    };
    let val = strip(raw);
    if val.is_empty()
        || starts_with_any(&val, &["/", "//", "[[", "#"])
        || rx("^[a-zA-Z][a-zA-Z0-9+.-]*:")
            .map(|r| r.is_match(&val).unwrap_or(false))
            .unwrap_or(false)
        || val.chars().any(|c| c == '\r' || c == '\n' || c == '\t')
    {
        return None;
    }
    let clean = val
        .split('#')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("");
    if clean.is_empty() {
        return None;
    }
    let parent = path_parent(file_path);
    let rel_candidate = PathBuf::from(normpath(&path_str(&join_path(&parent, clean))));
    if relative_to(&resolve(&rel_candidate), vault_root).is_some() && path_exists(&rel_candidate) {
        return None;
    }
    let root_candidate = PathBuf::from(normpath(&path_str(&join_path(vault_root, clean))));
    if relative_to(&resolve(&root_candidate), vault_root).is_some() && path_exists(&root_candidate)
    {
        return Some(format!("/{val}"));
    }
    None
}

fn render_yaml_mapping_list_block(
    key: &str,
    items: &[Value],
    preferred_order: &[&str],
    nl: &str,
) -> String {
    let mut lines = vec![format!("{key}:")];
    for entry in items {
        let Some(em) = as_dict(entry) else { continue };
        let mut ordered: Vec<String> = Vec::new();
        for k in preferred_order {
            if em.contains_key(*k) {
                ordered.push((*k).to_string());
            }
        }
        for k in em.keys() {
            if !ordered.contains(k) {
                ordered.push(k.clone());
            }
        }
        let mut first_kv = true;
        for k in ordered {
            let prefix = if first_kv { "  - " } else { "    " };
            lines.push(format!("{prefix}{k}: {}", format_yaml_value(&get(em, &k))));
            first_kv = false;
        }
    }
    lines.join(nl)
}

fn render_yaml_mapping_block(
    key: &str,
    mapping: &Value,
    preferred_order: &[&str],
    nl: &str,
) -> String {
    let mut lines = vec![format!("{key}:")];
    let Some(map) = as_dict(mapping) else {
        return lines.join(nl);
    };
    let mut ordered: Vec<String> = Vec::new();
    for k in preferred_order {
        if map.contains_key(*k) {
            ordered.push((*k).to_string());
        }
    }
    for k in map.keys() {
        if !ordered.contains(k) {
            ordered.push(k.clone());
        }
    }
    for k in ordered {
        lines.push(format!("  {k}: {}", format_yaml_value(&get(map, &k))));
    }
    lines.join(nl)
}

fn rename_top_level_yaml_key(yaml_text: &str, old_key: &str, new_key: &str, nl: &str) -> String {
    let pattern = rx(&format!("^{}:(.*)$", re_escape_literal(old_key)));
    let lines = splitlines(yaml_text);
    let mut changed = false;
    let mut out_lines: Vec<String> = Vec::new();
    for line in lines {
        if !line.starts_with(' ') && !line.starts_with('\t') {
            let m = pattern
                .as_ref()
                .ok()
                .and_then(|r| r.captures(&line).ok().flatten());
            if let Some(caps) = m {
                let rest = caps.get(1).map(|x| x.as_str()).unwrap_or("");
                out_lines.push(format!("{new_key}:{rest}"));
                changed = true;
                continue;
            }
        }
        out_lines.push(line);
    }
    if changed {
        out_lines.join(nl)
    } else {
        yaml_text.to_string()
    }
}

pub fn encode_md_link_path(rel_posix_path: &str) -> String {
    quote(&rel_posix_path.replace('\\', "/"), "/-._~")
}

fn title_or_desc_from_doc(txt: &str, fallback_stem: &str) -> (String, String) {
    let mut title = fallback_stem.to_string();
    let mut desc = String::new();
    if let Ok(doc) = okf_rs::port::parse_okf_document(txt.to_string(), false, true) {
        let fm = doc.get("frontmatter").cloned().unwrap_or(json!({}));
        if let Some(fmap) = as_dict(&fm) {
            let raw_t = strip(&str_or_empty(&get(fmap, "title")));
            if !raw_t.is_empty() {
                title = raw_t;
            }
            desc = strip(&str_or_empty(&get(fmap, "description")));
        }
    }
    (title, desc)
}

pub fn ensure_wiki_subindexes(vault_root: &Path) -> Vec<String> {
    let v_root = resolve(vault_root);
    let wiki_root = join_path(&v_root, "wiki");
    if !path_is_dir(&wiki_root) || path_is_symlink(&wiki_root) {
        return Vec::new();
    }
    let mut created: Vec<String> = Vec::new();
    let mut subdir_entries: Vec<(String, String, usize)> = Vec::new();

    for child in list_dir(&wiki_root) {
        if !path_is_dir(&child) || path_is_symlink(&child) {
            continue;
        }
        let child_name = path_name(&child);
        if is_ignored_dir(&child_name) || child_name.starts_with('.') {
            continue;
        }
        let notes = glob_md_sorted(&child);
        if notes.is_empty() {
            continue;
        }
        let heading = SUBDIR_TITLES
            .iter()
            .find(|(k, _)| *k == child_name.to_lowercase())
            .map(|(_, v)| (*v).to_string())
            .unwrap_or_else(|| py_title(&child_name.replace(['-', '_'], " ")));
        subdir_entries.push((child_name.clone(), heading.clone(), notes.len()));
        let sub_index = join_path(&child, "index.md");
        if path_exists(&sub_index) || path_is_symlink(&sub_index) {
            continue;
        }
        let mut lines: Vec<String> = vec![
            format!("# {heading}"),
            String::new(),
            format!(
                "OKF v0.3 subdirectory index for `wiki/{child_name}/` (see [Master Index](../../index.md) and [Wiki Index](../index.md))."
            ),
            String::new(),
        ];
        for note_path in notes {
            let (title, desc) = match read_text_preserve_eol(&note_path) {
                Ok((txt, ok)) if ok => title_or_desc_from_doc(&txt, &path_stem(&note_path)),
                _ => (path_stem(&note_path), String::new()),
            };
            let href = encode_md_link_path(&path_name(&note_path));
            if !desc.is_empty() {
                lines.push(format!("- [{title}]({href}): {desc}"));
            } else {
                lines.push(format!("- [{title}]({href})"));
            }
        }
        let _ = atomic_write_text(&sub_index, &format!("{}\n", lines.join("\n")));
        if let Some(rel) = relative_to(&sub_index, &v_root) {
            created.push(rel);
        }
    }

    let wiki_index = join_path(&wiki_root, "index.md");
    if !path_exists(&wiki_index) && !path_is_symlink(&wiki_index) {
        let top_notes = glob_md_sorted(&wiki_root);
        let mut lines: Vec<String> = vec![
            "# Wiki Index".to_string(),
            String::new(),
            "Compiled knowledge directory for this OKF v0.3 bundle (see [Master Index](../index.md)).".to_string(),
            String::new(),
        ];
        if !subdir_entries.is_empty() {
            lines.push("## Sections".to_string());
            lines.push(String::new());
            for (dir_name, heading, count) in &subdir_entries {
                let plural = if *count == 1 { "note" } else { "notes" };
                lines.push(format!(
                    "- [{heading}]({}/index.md): {count} {plural} in `wiki/{dir_name}/`.",
                    encode_md_link_path(dir_name)
                ));
            }
            lines.push(String::new());
        }
        if !top_notes.is_empty() {
            lines.push("## Ledgers & Notes".to_string());
            lines.push(String::new());
            for note_path in top_notes {
                let (title, desc) = match read_text_preserve_eol(&note_path) {
                    Ok((txt, ok)) if ok => title_or_desc_from_doc(&txt, &path_stem(&note_path)),
                    _ => (path_stem(&note_path), String::new()),
                };
                let href = encode_md_link_path(&path_name(&note_path));
                if !desc.is_empty() {
                    lines.push(format!("- [{title}]({href}): {desc}"));
                } else {
                    lines.push(format!("- [{title}]({href})"));
                }
            }
            lines.push(String::new());
        }
        let body = format!("{}\n", lines.join("\n").trim_end());
        let _ = atomic_write_text(&wiki_index, &body);
        created.push("wiki/index.md".to_string());
    }
    created
}

pub fn convert_wikilinks_to_markdown_links_path(vault_root: &Path) -> Value {
    let v_root = resolve(vault_root);
    let mut all_md: Vec<(String, PathBuf, String)> = Vec::new(); // rel, full, base
    let mut raw_assets: Vec<(String, PathBuf, String)> = Vec::new();
    for (root_path, files) in walk(&v_root) {
        let rel_dir = match relative_to(&root_path, &v_root) {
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
            if relative_to(&resolved_file, &v_root).is_none() {
                continue;
            }
            let rel_path = match relative_to(&full_path, &v_root) {
                Some(r) => r,
                None => continue,
            };
            let base_name = path_stem(Path::new(&f));
            if f.ends_with(".md") {
                all_md.push((rel_path, full_path, base_name));
            } else {
                raw_assets.push((rel_path, full_path, base_name));
            }
        }
    }

    let mut name_to_rel: HashMap<String, String> = HashMap::new();
    for (rel_path, full_path, base_name) in &raw_assets {
        let full_name = full_path
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        name_to_rel.insert(full_name, rel_path.clone());
        name_to_rel.insert(base_name.to_lowercase(), rel_path.clone());
        name_to_rel.insert(rel_path.to_lowercase(), rel_path.clone());
        if let Some(rest) = rel_path.strip_prefix("raw/") {
            name_to_rel.insert(rest.to_lowercase(), rel_path.clone());
        }
    }
    let set_md_alias = |map: &mut HashMap<String, String>, key: &str, target_rel: &str| {
        let existing = map.get(key).cloned();
        let replace = match &existing {
            None => true,
            Some(e) => {
                !e.ends_with(".md") || target_rel.matches('/').count() < e.matches('/').count()
            }
        };
        if replace {
            map.insert(key.to_string(), target_rel.to_string());
        }
    };
    for (rel_path, _full, base_name) in &all_md {
        set_md_alias(&mut name_to_rel, &base_name.to_lowercase(), rel_path);
        name_to_rel.insert(rel_path.to_lowercase(), rel_path.clone());
        if rel_path.ends_with(".md") {
            set_md_alias(
                &mut name_to_rel,
                &rel_path[..rel_path.len() - 3].to_lowercase(),
                rel_path,
            );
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

    let keys: Vec<String> = all_md.iter().map(|(r, _, _)| r.clone()).collect();
    let mut graph = Graph::new(&keys);
    let mut by_rel: HashMap<String, (PathBuf, String)> = HashMap::new();
    for (rel_path, full_path, base_name) in &all_md {
        by_rel.insert(rel_path.clone(), (full_path.clone(), base_name.clone()));
        let fm_obj: Option<Value> = match read_text_preserve_eol(full_path) {
            Ok((txt, true)) => match okf_rs::port::parse_okf_document(txt, false, true) {
                Ok(doc) => {
                    if truthy(&doc.get("has_frontmatter").cloned().unwrap_or(Value::Null))
                        && as_dict(&doc.get("frontmatter").cloned().unwrap_or(Value::Null))
                            .is_some()
                    {
                        doc.get("frontmatter").cloned()
                    } else {
                        None
                    }
                }
                Err(_) => None,
            },
            _ => None,
        };
        if let Some(node) = graph.get_mut(rel_path) {
            node.frontmatter = fm_obj;
        }
    }

    let mut converted_files: Vec<String> = Vec::new();
    let mut links_converted: i64 = 0;
    let mut rels: Vec<String> = all_md.iter().map(|(r, _, _)| r.clone()).collect();
    rels.sort();
    let fm_re_caps = |text: &str| frontmatter_match(text);
    let wl_full_re = rx("^\\[\\[([^\\]\\n]+)\\]\\]$");
    let portable_re = rx("(?<!!)\\[\\[([^\\]\\n]+)\\]\\]");
    let pipe_re = rx("\\\\?\\|").ok();

    for rel_path in rels {
        if is_protected_from_portable_links(&rel_path) {
            continue;
        }
        let Some((fp, _base)) = by_rel.get(&rel_path) else {
            continue;
        };
        let (orig, ok_u8) = match read_text_preserve_eol(fp) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if !ok_u8 {
            continue;
        }
        let bom = if orig.starts_with('\u{feff}') {
            "\u{feff}"
        } else {
            ""
        };
        let text = &orig[bom.len()..];
        let fm_match = fm_re_caps(text);
        let mut new_fm_prefix = String::new();
        let mut body_part = text.to_string();
        let mut fm_changed = false;

        if let Some((fm_nl, yaml_opt, close_nl, body)) = fm_match {
            let yaml_text = yaml_opt.unwrap_or_default();
            body_part = body;
            let mut updated_yaml = yaml_text.clone();
            let fm = okf_rs::port::parse_frontmatter(yaml_text.clone(), true, true).ok();
            if let Some(Value::Object(fm_map)) = &fm {
                let keys: Vec<String> = fm_map.keys().cloned().collect();
                for ep_key in keys {
                    if epistemic_edge_type_for_key(&ep_key).is_none() {
                        continue;
                    }
                    let raw_val = get(fm_map, &ep_key);
                    if let Value::Array(items) = &raw_val {
                        let mut new_items: Vec<String> = Vec::new();
                        let mut list_changed = false;
                        let mut all_str = true;
                        for item in items {
                            let Value::String(s_item) = item else {
                                all_str = false;
                                break;
                            };
                            let s_item = strip(s_item);
                            let m_wl = wl_full_re
                                .as_ref()
                                .ok()
                                .and_then(|r| r.captures(&s_item).ok().flatten());
                            if let Some(caps) = m_wl {
                                let raw_inner =
                                    strip(caps.get(1).map(|x| x.as_str()).unwrap_or(""));
                                let tgt_part = match &pipe_re {
                                    Some(r) => split_first(&raw_inner, r),
                                    None => raw_inner.clone(),
                                };
                                let tgt_part = strip(tgt_part.split('#').next().unwrap_or(""));
                                let dst_rel = if tgt_part.is_empty() {
                                    None
                                } else {
                                    resolve_target(&tgt_part, &name_to_rel, &graph)
                                };
                                if let Some(dst) = dst_rel {
                                    new_items.push(format!("/{dst}"));
                                    list_changed = true;
                                    links_converted += 1;
                                    continue;
                                }
                            }
                            new_items.push(s_item);
                        }
                        if all_str && list_changed {
                            let mut block_lines = vec![format!("{ep_key}:")];
                            for it in &new_items {
                                block_lines
                                    .push(format!("  - \"{}\"", escape_double_quoted_yaml_str(it)));
                            }
                            updated_yaml = replace_top_level_key_block(
                                &updated_yaml,
                                &ep_key,
                                &block_lines.join(&fm_nl),
                                &fm_nl,
                            );
                            fm_changed = true;
                        }
                    } else if let Value::String(raw_s) = &raw_val {
                        let s_val = strip(raw_s);
                        let m_wl = wl_full_re
                            .as_ref()
                            .ok()
                            .and_then(|r| r.captures(&s_val).ok().flatten());
                        if let Some(caps) = m_wl {
                            let raw_inner = strip(caps.get(1).map(|x| x.as_str()).unwrap_or(""));
                            let tgt_part = match &pipe_re {
                                Some(r) => split_first(&raw_inner, r),
                                None => raw_inner.clone(),
                            };
                            let tgt_part = strip(tgt_part.split('#').next().unwrap_or(""));
                            let dst_rel = if tgt_part.is_empty() {
                                None
                            } else {
                                resolve_target(&tgt_part, &name_to_rel, &graph)
                            };
                            if let Some(dst) = dst_rel {
                                let replacement_scalar = format!(
                                    "{ep_key}: \"{}\"",
                                    escape_double_quoted_yaml_str(&format!("/{dst}"))
                                );
                                updated_yaml = replace_top_level_key_block(
                                    &updated_yaml,
                                    &ep_key,
                                    &replacement_scalar,
                                    &fm_nl,
                                );
                                fm_changed = true;
                                links_converted += 1;
                            }
                        }
                    }
                }
            }
            new_fm_prefix = format!("---{fm_nl}{updated_yaml}{fm_nl}---{close_nl}");
        }

        let (masked_body, restore_body, _unclosed) = mask_markdown_code(&body_part);
        let src_dir = {
            let d = posix_dirname(&rel_path);
            if d.is_empty() { ".".to_string() } else { d }
        };
        let body_links_changed = Cell::new(0usize);
        let converted_masked = match &portable_re {
            Ok(re) => re
                .replace_all(&masked_body, |caps: &fancy_regex::Captures<'_, str>| {
                    let raw_inner = strip(caps.get(1).map(|x| x.as_str()).unwrap_or(""));
                    let mut parts: Vec<String> = Vec::new();
                    if let Some(r) = &pipe_re {
                        let mut count = 0;
                        for c in r.splitn(&raw_inner, 2).flatten() {
                            parts.push(c.to_string());
                            count += 1;
                            if count >= 2 {
                                break;
                            }
                        }
                    }
                    if parts.is_empty() {
                        parts.push(raw_inner.clone());
                    }
                    let raw_target = strip(parts.first().map(String::as_str).unwrap_or(""));
                    let explicit_alias = if parts.len() > 1 {
                        strip(&parts[1])
                    } else {
                        String::new()
                    };
                    if raw_target.is_empty() || raw_target.starts_with('#') {
                        return caps
                            .get(0)
                            .map(|m| m.as_str().to_string())
                            .unwrap_or_default();
                    }
                    let mut frag = String::new();
                    let mut target_no_frag = raw_target.clone();
                    if raw_target.contains('#') {
                        let (t, f) = raw_target.split_once('#').unwrap_or((&raw_target, ""));
                        target_no_frag = strip(t);
                        frag = strip(f);
                    }
                    if target_no_frag.is_empty() {
                        return caps
                            .get(0)
                            .map(|m| m.as_str().to_string())
                            .unwrap_or_default();
                    }
                    let dst_rel = match resolve_target(&target_no_frag, &name_to_rel, &graph) {
                        Some(d) => d,
                        None => {
                            return caps
                                .get(0)
                                .map(|m| m.as_str().to_string())
                                .unwrap_or_default();
                        }
                    };
                    let rel_href = posix_relpath(&dst_rel, &src_dir);
                    let mut encoded_href = encode_md_link_path(&rel_href);
                    if !frag.is_empty() {
                        encoded_href = format!("{encoded_href}#{}", quote(&frag, "-._~"));
                    }
                    let label = if !explicit_alias.is_empty() {
                        explicit_alias
                    } else {
                        let l = remove_suffix(
                            target_no_frag.split('/').next_back().unwrap_or(""),
                            ".md",
                        );
                        let l = strip(l);
                        if l.is_empty() {
                            path_stem(Path::new(&dst_rel))
                        } else {
                            l
                        }
                    };
                    let safe_label = label.replace(']', "\\]");
                    body_links_changed.set(body_links_changed.get() + 1);
                    format!("[{safe_label}]({encoded_href})")
                })
                .to_string(),
            Err(_) => masked_body.clone(),
        };
        let changed_links = body_links_changed.get();
        if changed_links > 0 || fm_changed {
            let new_body = if changed_links > 0 {
                restore_body.restore(&converted_masked)
            } else {
                body_part
            };
            let new_content = format!("{bom}{new_fm_prefix}{new_body}");
            if new_content != orig {
                let _ = atomic_write_text(fp, &new_content);
                converted_files.push(rel_path);
                links_converted += changed_links as i64;
            }
        }
    }

    json!({
        "converted_files": converted_files,
        "links_converted": links_converted,
    })
}

pub fn migrate_vault_to_v03_value(vault_root: Value, portable_links: bool) -> Value {
    let path = match py_path(&vault_root) {
        Ok(p) => p,
        Err(e) => return error_result(&e, ""),
    };
    migrate_vault_to_v03_path(&path, portable_links)
}

pub fn migrate_vault_to_v03_path(vault_root: &Path, portable_links: bool) -> Value {
    let v_root = resolve(vault_root);
    let mut migrated_files: Vec<String> = Vec::new();
    let errors: Vec<Value> = Vec::new();

    let root_index = join_path(&v_root, "index.md");
    if path_is_file(&root_index)
        && !path_is_symlink(&root_index)
        && let Ok((orig, ok_u8)) = read_text_preserve_eol(&root_index)
        && ok_u8
    {
        let bom = if orig.starts_with('\u{feff}') {
            "\u{feff}"
        } else {
            ""
        };
        let text = &orig[bom.len()..];
        let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let fm_match = frontmatter_match(text);
        let name = path_name(&v_root);
        let default_title = {
            let t = name.replace(['-', '_'], " ");
            let t = strip(&t);
            if t.is_empty() {
                "Knowledge Vault".to_string()
            } else {
                t
            }
        };
        let default_desc = "OKF v0.3 Knowledge Compiler vault catalog.".to_string();
        let mut new_content = orig.clone();
        if fm_match.is_none() {
            let fm_block = format!(
                "---{nl}okf_version: \"0.3\"{nl}title: {}{nl}description: {}{nl}---{nl}{nl}",
                format_yaml_scalar(&Value::String(default_title.clone())),
                format_yaml_scalar(&Value::String(default_desc.clone()))
            );
            new_content = format!("{bom}{fm_block}{}", lstrip_crlf(text));
        } else if let Some((fm_nl, yaml_opt, close_nl, body)) = fm_match {
            let yaml_text = yaml_opt.unwrap_or_default();
            let fm = okf_rs::port::parse_frontmatter(yaml_text.clone(), false, true)
                .unwrap_or(json!({}));
            let fmap = as_dict(&fm).cloned().unwrap_or_default();
            let mut updated_yaml = yaml_text.clone();
            let okf_ver = fmap.get("okf_version").cloned().unwrap_or(Value::Null);
            let okf_ver_is_str = matches!(okf_ver, Value::String(_));
            if strip(&str_or_empty(&okf_ver)) != "0.3" || !okf_ver_is_str {
                updated_yaml = replace_top_level_key_block(
                    &updated_yaml,
                    "okf_version",
                    "okf_version: \"0.3\"",
                    &fm_nl,
                );
            }
            if strip(&str_or_empty(&get(&fmap, "title"))).is_empty() {
                updated_yaml = replace_top_level_key_block(
                    &updated_yaml,
                    "title",
                    &format!(
                        "title: {}",
                        format_yaml_scalar(&Value::String(default_title.clone()))
                    ),
                    &fm_nl,
                );
            }
            if strip(&str_or_empty(&get(&fmap, "description"))).is_empty() {
                updated_yaml = replace_top_level_key_block(
                    &updated_yaml,
                    "description",
                    &format!(
                        "description: {}",
                        format_yaml_scalar(&Value::String(default_desc.clone()))
                    ),
                    &fm_nl,
                );
            }
            if updated_yaml != yaml_text {
                new_content = format!("{bom}---{fm_nl}{updated_yaml}{fm_nl}---{close_nl}{body}");
            }
        }
        if new_content != orig {
            let _ = atomic_write_text(&root_index, &new_content);
            migrated_files.push("index.md".to_string());
        }
    }

    for log_cand in [
        join_path(&v_root, "log.md"),
        join_path(&join_path(&v_root, "wiki"), "log.md"),
    ] {
        if path_is_file(&log_cand)
            && !path_is_symlink(&log_cand)
            && let Ok((orig, ok_u8)) = read_text_preserve_eol(&log_cand)
            && ok_u8
        {
            let (new_log, changed) = migrate_log_content_to_v03(&orig);
            if changed {
                let _ = atomic_write_text(&log_cand, &new_log);
                if let Some(rel) = relative_to(&log_cand, &v_root) {
                    migrated_files.push(rel);
                }
            }
        }
    }

    let wiki_root = join_path(&v_root, "wiki");
    if path_is_dir(&wiki_root) && !path_is_symlink(&wiki_root) {
        for (root_path, files) in walk(&wiki_root) {
            for fname in files {
                if !fname.ends_with(".md") {
                    continue;
                }
                let fp = root_path.join(&fname);
                if path_is_symlink(&fp) {
                    continue;
                }
                let rel_posix = match relative_to(&fp, &v_root) {
                    Some(r) => r,
                    None => continue,
                };
                let (orig, ok_u8) = match read_text_preserve_eol(&fp) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                if !ok_u8 {
                    continue;
                }
                if fname.to_lowercase() == "index.md" {
                    let bom = if orig.starts_with('\u{feff}') {
                        "\u{feff}"
                    } else {
                        ""
                    };
                    let text = &orig[bom.len()..];
                    let (_p, y_txt, b_txt) = split_fm_tuple(text);
                    if y_txt.is_some() {
                        let cleaned_sub = format!("{bom}{}", lstrip_crlf(&b_txt));
                        if cleaned_sub != orig {
                            let _ = atomic_write_text(&fp, &cleaned_sub);
                            migrated_files.push(rel_posix.clone());
                        }
                    }
                    continue;
                }
                if fname.to_lowercase() == "log.md" || is_protected_from_migrate_sources(&rel_posix)
                {
                    continue;
                }
                let bom = if orig.starts_with('\u{feff}') {
                    "\u{feff}"
                } else {
                    ""
                };
                let text = &orig[bom.len()..];
                let Some((fm_nl, yaml_opt, close_nl, body)) = frontmatter_match(text) else {
                    continue;
                };
                let yaml_text = yaml_opt.unwrap_or_default();
                let fm = match okf_rs::port::parse_frontmatter(yaml_text.clone(), true, true) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let fmap = as_dict(&fm).cloned().unwrap_or_default();
                let mut updated_yaml = yaml_text.clone();
                for scalar_key in ["superseded_by", "resource", "computation"] {
                    let upgraded = upgrade_bare_bundle_path(
                        &fmap.get(scalar_key).cloned().unwrap_or(Value::Null),
                        &v_root,
                        &fp,
                    );
                    if let Some(up) = upgraded {
                        updated_yaml = replace_top_level_key_block(
                            &updated_yaml,
                            scalar_key,
                            &format!("{scalar_key}: {}", format_yaml_scalar(&Value::String(up))),
                            &fm_nl,
                        );
                    }
                }
                let raw_sources = fmap.get("sources").cloned().unwrap_or(Value::Null);
                if matches!(raw_sources, Value::Array(_) | Value::Object(_)) {
                    let src_items: Vec<Value> = match &raw_sources {
                        Value::Array(a) => a.clone(),
                        _ => vec![raw_sources.clone()],
                    };
                    let mut new_sources: Vec<Value> = Vec::new();
                    let mut sources_changed = false;
                    let mut all_dicts = true;
                    for item in src_items {
                        let Some(im) = as_dict(&item) else {
                            all_dicts = false;
                            break;
                        };
                        let mut entry = im.clone();
                        let upgraded_res =
                            upgrade_bare_bundle_path(&get(im, "resource"), &v_root, &fp);
                        if let Some(ur) = upgraded_res {
                            entry.insert("resource".to_string(), Value::String(ur));
                            sources_changed = true;
                        }
                        new_sources.push(Value::Object(entry));
                    }
                    if all_dicts && sources_changed {
                        let block = render_yaml_mapping_list_block(
                            "sources",
                            &new_sources,
                            &["id", "resource"],
                            &fm_nl,
                        );
                        updated_yaml =
                            replace_top_level_key_block(&updated_yaml, "sources", &block, &fm_nl);
                    }
                }
                for map_key in ["executor", "attester"] {
                    if let Some(m_val) = fmap.get(map_key).cloned()
                        && let Some(mm) = as_dict(&m_val)
                    {
                        let upgraded_res =
                            upgrade_bare_bundle_path(&get(mm, "resource"), &v_root, &fp);
                        if let Some(ur) = upgraded_res {
                            let mut new_map = mm.clone();
                            new_map.insert("resource".to_string(), Value::String(ur));
                            let block = render_yaml_mapping_block(
                                map_key,
                                &Value::Object(new_map),
                                &["resource", "receipt"],
                                &fm_nl,
                            );
                            updated_yaml =
                                replace_top_level_key_block(&updated_yaml, map_key, &block, &fm_nl);
                        }
                    }
                }
                let fm_keys_lower: HashMap<String, String> =
                    fmap.keys().map(|k| (k.to_lowercase(), k.clone())).collect();
                for bare_key in EPISTEMIC_EDGE_CANONICAL_TYPES {
                    let x_key = format!("x-kc-{bare_key}");
                    if fm_keys_lower.contains_key(bare_key)
                        && !fm_keys_lower.contains_key(&x_key)
                        && let Some(orig_key_name) = fm_keys_lower.get(bare_key)
                    {
                        updated_yaml =
                            rename_top_level_yaml_key(&updated_yaml, orig_key_name, &x_key, &fm_nl);
                    }
                }
                if updated_yaml != yaml_text {
                    let new_content =
                        format!("{bom}---{fm_nl}{updated_yaml}{fm_nl}---{close_nl}{body}");
                    if new_content != orig {
                        let _ = atomic_write_text(&fp, &new_content);
                        migrated_files.push(rel_posix);
                    }
                }
            }
        }
    }

    for sub in ensure_wiki_subindexes(&v_root) {
        if !migrated_files.contains(&sub) {
            migrated_files.push(sub);
        }
    }

    let mut portable_converted: Vec<String> = Vec::new();
    if portable_links {
        let p_res = convert_wikilinks_to_markdown_links_path(&v_root);
        if let Some(arr) = p_res.get("converted_files").and_then(Value::as_array) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    let s = s.to_string();
                    portable_converted.push(s.clone());
                    if !migrated_files.contains(&s) {
                        migrated_files.push(s);
                    }
                }
            }
        }
    }

    json!({
        "migrated_files": migrated_files,
        "portable_links_files": portable_converted,
        "errors": errors,
    })
}

#[allow(dead_code)]
fn _keep_imports(_a: &PathBuf, _b: &HashSet<String>, _c: &Cell<usize>) {}
