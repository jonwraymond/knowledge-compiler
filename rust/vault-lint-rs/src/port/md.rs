//! Markdown code masking and Private-Use-Area sentinel handling, ported from
//! `scripts/vault_lint.py` (`_mask_markdown_code` and helpers).

use std::collections::{HashMap, HashSet};

use fancy_regex::Regex;

use super::util::{rx, splitlines_keepends, strip};

fn candidate_bases() -> Vec<u32> {
    let mut bases = vec![0xE000, 0xE200, 0xE400, 0xF0000];
    let mut b = 0xE600u32;
    while b < 0xF800 {
        bases.push(b);
        b += 0x40;
    }
    let mut b = 0xF2000u32;
    while b < 0xFE000 {
        bases.push(b);
        b += 0x40;
    }
    bases.push(0x10F000);
    bases
}

pub fn find_pua_sentinel_base(text: &str) -> (char, char, u32, bool) {
    if text.is_ascii() {
        return ('\u{e000}', '\u{e001}', 0xE010, true);
    }
    let mut used: HashSet<u32> = HashSet::new();
    for ch in text.chars() {
        let o = ch as u32;
        if (0xE000..=0x10FFFF).contains(&o) {
            used.insert(o);
        }
    }
    for base in candidate_bases() {
        let digit_base = base + 0x10;
        let mut slot: Vec<u32> = vec![base, base + 1];
        for d in digit_base..digit_base + 16 {
            slot.push(d);
        }
        if slot.iter().all(|o| !used.contains(o)) {
            let open = char::from_u32(base).unwrap_or('\u{e000}');
            let close = char::from_u32(base + 1).unwrap_or('\u{e001}');
            return (open, close, digit_base, true);
        }
    }
    ('\u{10f000}', '\u{10f001}', 0x10F010, false)
}

pub fn select_pua_sentinel_base(text: &str) -> (char, char, u32) {
    let (open, close, digit_base, _clean) = find_pua_sentinel_base(text);
    (open, close, digit_base)
}

#[derive(Clone)]
pub struct Masker {
    pub tokens: Vec<String>,
    pub open_ch: char,
    pub close_ch: char,
    pub digit_base: u32,
}

impl Masker {
    pub fn new(open_ch: char, close_ch: char, digit_base: u32) -> Self {
        Self {
            tokens: Vec::new(),
            open_ch,
            close_ch,
            digit_base,
        }
    }

    pub fn encode(&mut self, raw: &str) -> String {
        let idx = self.tokens.len();
        self.tokens.push(raw.to_string());
        let hex = format!("{idx:x}");
        let mut encoded = String::new();
        for ch in hex.chars() {
            let d = ch.to_digit(16).unwrap_or(0);
            if let Some(c) = char::from_u32(self.digit_base + d) {
                encoded.push(c);
            }
        }
        format!("{}{}{}", self.open_ch, encoded, self.close_ch)
    }

    pub fn restore(&self, updated: &str) -> String {
        if !updated.contains(self.open_ch) {
            return updated.to_string();
        }
        let digit_lo = char::from_u32(self.digit_base).unwrap_or('\u{e010}');
        let digit_hi = char::from_u32(self.digit_base + 15).unwrap_or('\u{e01f}');
        let pattern = format!(
            "{}([{}-{}]+){}",
            fancy_regex::escape(&self.open_ch.to_string()),
            fancy_regex::escape(&digit_lo.to_string()),
            fancy_regex::escape(&digit_hi.to_string()),
            fancy_regex::escape(&self.close_ch.to_string())
        );
        let ph_re = match rx(&pattern) {
            Ok(r) => r,
            Err(_) => return updated.to_string(),
        };
        let mut cache: HashMap<usize, String> = HashMap::new();
        let tokens = &self.tokens;
        let max_idx = tokens.len();
        expand_phs(updated, &ph_re, self, tokens, max_idx, &mut cache)
    }
}

fn expand_phs(
    text: &str,
    ph_re: &Regex,
    masker: &Masker,
    tokens: &[String],
    max_idx: usize,
    cache: &mut HashMap<usize, String>,
) -> String {
    let out = ph_re.replace_all(text, |caps: &fancy_regex::Captures<'_, str>| {
        let encoded = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        expand_one(encoded, max_idx, ph_re, masker, tokens, cache)
    });
    out.into_owned()
}

fn expand_one(
    encoded_idx: &str,
    max_idx: usize,
    ph_re: &Regex,
    masker: &Masker,
    tokens: &[String],
    cache: &mut HashMap<usize, String>,
) -> String {
    let wrap = || format!("{}{}{}", masker.open_ch, encoded_idx, masker.close_ch);
    let mut idx: usize = 0;
    for ch in encoded_idx.chars() {
        let o = ch as u32;
        if o < masker.digit_base || o > masker.digit_base + 15 {
            return wrap();
        }
        let d = (o - masker.digit_base) as usize;
        idx = match idx.checked_mul(16).and_then(|v| v.checked_add(d)) {
            Some(v) => v,
            None => return wrap(),
        };
    }
    if idx >= max_idx {
        return wrap();
    }
    if let Some(cached) = cache.get(&idx) {
        return cached.clone();
    }
    let mut raw = tokens[idx].clone();
    if raw.contains(masker.open_ch) && idx > 0 {
        raw = expand_phs(&raw, ph_re, masker, tokens, idx, cache);
    }
    cache.insert(idx, raw.clone());
    raw
}

pub fn mask_html_comments(text: &str, encode: &mut dyn FnMut(&str) -> String) -> String {
    if !text.contains("<!--") {
        return text.to_string();
    }
    let mut out = String::new();
    let mut pos = 0usize;
    while pos < text.len() {
        match text[pos..].find("<!--") {
            None => {
                out.push_str(&text[pos..]);
                break;
            }
            Some(rel_start) => {
                let start = pos + rel_start;
                match text[start + 4..].find("-->") {
                    None => {
                        out.push_str(&text[pos..]);
                        break;
                    }
                    Some(rel_end) => {
                        let end = start + 4 + rel_end;
                        out.push_str(&text[pos..start]);
                        out.push_str(&encode(&text[start..end + 3]));
                        pos = end + 3;
                    }
                }
            }
        }
    }
    out
}

fn split_blank_runs(text: &str) -> Vec<String> {
    // Python re.split(r"((?:\r?\n){2,})", text) — capturing split keeps the
    // delimiters as odd-index elements.
    let bytes = text.as_bytes();
    let mut delims: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let mut j = i;
        let mut count = 0usize;
        while j < bytes.len() {
            if bytes[j] == b'\n' {
                j += 1;
                count += 1;
            } else if bytes[j] == b'\r' && j + 1 < bytes.len() && bytes[j + 1] == b'\n' {
                j += 2;
                count += 1;
            } else {
                break;
            }
        }
        if count >= 2 {
            delims.push((i, j));
            i = j;
        } else {
            i += 1;
        }
    }
    let mut parts = Vec::new();
    let mut pos = 0usize;
    for (s, e) in delims {
        parts.push(text[pos..s].to_string());
        parts.push(text[s..e].to_string());
        pos = e;
    }
    parts.push(text[pos..].to_string());
    parts
}

pub fn mask_inline_code_spans(text: &str, encode: &mut dyn FnMut(&str) -> String) -> String {
    if !text.contains('`') {
        return text.to_string();
    }
    let parts_in = split_blank_runs(text);
    let mut parts_out: Vec<String> = Vec::new();
    for (chunk_idx, chunk) in parts_in.iter().enumerate() {
        if chunk_idx % 2 == 1 || chunk.is_empty() || !chunk.contains('`') {
            parts_out.push(chunk.clone());
            continue;
        }
        let cs: Vec<char> = chunk.chars().collect();
        let cn = cs.len();
        let mut runs: Vec<(usize, usize, usize)> = Vec::new();
        let mut by_len: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut i = 0usize;
        while i < cn {
            let pos = match cs[i..].iter().position(|c| *c == '`') {
                Some(p) => i + p,
                None => break,
            };
            let mut end = pos + 1;
            while end < cn && cs[end] == '`' {
                end += 1;
            }
            let rlen = end - pos;
            let run_idx = runs.len();
            runs.push((pos, end, rlen));
            by_len.entry(rlen).or_default().push(run_idx);
            i = end;
        }
        let mut next_ptr: HashMap<usize, usize> = HashMap::new();
        for rlen in by_len.keys() {
            next_ptr.insert(*rlen, 0);
        }
        let mut out = String::new();
        let mut cursor = 0usize;
        let mut r_idx = 0usize;
        let num_runs = runs.len();
        while r_idx < num_runs {
            let (r_start, _r_end, r_len) = runs[r_idx];
            if r_start < cursor {
                r_idx += 1;
                continue;
            }
            let indices = match by_len.get(&r_len) {
                Some(v) => v,
                None => break,
            };
            let mut ptr = *next_ptr.get(&r_len).unwrap_or(&0);
            while ptr < indices.len() && indices[ptr] <= r_idx {
                ptr += 1;
            }
            next_ptr.insert(r_len, ptr);
            if ptr < indices.len() {
                let close_run_idx = indices[ptr];
                let (_close_start, close_end, _) = runs[close_run_idx];
                next_ptr.insert(r_len, ptr + 1);
                if cursor < r_start {
                    let seg: String = cs[cursor..r_start].iter().collect();
                    out.push_str(&seg);
                }
                let raw: String = cs[r_start..close_end].iter().collect();
                out.push_str(&encode(&raw));
                cursor = close_end;
                r_idx = close_run_idx + 1;
            } else {
                r_idx += 1;
            }
        }
        if cursor < cn {
            let seg: String = cs[cursor..].iter().collect();
            out.push_str(&seg);
        }
        parts_out.push(out);
    }
    parts_out.concat()
}

pub fn line_indent_width(line: &str) -> usize {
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

fn expandtabs_len4(s: &str) -> usize {
    let mut col = 0usize;
    for ch in s.chars() {
        if ch == '\t' {
            col += 4 - (col % 4);
        } else {
            col += 1;
        }
    }
    col
}

pub fn mask_indented_code_blocks(
    text: &str,
    encode: &mut dyn FnMut(&str) -> String,
    fence_placeholders: &HashSet<String>,
) -> String {
    let lines = splitlines_keepends(text);
    let mut out: Vec<String> = Vec::new();
    let mut idx = 0usize;
    let mut can_start_indented = true;
    let mut list_code_threshold: Option<usize> = None;

    let list_re = rx("^([ \\t]*(?:[-*+]|\\d+[.)])[ \\t]+(?:\\[[ xX]\\][ \\t]+)?)").ok();
    let heading_re = rx("^[ \\t]{0,3}#{1,6}(?:[ \\t]|$)").ok();

    while idx < lines.len() {
        let line = lines[idx].clone();
        let stripped_no_nl = line.trim_end_matches(['\r', '\n']).to_string();
        let stripped = strip(&stripped_no_nl);
        let indent = line_indent_width(&stripped_no_nl);

        if stripped.is_empty() {
            out.push(line);
            can_start_indented = true;
            idx += 1;
            continue;
        }

        let list_match = list_re
            .as_ref()
            .and_then(|r| r.captures(&stripped_no_nl).ok().flatten());
        let list_prefix_len = list_match
            .as_ref()
            .and_then(|c| c.get(0))
            .map(|m| expandtabs_len4(m.as_str()));
        let is_list = list_prefix_len.is_some();
        if is_list && indent < list_code_threshold.unwrap_or(4) {
            list_code_threshold = Some(list_prefix_len.unwrap_or(0) + 4);
            can_start_indented = false;
            out.push(line);
            idx += 1;
            continue;
        }

        let min_code_indent = list_code_threshold.unwrap_or(4);
        if can_start_indented && indent >= min_code_indent && !is_list {
            let mut block_lines: Vec<String> = vec![line];
            idx += 1;
            while idx < lines.len() {
                let nxt = lines[idx].clone();
                let nxt_no_nl = nxt.trim_end_matches(['\r', '\n']).to_string();
                if strip(&nxt_no_nl).is_empty() || line_indent_width(&nxt_no_nl) >= min_code_indent
                {
                    block_lines.push(nxt);
                    idx += 1;
                } else {
                    break;
                }
            }
            let mut trailing_blanks: Vec<String> = Vec::new();
            while block_lines
                .last()
                .is_some_and(|l| strip(l.trim_end_matches(['\r', '\n'])).is_empty())
            {
                if let Some(b) = block_lines.pop() {
                    trailing_blanks.push(b);
                }
            }
            let raw_block = block_lines.concat();
            let last_nl = if raw_block.ends_with("\r\n") {
                "\r\n"
            } else if raw_block.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            let core_block = if last_nl.is_empty() {
                raw_block.clone()
            } else {
                raw_block[..raw_block.len() - last_nl.len()].to_string()
            };
            out.push(format!("{}{}", encode(&core_block), last_nl));
            for tb in trailing_blanks.iter().rev() {
                out.push(tb.clone());
            }
            can_start_indented = true;
            continue;
        }

        if indent == 0 && !is_list {
            list_code_threshold = None;
        }

        out.push(line);
        let is_fence_or_heading = heading_re
            .as_ref()
            .map(|r| r.is_match(&stripped_no_nl).unwrap_or(false))
            .unwrap_or(false)
            || fence_placeholders.contains(&stripped);
        can_start_indented = is_fence_or_heading;
        idx += 1;
    }
    out.concat()
}

fn close_fence_matches(inner: &str, fence_char: char, fence_len: usize) -> bool {
    let mut chars: Vec<char> = inner.chars().collect();
    while chars.first().is_some_and(|c| *c == ' ' || *c == '\t') {
        chars.remove(0);
    }
    let mut count = 0usize;
    while chars.first() == Some(&fence_char) {
        count += 1;
        chars.remove(0);
    }
    if count < fence_len {
        return false;
    }
    chars.iter().all(|c| *c == ' ' || *c == '\t')
}

pub fn mask_markdown_code(body: &str) -> (String, Masker, bool) {
    let (open_ch, close_ch, digit_base) = select_pua_sentinel_base(body);
    let mut masker = Masker::new(open_ch, close_ch, digit_base);
    let mut fence_placeholders: HashSet<String> = HashSet::new();
    let mut has_unclosed = false;

    let encoded = {
        let mut enc = |raw: &str| masker.encode(raw);
        mask_html_comments(body, &mut enc)
    };
    let lines = splitlines_keepends(&encoded);
    let mut out_lines: Vec<String> = Vec::new();
    let bq_re = rx("^((?:[ \\t]*>[ \\t]?)*)([\\s\\S]*)$").ok();
    let open_fence_re = rx("^([ \\t]*)(`{3,}|~{3,})([^\\r\\n]*)$").ok();
    let list_re = rx("^([ \\t]*(?:[-*+]|\\d+[.)])[ \\t]+(?:\\[[ xX]\\][ \\t]+)?)").ok();
    let mut i = 0usize;
    while i < lines.len() {
        let line = &lines[i];
        let line_no_nl = line.trim_end_matches(['\r', '\n']).to_string();
        let (bq_prefix, inner) = bq_re
            .as_ref()
            .and_then(|r| r.captures(&line_no_nl).ok().flatten())
            .map(|c| {
                (
                    c.get(1).map(|m| m.as_str().to_string()).unwrap_or_default(),
                    c.get(2)
                        .map(|m| m.as_str().to_string())
                        .unwrap_or(line_no_nl.clone()),
                )
            })
            .unwrap_or_else(|| (String::new(), line_no_nl.clone()));
        let bq_depth = bq_prefix.matches('>').count();

        let mut fence_parts: Option<(char, usize, String)> = None;
        if let Some(caps) = open_fence_re
            .as_ref()
            .and_then(|r| r.captures(&inner).ok().flatten())
        {
            let fence_seq = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let info = caps.get(3).map(|m| m.as_str()).unwrap_or("");
            fence_parts = Some((
                fence_seq.chars().next().unwrap_or('`'),
                fence_seq.chars().count(),
                info.to_string(),
            ));
        } else if let Some(caps) = list_re
            .as_ref()
            .and_then(|r| r.captures(&inner).ok().flatten())
        {
            let prefix_len = caps.get(0).map(|m| m.as_str().chars().count()).unwrap_or(0);
            let rest: String = inner.chars().skip(prefix_len).collect();
            if let Some(ocaps) = open_fence_re
                .as_ref()
                .and_then(|r| r.captures(&rest).ok().flatten())
            {
                let fence_seq = ocaps.get(2).map(|m| m.as_str()).unwrap_or("");
                let info = ocaps.get(3).map(|m| m.as_str()).unwrap_or("");
                fence_parts = Some((
                    fence_seq.chars().next().unwrap_or('`'),
                    fence_seq.chars().count(),
                    info.to_string(),
                ));
            }
        }

        if let Some((fence_char, fence_len, info)) = fence_parts {
            if fence_char == '`' && info.contains('`') {
                out_lines.push(line.clone());
                i += 1;
                continue;
            }
            let mut closed_idx: Option<usize> = None;
            for (j, j_line_ref) in lines.iter().enumerate().skip(i + 1) {
                let j_no_nl = j_line_ref.trim_end_matches(['\r', '\n']).to_string();
                let (j_bq, j_inner) = bq_re
                    .as_ref()
                    .and_then(|r| r.captures(&j_no_nl).ok().flatten())
                    .map(|c| {
                        (
                            c.get(1).map(|m| m.as_str().to_string()).unwrap_or_default(),
                            c.get(2)
                                .map(|m| m.as_str().to_string())
                                .unwrap_or(j_no_nl.clone()),
                        )
                    })
                    .unwrap_or_else(|| (String::new(), j_no_nl.clone()));
                if j_bq.matches('>').count() < bq_depth {
                    break;
                }
                if close_fence_matches(&j_inner, fence_char, fence_len) {
                    closed_idx = Some(j);
                    break;
                }
            }
            if closed_idx.is_none() {
                has_unclosed = true;
                let raw_block: String = lines[i..].concat();
                let last_nl = if raw_block.ends_with("\r\n") {
                    "\r\n"
                } else if raw_block.ends_with('\n') {
                    "\n"
                } else {
                    ""
                };
                let core_block = if last_nl.is_empty() {
                    raw_block.clone()
                } else {
                    raw_block[..raw_block.len() - last_nl.len()].to_string()
                };
                let ph = masker.encode(&core_block);
                fence_placeholders.insert(ph.clone());
                out_lines.push(format!("{}{}", ph, last_nl));
                break;
            }
            let closed = closed_idx.unwrap_or(i);
            let raw_block: String = lines[i..=closed].concat();
            let last_nl = if raw_block.ends_with("\r\n") {
                "\r\n"
            } else if raw_block.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            let core_block = if last_nl.is_empty() {
                raw_block.clone()
            } else {
                raw_block[..raw_block.len() - last_nl.len()].to_string()
            };
            let ph = masker.encode(&core_block);
            fence_placeholders.insert(ph.clone());
            out_lines.push(format!("{}{}", ph, last_nl));
            i = closed + 1;
            continue;
        }

        out_lines.push(line.clone());
        i += 1;
    }
    let joined = out_lines.concat();
    let inline_masked = mask_inline_code_spans(&joined, &mut |raw| masker.encode(raw));
    let masked = mask_indented_code_blocks(
        &inline_masked,
        &mut |raw| masker.encode(raw),
        &fence_placeholders,
    );
    (masked, masker, has_unclosed)
}
