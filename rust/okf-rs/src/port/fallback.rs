//! `extract_string_list`, its anchor resolver, and the key-block fallback.

use super::docs::{parse_frontmatter_raw, split_frontmatter_raw};
use super::util::*;
use super::yaml::{MAX_NESTING_DEPTH, flow_bracket_balance, parse_key_token, strip_inline_comment};
use kc_vault_shared::pytext::is_py_space;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

const MAX_FRONTMATTER_BYTES: usize = 16 * 1024;

struct Defs {
    order: Vec<String>,
    map: HashMap<String, Vec<(usize, usize, String)>>,
}

pub struct AnchorResolver {
    fm_text: String,
    lines: Vec<String>,
    defs: Option<Defs>,
    memo: HashMap<(String, Option<String>), Vec<String>>,
    in_progress: HashSet<(String, Option<String>)>,
    warmed_keys: HashSet<Option<String>>,
}

impl AnchorResolver {
    pub fn new(fm_text: &str) -> Self {
        Self {
            fm_text: fm_text.to_string(),
            lines: Vec::new(),
            defs: None,
            memo: HashMap::new(),
            in_progress: HashSet::new(),
            warmed_keys: HashSet::new(),
        }
    }

    fn ensure_index(&mut self) {
        if self.defs.is_some() {
            return;
        }
        self.lines = py_lines(&self.fm_text);
        let mut order = Vec::new();
        let mut map: HashMap<String, Vec<(usize, usize, String)>> = HashMap::new();
        for (idx, raw_line) in self.lines.iter().enumerate() {
            if !raw_line.contains('&') {
                continue;
            }
            let line_no_comment = strip_inline_comment(raw_line);
            if !line_no_comment.contains('&') {
                continue;
            }
            for (amp_col, end, anc) in find_anchor_defs(&line_no_comment) {
                let rest_part = sub_chars(&line_no_comment, end, char_len(&line_no_comment));
                let rest = strip_node_properties(&strip_ws(&rest_part));
                if !map.contains_key(&anc) {
                    order.push(anc.clone());
                }
                map.entry(anc).or_default().push((idx, amp_col, rest));
            }
        }
        self.defs = Some(Defs { order, map });
    }

    pub fn resolve(
        &mut self,
        anchor_name: &str,
        key: Option<String>,
    ) -> Result<Vec<String>, String> {
        self.ensure_index();
        let (count, order) = match self.defs.as_ref() {
            Some(d) => (d.map.len(), d.order.clone()),
            None => (0, Vec::new()),
        };
        let key_opt = key.clone();
        if count > 8 && !self.warmed_keys.contains(&key_opt) {
            self.warmed_keys.insert(key_opt.clone());
            for anc in &order {
                self.resolve_single(anc, key_opt.clone(), 46)?;
            }
            for anc in order.iter().rev() {
                self.resolve_single(anc, key_opt.clone(), 46)?;
            }
        }
        self.resolve_single(anchor_name, key, 0)
    }

    fn resolve_single(
        &mut self,
        anchor_name: &str,
        key: Option<String>,
        depth: usize,
    ) -> Result<Vec<String>, String> {
        let cache_key = (anchor_name.to_string(), key.clone());
        if let Some(hit) = self.memo.get(&cache_key) {
            return Ok(hit.clone());
        }
        if self.in_progress.contains(&cache_key) || depth > 48 {
            return Ok(Vec::new());
        }
        let entries = self
            .defs
            .as_ref()
            .and_then(|d| d.map.get(anchor_name).cloned())
            .unwrap_or_default();
        if entries.is_empty() {
            self.memo.insert(cache_key, Vec::new());
            return Ok(Vec::new());
        }

        self.in_progress.insert(cache_key.clone());
        let mut results: Vec<String> = Vec::new();
        let mut seen_res: HashSet<String> = HashSet::new();
        let mut seen_alias_refs: HashSet<String> = HashSet::new();
        let mut clipped_by_depth = false;

        for (line_idx, amp_col, rest) in entries {
            let raw_line = self.lines.get(line_idx).cloned().unwrap_or_default();
            let line_no_comment = strip_inline_comment(&raw_line);
            let prefix = sub_chars(&line_no_comment, 0, amp_col);
            let line_indent = char_len(&raw_line) - char_len(lstrip_sp_tab(&raw_line));

            if rest.is_empty() {
                let mut block_lines: Vec<String> = Vec::new();
                let mut j = line_idx + 1;
                while j < self.lines.len() {
                    let j_raw = self.lines[j].clone();
                    let j_strip = strip_ws(&j_raw);
                    if j_strip.is_empty() || j_strip.starts_with('#') {
                        block_lines.push(j_raw);
                        j += 1;
                        continue;
                    }
                    let j_indent = char_len(&j_raw) - char_len(lstrip_sp_tab(&j_raw));
                    if j_indent > line_indent
                        || (j_indent == line_indent
                            && (j_strip == "-" || j_strip.starts_with("- ")))
                    {
                        block_lines.push(j_raw);
                        j += 1;
                        continue;
                    }
                    break;
                }
                if !block_lines.is_empty() {
                    for bl in &block_lines {
                        let b_clean = strip_ws(&strip_inline_comment(bl));
                        if key.as_ref().is_some_and(|k| !k.is_empty()) && b_clean.starts_with("<<:")
                        {
                            let after: String = b_clean.chars().skip(3).collect();
                            for m_ref in find_star_refs(&after) {
                                self.add_or_resolve(
                                    &format!("*{m_ref}"),
                                    &key,
                                    depth,
                                    &mut results,
                                    &mut seen_res,
                                    &mut seen_alias_refs,
                                    &mut clipped_by_depth,
                                )?;
                            }
                        } else if b_clean.starts_with("- ") {
                            let body: String = b_clean.chars().skip(2).collect();
                            self.add_or_resolve(
                                &body,
                                &key,
                                depth,
                                &mut results,
                                &mut seen_res,
                                &mut seen_alias_refs,
                                &mut clipped_by_depth,
                            )?;
                        }
                    }
                    if let Some(k) = key.as_ref().filter(|k| !k.is_empty()) {
                        let dedented_block = dedent_ignoring_comments(&block_lines.join("\n"));
                        let values = extract_key_block_fallback(&dedented_block, k, Some(self))?;
                        for sv in values {
                            if let Value::Array(arr) = sv {
                                for item in arr {
                                    self.add_or_resolve(
                                        &value_str(&item),
                                        &key,
                                        depth,
                                        &mut results,
                                        &mut seen_res,
                                        &mut seen_alias_refs,
                                        &mut clipped_by_depth,
                                    )?;
                                }
                            } else if !matches!(sv, Value::Null) {
                                self.add_or_resolve(
                                    &value_str(&sv),
                                    &key,
                                    depth,
                                    &mut results,
                                    &mut seen_res,
                                    &mut seen_alias_refs,
                                    &mut clipped_by_depth,
                                )?;
                            }
                        }
                    }
                }
                continue;
            }

            if rest.starts_with('[') || rest.starts_with('{') {
                let mut flow_parts = vec![rest.clone()];
                let mut j = line_idx + 1;
                while j < self.lines.len() {
                    let joined = flow_parts.join("\n");
                    match flow_bracket_balance(&joined) {
                        Ok(0) => break,
                        Err(_) => break,
                        _ => {}
                    }
                    flow_parts.push(strip_ws(&strip_inline_comment(&self.lines[j])));
                    j += 1;
                }
                let flow_str = strip_ws(&flow_parts.join(" "));
                if flow_str.starts_with('[') {
                    let fcs = chars(&flow_str);
                    let mut inner = sub_chars(&flow_str, 1, fcs.len());
                    if inner.ends_with(']') {
                        let ics = chars(&inner);
                        inner = sub_chars(&inner, 0, ics.len() - 1);
                    }
                    for item in super::yaml::split_flow_items(&inner) {
                        self.add_or_resolve(
                            &item,
                            &key,
                            depth,
                            &mut results,
                            &mut seen_res,
                            &mut seen_alias_refs,
                            &mut clipped_by_depth,
                        )?;
                    }
                } else if flow_str.starts_with('{') {
                    let fcs = chars(&flow_str);
                    let mut inner = sub_chars(&flow_str, 1, fcs.len());
                    if inner.ends_with('}') {
                        let ics = chars(&inner);
                        inner = sub_chars(&inner, 0, ics.len() - 1);
                    }
                    for entry in super::yaml::split_flow_items(&inner) {
                        let c_idx = super::yaml::find_top_level_colon(&entry);
                        if c_idx > 0 {
                            let ci = c_idx as usize;
                            let e_key = parse_key_token(&sub_chars(&entry, 0, ci), false)?;
                            let ecs = chars(&entry);
                            let e_val = strip_ws(&ecs[ci + 1..].iter().collect::<String>());
                            if key.is_none() || key.as_ref().is_some_and(|k| k == &e_key) {
                                if e_val.starts_with('[') && e_val.ends_with(']') {
                                    let ecs2 = chars(&e_val);
                                    let sub_inner = sub_chars(&e_val, 1, ecs2.len() - 1);
                                    for sub_it in super::yaml::split_flow_items(&sub_inner) {
                                        self.add_or_resolve(
                                            &sub_it,
                                            &key,
                                            depth,
                                            &mut results,
                                            &mut seen_res,
                                            &mut seen_alias_refs,
                                            &mut clipped_by_depth,
                                        )?;
                                    }
                                } else {
                                    self.add_or_resolve(
                                        &e_val,
                                        &key,
                                        depth,
                                        &mut results,
                                        &mut seen_res,
                                        &mut seen_alias_refs,
                                        &mut clipped_by_depth,
                                    )?;
                                }
                            } else if key.is_some() && e_key == "<<" {
                                for m_ref in find_star_refs(&e_val) {
                                    self.add_or_resolve(
                                        &format!("*{m_ref}"),
                                        &key,
                                        depth,
                                        &mut results,
                                        &mut seen_res,
                                        &mut seen_alias_refs,
                                        &mut clipped_by_depth,
                                    )?;
                                }
                            }
                        }
                    }
                }
                continue;
            }

            let in_flow = match flow_bracket_balance(&prefix) {
                Ok(bal) => bal > 0,
                Err(_) => prefix.contains('[') || prefix.contains('{'),
            };
            let rest_val = if in_flow {
                truncate_at_flow_delimiter(&rest)
            } else {
                rest
            };
            self.add_or_resolve(
                &rest_val,
                &key,
                depth,
                &mut results,
                &mut seen_res,
                &mut seen_alias_refs,
                &mut clipped_by_depth,
            )?;
        }

        self.in_progress.remove(&cache_key);
        if !clipped_by_depth {
            self.memo.insert(cache_key, results.clone());
        }
        Ok(results)
    }

    #[allow(clippy::too_many_arguments)]
    fn add_or_resolve(
        &mut self,
        tok_str: &str,
        key: &Option<String>,
        depth: usize,
        results: &mut Vec<String>,
        seen_res: &mut HashSet<String>,
        seen_alias_refs: &mut HashSet<String>,
        clipped: &mut bool,
    ) -> Result<(), String> {
        let cleaned = clean_fallback_token(&strip_ws(&strip_inline_comment(tok_str)));
        if cleaned.is_empty() {
            return Ok(());
        }
        if let Some(ref_name) = parse_alias_token(&cleaned) {
            if seen_alias_refs.contains(&ref_name) {
                return Ok(());
            }
            seen_alias_refs.insert(ref_name.clone());
            let ref_cache = (ref_name.clone(), key.clone());
            if !self.memo.contains_key(&ref_cache) && depth + 1 > 48 {
                *clipped = true;
                return Ok(());
            }
            let sub_vals = self.resolve_single(&ref_name, key.clone(), depth + 1)?;
            if sub_vals.is_empty() && !self.memo.contains_key(&ref_cache) {
                *clipped = true;
            }
            for sub in sub_vals {
                if seen_res.insert(sub.clone()) {
                    results.push(sub);
                }
            }
        } else if seen_res.insert(cleaned.clone()) {
            results.push(cleaned);
        }
        Ok(())
    }
}

fn parse_alias_token(v: &str) -> Option<String> {
    let cs = chars(v);
    if cs.first() != Some(&'*') {
        return None;
    }
    let start = 1;
    let mut i = start;
    while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '_' || cs[i] == '-') {
        i += 1;
    }
    if i == start {
        return None;
    }
    let name: String = cs[start..i].iter().collect();
    if i == cs.len() {
        return Some(name);
    }
    let mut j = i;
    let ws_start = j;
    while j < cs.len() && is_py_space(cs[j]) {
        j += 1;
    }
    if j == ws_start || j >= cs.len() || cs[j] != '#' {
        return None;
    }
    j += 1;
    if cs[j..].contains(&'\n') {
        return None;
    }
    Some(name)
}

pub fn matches_top_level_key(line: &str, key: &str) -> isize {
    if line.is_empty() || starts_any(line, &[" ", "\t", "-"]) {
        return -1;
    }
    let head: String = line.chars().take(char_len(key) + 48).collect();
    if !head.contains(key) && !head.contains('\\') {
        return -1;
    }
    let cleaned = strip_inline_comment(line);
    let colon_idx = super::yaml::find_top_level_colon(&cleaned);
    if colon_idx <= 0 {
        return -1;
    }
    let raw_key_part = strip_node_properties(&sub_chars(&cleaned, 0, colon_idx as usize));
    let parsed_key = parse_key_token(&raw_key_part, false).unwrap_or_default();
    if parsed_key == key { colon_idx } else { -1 }
}

pub fn clean_fallback_token(tok: &str) -> String {
    let mut t = strip_node_properties(tok);
    if t.is_empty() {
        return String::new();
    }
    let mut guard = 0;
    while t.starts_with('[') && t.ends_with(']') && guard < 1024 {
        let tcs = chars(&t);
        let inner = sub_chars(&t, 1, tcs.len() - 1);
        t = strip_node_properties(&strip_ws(&inner));
        guard += 1;
    }
    if t.starts_with('[') || t.ends_with(']') {
        t = strip_node_properties(&strip_flow_chars_ws(&t));
    }
    if t.is_empty() {
        return String::new();
    }
    if t.starts_with('"') {
        let tcs = chars(&t);
        let inner = if tcs.len() >= 2 && t.ends_with('"') {
            sub_chars(&t, 1, tcs.len() - 1)
        } else {
            sub_chars(&t, 1, tcs.len())
        };
        return strip_ws(&super::yaml::unescape_double_quoted(&inner));
    }
    if t.starts_with('\'') {
        let tcs = chars(&t);
        let inner = if tcs.len() >= 2 && t.ends_with('\'') {
            sub_chars(&t, 1, tcs.len() - 1)
        } else {
            sub_chars(&t, 1, tcs.len())
        };
        return strip_ws(&inner.replace("''", "'"));
    }
    strip_ws(&strip_chars(&t, &['"', '\'']))
}

pub fn truncate_at_flow_delimiter(s: &str) -> String {
    let cs = chars(s);
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut depth = 0i32;
    let mut i = 0;
    let n = cs.len();
    while i < n {
        let ch = cs[i];
        if in_quote == Some('"') {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if in_quote == Some('\'') {
            if ch == '\'' {
                if i + 1 < n && cs[i + 1] == '\'' {
                    i += 2;
                    continue;
                }
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            in_quote = Some(ch);
        } else if ch == '[' || ch == '{' {
            depth += 1;
        } else if ch == ']' || ch == '}' {
            if depth == 0 {
                return strip_ws(&cs[..i].iter().collect::<String>());
            }
            depth -= 1;
        } else if ch == ',' && depth == 0 {
            return strip_ws(&cs[..i].iter().collect::<String>());
        }
        i += 1;
    }
    strip_ws(s)
}

pub fn dedent_ignoring_comments(text: &str) -> String {
    let stripped_leading = text.trim_start_matches(['\r', '\n']);
    if stripped_leading.is_empty() {
        return String::new();
    }
    if !starts_any(stripped_leading, &[" ", "\t", "#"]) {
        return stripped_leading.trim_end_matches(['\r', '\n']).to_string();
    }
    let trimmed = stripped_leading.trim_end_matches(['\r', '\n']);
    let lines = py_lines(trimmed);
    let mut min_indent: Option<usize> = None;
    for ln in &lines {
        let s = lstrip_sp_tab(ln);
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let ind = char_len(ln) - char_len(s);
        if ind == 0 {
            return lines.join("\n");
        }
        if min_indent.is_none() || ind < min_indent.unwrap_or(usize::MAX) {
            min_indent = Some(ind);
        }
    }
    let Some(min_ind) = min_indent else {
        return lines.join("\n");
    };
    if min_ind == 0 {
        return lines.join("\n");
    }
    let mut out_lines: Vec<String> = Vec::new();
    for ln in &lines {
        let s = lstrip_sp_tab(ln);
        if s.is_empty() {
            out_lines.push(String::new());
        } else if char_len(ln) - char_len(s) >= min_ind {
            out_lines.push(sub_chars(ln, min_ind, char_len(ln)));
        } else {
            out_lines.push(s.to_string());
        }
    }
    out_lines.join("\n")
}

/// `_extract_key_block_fallback`.
pub fn extract_key_block_fallback(
    fm_text: &str,
    key: &str,
    resolver_in: Option<&mut AnchorResolver>,
) -> Result<Vec<Value>, String> {
    let lines = py_lines(fm_text);
    let mut collected_values: Vec<Value> = Vec::new();
    let mut local_resolver = AnchorResolver::new(fm_text);
    let mut resolver_ref: Option<&mut AnchorResolver> = match resolver_in {
        Some(r) => Some(r),
        None => Some(&mut local_resolver),
    };

    for orig_i in 0..lines.len() {
        let mut i = orig_i;
        let mut line = lines[orig_i].clone();
        if line.starts_with('?') {
            let after_q: String = line.chars().skip(1).collect();
            let q_key = parse_key_token(
                &strip_node_properties(&strip_ws(&strip_inline_comment(&after_q))),
                false,
            )?;
            if q_key == key && i + 1 < lines.len() {
                let nxt_line = lstrip_ws(&lines[i + 1]).to_string();
                if nxt_line.starts_with(':') {
                    let tail: String = nxt_line.chars().skip(1).collect();
                    line = format!("{key}:{tail}");
                    i += 1;
                }
            }
        }

        let colon_idx = matches_top_level_key(&line, key);
        if colon_idx < 0 {
            continue;
        }
        let ci = colon_idx as usize;
        let cleaned_first = strip_inline_comment(&line);
        let after_colon_raw =
            strip_ws(&sub_chars(&cleaned_first, ci + 1, char_len(&cleaned_first)));
        let after_colon = strip_node_properties(&after_colon_raw);
        let normalized_first = if after_colon.is_empty() {
            format!("{key}:")
        } else {
            format!("{key}: {after_colon}")
        };
        let mut snippet_lines = vec![normalized_first];

        if after_colon.starts_with('*') {
            let rest: String = after_colon.chars().skip(1).collect();
            let first_tok = rest
                .split_whitespace()
                .next()
                .ok_or_else(|| "IndexError: list index out of range".to_string())?;
            let anchor_ref = strip_chars(first_tok, &[',', ']', '}']);
            if !anchor_ref.is_empty() {
                let resolver = resolver_ref
                    .as_deref_mut()
                    .ok_or_else(|| "RuntimeError: resolver missing".to_string())?;
                let mut resolved = resolver.resolve(
                    &anchor_ref,
                    if key != "<<" {
                        Some(key.to_string())
                    } else {
                        None
                    },
                )?;
                if resolved.is_empty() && key != "<<" {
                    resolved = resolver.resolve(&anchor_ref, None)?;
                }
                if !resolved.is_empty() {
                    collected_values.push(string_array(resolved));
                }
                continue;
            }
        }

        let mut j = i + 1;
        while j < lines.len() {
            let j_line = &lines[j];
            let j_strip = strip_ws(j_line);
            if j_strip.starts_with('#') {
                j += 1;
                continue;
            }
            if j_strip.is_empty() {
                if snippet_lines
                    .last()
                    .is_some_and(|s: &String| !strip_ws(s).is_empty())
                {
                    snippet_lines.push(String::new());
                }
                j += 1;
                continue;
            }
            if starts_any(j_line, &[" ", "\t"])
                || j_strip == "-"
                || j_strip.starts_with("- ")
                || j_strip.starts_with(']')
            {
                snippet_lines.push(j_line.clone());
                j += 1;
                continue;
            }
            let j_cleaned = strip_inline_comment(j_line);
            if !starts_any(j_line, &[" ", "\t", "-"])
                && super::yaml::find_top_level_colon(&j_cleaned) > 0
            {
                break;
            }
            if after_colon.starts_with('[')
                && let Ok(bal) = flow_bracket_balance(&snippet_lines.join(" "))
                && bal > 0
            {
                snippet_lines.push(j_line.clone());
                j += 1;
                continue;
            }
            break;
        }

        let isolated = snippet_lines.join("\n");
        if char_len(&isolated) <= MAX_FRONTMATTER_BYTES
            && !search_star_alias(&isolated)
            && !deep_bracket_search(&isolated)
        {
            // PyYAML's BaseLoader path is deliberately omitted: the Rust port
            // runs the stdlib parser and lets it decide the value.
            if !isolated.contains('&') {
                let parsed = parse_frontmatter_raw(&isolated, false, true)?;
                if let Some(map) = as_dict(&parsed)
                    && let Some(v) = map.get(key)
                    && !matches!(v, Value::Null)
                {
                    collected_values.push(v.clone());
                    continue;
                }
            }
        }

        if after_colon.starts_with('[') {
            let mut joined_parts = vec![after_colon.clone()];
            for sl in snippet_lines.iter().skip(1) {
                joined_parts.push(strip_ws(&strip_inline_comment(sl)));
            }
            let flow_joined = strip_ws(&joined_parts.join(" "));
            let fcs = chars(&flow_joined);
            let mut inner = sub_chars(&flow_joined, 1, fcs.len());
            if inner.ends_with(']') {
                let ics = chars(&inner);
                inner = sub_chars(&inner, 0, ics.len() - 1);
            }
            if inner.starts_with('[') && !inner.contains(',') {
                let cleaned_nested = clean_fallback_token(&inner);
                if !cleaned_nested.is_empty() {
                    collected_values.push(Value::Array(vec![Value::String(cleaned_nested)]));
                }
                continue;
            }
            let mut toks: Vec<String> = Vec::new();
            let mut seen_toks: HashSet<String> = HashSet::new();
            for tok in super::yaml::split_flow_items(&inner) {
                let t_strip = strip_node_properties(&tok);
                let sub_toks: Vec<String> = if t_strip.starts_with('[') && t_strip.ends_with(']') {
                    let tcs = chars(&t_strip);
                    super::yaml::split_flow_items(&sub_chars(&t_strip, 1, tcs.len() - 1))
                } else {
                    vec![tok]
                };
                for st_tok in sub_toks {
                    let ct = clean_fallback_token(&st_tok);
                    if !ct.is_empty() && seen_toks.insert(ct.clone()) {
                        toks.push(ct);
                        if seen_toks.len() >= 8192 {
                            break;
                        }
                    }
                }
                if seen_toks.len() >= 8192 {
                    break;
                }
            }
            if !toks.is_empty() {
                collected_values.push(string_array(toks));
                continue;
            }
        }

        if char_len(&isolated) <= MAX_FRONTMATTER_BYTES && !deep_bracket_search(&isolated) {
            let parsed = parse_frontmatter_raw(&isolated, false, true)?;
            if let Some(map) = as_dict(&parsed)
                && let Some(v) = map.get(key)
                && !matches!(v, Value::Null)
            {
                collected_values.push(v.clone());
                continue;
            }
        }

        let mut items: Vec<String> = Vec::new();
        let mut s_idx = 1;
        while s_idx < snippet_lines.len() {
            let sl = &snippet_lines[s_idx];
            let st = strip_ws(&strip_inline_comment(sl));
            if st.starts_with("- ") {
                let item_body = strip_ws(&st.chars().skip(2).collect::<String>());
                if super::util::is_block_scalar_header(&item_body) {
                    let item_indent = char_len(sl) - char_len(lstrip_sp_tab(sl));
                    let mut b_lines: Vec<String> = Vec::new();
                    s_idx += 1;
                    while s_idx < snippet_lines.len() {
                        let nxt_sl = &snippet_lines[s_idx];
                        let nxt_st = strip_ws(nxt_sl);
                        if nxt_st.is_empty() {
                            s_idx += 1;
                            continue;
                        }
                        let nxt_ind = char_len(nxt_sl) - char_len(lstrip_sp_tab(nxt_sl));
                        if nxt_ind <= item_indent || nxt_st.starts_with("- ") {
                            break;
                        }
                        b_lines.push(nxt_st);
                        s_idx += 1;
                    }
                    if !b_lines.is_empty() {
                        items.push(b_lines.join(" "));
                    }
                    continue;
                }
                let cleaned_item = clean_fallback_token(&item_body);
                if !cleaned_item.is_empty() {
                    items.push(cleaned_item);
                }
            }
            s_idx += 1;
        }
        if !items.is_empty() {
            collected_values.push(string_array(items));
            continue;
        }
        if !after_colon.is_empty() && !super::util::is_block_scalar_header(&after_colon) {
            let cleaned_after = clean_fallback_token(&after_colon);
            if !cleaned_after.is_empty() {
                collected_values.push(Value::String(cleaned_after));
            }
        }
    }
    Ok(collected_values)
}

struct CollectState {
    results: Vec<String>,
    seen_results: HashSet<String>,
    seen_alias_tokens: HashSet<String>,
    unique_budget: usize,
    step_budget: usize,
}

fn collect_value(
    root_val: Value,
    state: &mut CollectState,
    resolver: &mut AnchorResolver,
) -> Result<(), String> {
    let ignored_tokens = ["null", "~", "None", "[", "]", "-"];
    let mut stack: Vec<Value> = vec![root_val];
    while !stack.is_empty() && state.unique_budget > 0 && state.step_budget > 0 {
        let val = match stack.pop() {
            Some(v) => v,
            None => break,
        };
        if matches!(val, Value::Null) {
            continue;
        }
        state.step_budget -= 1;
        if let Value::Bool(b) = &val {
            let s_bool = if *b { "true" } else { "false" };
            if state.seen_results.insert(s_bool.to_string()) {
                state.results.push(s_bool.to_string());
                state.unique_budget -= 1;
            }
            continue;
        }
        if let Value::Array(items) = &val {
            let take_len = items.len().min(16384);
            for item in items[..take_len].iter().rev() {
                stack.push(item.clone());
            }
            continue;
        }
        if is_dict(&val) {
            if let Some(map) = as_dict(&val) {
                let vals: Vec<Value> = map.values().take(16384).cloned().collect();
                for dv in vals.into_iter().rev() {
                    stack.push(dv);
                }
            }
            continue;
        }
        let v = strip_ws(&value_str(&val));
        if v.is_empty() || ignored_tokens.contains(&v.as_str()) {
            continue;
        }
        if let Some(ref_name) = parse_alias_token(&v) {
            if state.seen_alias_tokens.contains(&ref_name) {
                continue;
            }
            state.seen_alias_tokens.insert(ref_name.clone());
            let resolved = resolver.resolve(&ref_name, None)?;
            if !resolved.is_empty() {
                for r_item in resolved.iter().rev() {
                    stack.push(Value::String(r_item.clone()));
                }
            }
            continue;
        }
        if state.seen_results.insert(v.clone()) {
            state.results.push(v);
            state.unique_budget -= 1;
        }
    }
    Ok(())
}

/// `extract_string_list`.
pub fn extract_string_list(
    fm_text: &str,
    key: &str,
    _use_pyyaml: bool,
) -> Result<Vec<String>, String> {
    let mut cleaned_fm = fm_text.trim_start_matches('\u{feff}').to_string();
    let lstripped = lstrip_ws(&cleaned_fm).to_string();
    if lstripped.starts_with("---") {
        let (_raw, fm_opt, _body) = split_frontmatter_raw(&lstripped);
        if let Some(fm) = fm_opt {
            cleaned_fm = fm;
        } else {
            let parts: Vec<&str> = lstripped.splitn(3, "---").collect();
            if parts.len() >= 2 {
                cleaned_fm = parts[1].to_string();
            }
        }
    }
    let stripped_fm = dedent_ignoring_comments(&cleaned_fm);
    let mut state = CollectState {
        results: Vec::new(),
        seen_results: HashSet::new(),
        seen_alias_tokens: HashSet::new(),
        unique_budget: 8192,
        step_budget: 65536,
    };
    let mut resolver = AnchorResolver::new(&stripped_fm);

    if stripped_fm.starts_with('{') {
        if let Ok(j_data) = serde_json::from_str::<Value>(&stripped_fm) {
            if let Some(map) = as_dict(&j_data)
                && let Some(v) = map.get(key)
            {
                collect_value(v.clone(), &mut state, &mut resolver)?;
            }
        } else if char_len(&stripped_fm) <= 256 * 1024
            && !deep_bracket_search(&stripped_fm)
            && let Ok(f_data) = super::yaml::stdlib_parse_yaml(&stripped_fm, false)
            && let Some(map) = as_dict(&f_data)
            && let Some(v) = map.get(key)
        {
            collect_value(v.clone(), &mut state, &mut resolver)?;
        }
    }

    if char_len(&stripped_fm) <= MAX_FRONTMATTER_BYTES {
        let data =
            parse_frontmatter_raw(&stripped_fm, false, true).unwrap_or(Value::Object(Map::new()));
        let raw_primary = if let Some(map) = as_dict(&data) {
            map.get(key).cloned().unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        collect_value(raw_primary, &mut state, &mut resolver)?;
    }

    let fallback_blocks = extract_key_block_fallback(&stripped_fm, key, Some(&mut resolver))?;
    for fb_val in fallback_blocks {
        collect_value(fb_val, &mut state, &mut resolver)?;
    }

    if key != "<<" && stripped_fm.contains("<<") {
        let lines = py_lines(&stripped_fm);
        for line in lines {
            let c_idx = matches_top_level_key(&line, "<<");
            if c_idx > 0 {
                let cleaned = strip_inline_comment(&line);
                let after_merge =
                    strip_ws(&sub_chars(&cleaned, c_idx as usize + 1, char_len(&cleaned)));
                for m_ref in find_star_refs(&after_merge) {
                    let merged = resolver.resolve(&m_ref, Some(key.to_string()))?;
                    for merged_item in merged {
                        collect_value(Value::String(merged_item), &mut state, &mut resolver)?;
                    }
                }
            }
        }
    }
    Ok(state.results)
}

/// `_parse_okf_version_tuple`.
pub fn parse_okf_version_tuple(version_val: &Option<Value>) -> Option<Vec<u64>> {
    let version_val = version_val.as_ref()?;
    let text = strip_ws(&value_str(version_val));
    let mut parts: Vec<u64> = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else if !cur.is_empty() {
            parts.push(cur.parse::<u64>().ok()?);
            cur.clear();
        }
    }
    if !cur.is_empty() {
        parts.push(cur.parse::<u64>().ok()?);
    }
    if parts.is_empty() { None } else { Some(parts) }
}

pub fn version_le_v02(declared: &Option<Vec<u64>>) -> bool {
    match declared {
        None => true,
        Some(v) => v.as_slice() <= [0u64, 2u64].as_slice(),
    }
}

/// Keep the `MAX_NESTING_DEPTH` constant used by the parser imported here.
pub fn _nesting_depth_constant() -> usize {
    MAX_NESTING_DEPTH
}
