//! Markdown masking and frontmatter helpers.
//!
//! Ports of `scripts/vault_graph.py` lines 225-416 (`_mask_inline_code_linear_chunk`,
//! `_count_bq_depth`, `_strip_bq_prefix`, `_mask_markdown_for_graph`) and
//! 446-464 (`extract_clean_body_and_excerpt`), plus `okf.split_frontmatter`
//! (`scripts/okf.py:221`), which `extract_clean_body_and_excerpt` calls.
//!
//! `split_frontmatter` is duplicated here from the not-yet-ported `okf`
//! module; when `okf` gets its own Rust port the copy should move into a
//! shared library crate.

use once_cell::sync::Lazy;
use regex::Regex;

use super::pytext::{
    byte_to_char, find_char, find_char_from, lstrip_chars, py_get_slice, py_slice_to, py_strip,
    py_tail, rfind_char, rstrip_chars, splitlines_keepends,
};

static FENCE_OPEN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"^[ \t]*(?:>[ \t]*)*(?:(?:[-*+]|\d+[.)])[ \t]+(?:\[[ xX]\][ \t]+)?)?(`{3,}|~{3,})(.*)$",
    )
    .unwrap()
});
static BACKTICK_RUN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"`+").unwrap());
static PARA_SEP_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?:\r?\n){2,}").unwrap());
static FRONTMATTER_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\A---[ \t]*(\r?\n)(?:([\s\S]*?)\r?\n)?---[ \t]*(\r?\n|\z)([\s\S]*)\z").unwrap()
});
static HEADING_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?m)^#+[ \t]+[^\n]*$").unwrap());
static WIKI_ALIAS_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\[\[([^\[\]\n|]{1,512})\\?\|([^\[\]\n]{1,512})\]\]").unwrap());
static WIKILINK_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\[\[([^\[\]\n]{1,512})\]\]").unwrap());
static MD_LINK_RE: Lazy<fancy_regex::Regex> = Lazy::new(|| {
    fancy_regex::Regex::new(r"(?<!!)\[([^\[\]\n]{1,512})\]\([^()\n]{1,512}\)").unwrap()
});
static MD_PUNCT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[*_`>|#-]").unwrap());
// Python's `\s` on `str` also matches U+001C..U+001F; Rust's does not.
static WS_RUN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\s\x1C-\x1F]+").unwrap());

const TRUNCATION_NOTE: &str = "\n\n*(Note truncated in preview...)*";

/// Port of `_mask_inline_code_linear_chunk` (line 225): replace inline code
/// spans (`...`, ``...``) in `chunk`, pairing each backtick run with the next
/// run of the same length.
pub fn mask_inline_code_linear_chunk(chunk: &str, replacement: &str) -> String {
    if !chunk.contains('`') {
        return chunk.to_string();
    }
    let map = byte_to_char(chunk);
    let runs: Vec<(usize, usize, usize)> = BACKTICK_RUN_RE
        .find_iter(chunk)
        .map(|m| {
            let s = map[m.start()];
            let e = map[m.end()];
            (s, e, e - s)
        })
        .collect();
    if runs.len() < 2 {
        return chunk.to_string();
    }

    let mut by_len: Vec<(usize, Vec<usize>)> = Vec::new();
    for (idx, (_, _, rlen)) in runs.iter().enumerate() {
        match by_len.iter_mut().find(|(l, _)| l == rlen) {
            Some((_, list)) => list.push(idx),
            None => by_len.push((*rlen, vec![idx])),
        }
    }
    let mut cursors = vec![0usize; by_len.len()];
    let chars: Vec<char> = chunk.chars().collect();

    let mut pieces: Vec<String> = Vec::new();
    let mut last_char_pos = 0usize;
    let mut i = 0usize;
    let n_runs = runs.len();
    while i < n_runs {
        let (s_i, _e_i, rlen) = runs[i];
        let Some(slot) = by_len.iter().position(|(l, _)| *l == rlen) else {
            i += 1;
            continue;
        };
        let idx_list = &by_len[slot].1;
        if idx_list.len() < 2 {
            i += 1;
            continue;
        }
        let mut cur = cursors[slot];
        while cur < idx_list.len() && idx_list[cur] <= i {
            cur += 1;
        }
        cursors[slot] = cur;
        if cur >= idx_list.len() {
            i += 1;
            continue;
        }
        let match_run_idx = idx_list[cur];
        cursors[slot] = cur + 1;
        let (_s_j, e_j, _) = runs[match_run_idx];
        pieces.push(chars[last_char_pos..s_i].iter().collect());
        pieces.push(replacement.to_string());
        last_char_pos = e_j;
        i = match_run_idx + 1;
    }

    if last_char_pos == 0 {
        return chunk.to_string();
    }
    pieces.push(chars[last_char_pos..].iter().collect());
    pieces.concat()
}

/// Port of `_count_bq_depth` (line 272).
pub fn count_bq_depth(line: &str) -> isize {
    let mut depth: isize = 0;
    for ch in line.chars() {
        if ch == '>' {
            depth += 1;
        } else if ch != ' ' && ch != '\t' {
            break;
        }
    }
    depth
}

/// Port of `_strip_bq_prefix` (line 282).
pub fn strip_bq_prefix(line: &str) -> &str {
    lstrip_chars(line, &[' ', '\t', '>'])
}

/// Port of `_mask_markdown_for_graph` (line 294): strip fenced code blocks
/// (``` / ~~~), HTML comments and inline code spans in linear time.
pub fn mask_markdown_for_graph(body: &str, replacement: &str) -> String {
    if !(body.contains("```")
        || body.contains("~~~")
        || body.contains("<!--")
        || body.contains('`'))
    {
        return body.to_string();
    }
    let mut last_comment_close = rfind_char(body, "-->");
    let lines = splitlines_keepends(body);
    let mut out_lines: Vec<String> = Vec::new();

    let mut in_fence = false;
    let mut fence_ch = '\0';
    let mut fence_len = 0usize;
    let mut fence_bq_depth: isize = 0;
    let mut in_comment = false;
    let mut line_offset: isize = 0;

    for raw_line in lines {
        let line_len = raw_line.chars().count() as isize;
        let line_no_nl = rstrip_chars(raw_line, &['\r', '\n']);
        let eol = &raw_line[line_no_nl.len()..];

        if in_fence {
            let line_bq = count_bq_depth(line_no_nl);
            if fence_bq_depth > 0 && line_bq < fence_bq_depth {
                in_fence = false;
            } else {
                let inner = if fence_bq_depth > 0 {
                    strip_bq_prefix(line_no_nl)
                } else {
                    lstrip_chars(line_no_nl, &[' ', '\t'])
                };
                if inner.starts_with(&fence_ch.to_string().repeat(fence_len)) {
                    let mut run_len: isize = 1;
                    for ch in inner.chars().skip(1) {
                        if ch == fence_ch {
                            run_len += 1;
                        } else if ch == ' ' || ch == '\t' {
                            break;
                        } else {
                            run_len = -1;
                            break;
                        }
                    }
                    if run_len >= fence_len as isize
                        && py_strip(py_tail(inner, run_len as usize)).is_empty()
                    {
                        in_fence = false;
                        out_lines.push(eol.to_string());
                        line_offset += line_len;
                        continue;
                    }
                }
                if in_fence {
                    out_lines.push(eol.to_string());
                    line_offset += line_len;
                    continue;
                }
            }
        }

        let remainder: String;
        if in_comment {
            let end_idx = find_char(line_no_nl, "-->");
            if end_idx < 0 {
                out_lines.push(eol.to_string());
                line_offset += line_len;
                continue;
            }
            in_comment = false;
            remainder = format!(
                "{}{}",
                replacement,
                py_tail(line_no_nl, (end_idx + 3) as usize)
            );
        } else {
            let m_fence = if line_no_nl.contains("```") || line_no_nl.contains("~~~") {
                FENCE_OPEN_RE.captures(line_no_nl)
            } else {
                None
            };
            if let Some(caps) = m_fence {
                let marker = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                let info = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                if !(marker.starts_with('`') && info.contains('`')) {
                    in_fence = true;
                    fence_ch = marker.chars().next().unwrap_or('\0');
                    fence_len = marker.chars().count();
                    fence_bq_depth = count_bq_depth(line_no_nl);
                    out_lines.push(eol.to_string());
                    line_offset += line_len;
                    continue;
                }
            }
            remainder = line_no_nl.to_string();
        }

        if remainder.contains("<!--") && last_comment_close >= 0 {
            // Mask single-line inline code spans before scanning for comment openers.
            let scan_line = if remainder.contains('`') {
                mask_inline_code_linear_chunk(&remainder, replacement)
            } else {
                remainder.clone()
            };
            let mut pieces: Vec<String> = Vec::new();
            let mut pos: usize = 0;
            let scan_len = scan_line.chars().count();
            while pos < scan_len {
                let start = find_char_from(&scan_line, "<!--", pos);
                if start < 0 {
                    pieces.push(py_tail(&scan_line, pos).to_string());
                    break;
                }
                let start = start as usize;
                pieces.push(py_get_slice(&scan_line, Some(pos), Some(start)).to_string());
                let same_end = find_char_from(&scan_line, "-->", start + 4);
                if same_end >= 0 {
                    pieces.push(replacement.to_string());
                    pos = same_end as usize + 3;
                    continue;
                }
                if line_offset + line_no_nl.chars().count() as isize <= last_comment_close {
                    pieces.push(replacement.to_string());
                    in_comment = true;
                    break;
                }
                pieces.push(py_tail(&scan_line, start).to_string());
                last_comment_close = -1;
                break;
            }
            out_lines.push(format!("{}{}", pieces.concat(), eol));
        } else {
            out_lines.push(format!("{}{}", remainder, eol));
        }

        line_offset += line_len;
    }

    // Paragraph-level inline code masking (single-line and multi-line code spans).
    let masked_pass1 = out_lines.concat();
    if !masked_pass1.contains('`') {
        return masked_pass1;
    }
    let mut para_parts: Vec<String> = Vec::new();
    let mut last = 0usize;
    let mut index = 0usize;
    let push_part = |part: &str, index: usize, out: &mut Vec<String>| {
        let keep = index % 2 == 1 || !part.contains('`');
        out.push(if keep {
            part.to_string()
        } else {
            mask_inline_code_linear_chunk(part, replacement)
        });
    };
    for m in PARA_SEP_RE.find_iter(&masked_pass1) {
        push_part(&masked_pass1[last..m.start()], index, &mut para_parts);
        index += 1;
        push_part(m.as_str(), index, &mut para_parts);
        index += 1;
        last = m.end();
    }
    push_part(&masked_pass1[last..], index, &mut para_parts);
    para_parts.concat()
}

/// Port of `okf.split_frontmatter` (`scripts/okf.py:221`): split Markdown
/// content into `(raw_frontmatter_with_fences, yaml_text, body)`.
///
/// Without a valid closed frontmatter block at the start of the document it
/// returns `("", None, content)`.
pub fn split_frontmatter(content: &str) -> (String, Option<String>, String) {
    let bom = if content.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let text = &content[bom.len()..];
    if !text.starts_with("---") {
        return (String::new(), None, content.to_string());
    }
    let Some(caps) = FRONTMATTER_RE.captures(text) else {
        return (String::new(), None, content.to_string());
    };
    let yaml_text = caps
        .get(2)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();
    let body_start = caps.get(4).map(|m| m.start()).unwrap_or(text.len());
    let fm_prefix = format!("{}{}", bom, &text[..body_start]);
    (fm_prefix, Some(yaml_text), text[body_start..].to_string())
}

/// Port of `extract_clean_body_and_excerpt` (line 446): strip YAML
/// frontmatter and extract a clean Markdown body and a plain-text excerpt.
pub fn extract_clean_body_and_excerpt(content: &str, max_body_chars: i64) -> (String, String) {
    let (_fm_prefix, yaml_text, split_body) = split_frontmatter(content);
    let body: String = if yaml_text.is_some() {
        py_strip(&split_body).to_string()
    } else {
        content.to_string()
    };

    let mut clipped_body = py_slice_to(&body, max_body_chars).to_string();
    if (body.chars().count() as i128) > max_body_chars as i128 {
        clipped_body.push_str(TRUNCATION_NOTE);
    }

    // Build plain-text excerpt in strictly linear O(N) time on a bounded slice.
    let plain = mask_markdown_for_graph(py_slice_to(&body, 24000), " ").replace('\0', " ");
    let plain = HEADING_RE.replace_all(&plain, "").to_string();
    let plain = WIKI_ALIAS_RE.replace_all(&plain, "$2").to_string();
    let plain = WIKILINK_RE.replace_all(&plain, "$1").to_string();
    let plain = MD_LINK_RE.replace_all(&plain, "$1").into_owned();
    let plain = MD_PUNCT_RE.replace_all(&plain, " ").to_string();
    let plain = WS_RUN_RE.replace_all(&plain, " ").to_string();
    let plain = py_strip(&plain).to_string();

    let mut excerpt = py_slice_to(&plain, 260).to_string();
    if plain.chars().count() > 260 {
        excerpt.push_str("...");
    }
    (clipped_body, excerpt)
}

/// Oracle-driven parity tests. `tests/vectors_text.json` is generated by
/// `gen_text_vectors.py` from the live Python module; every expected value
/// here is what `scripts/vault_graph.py` (and `okf.split_frontmatter`) returned.
#[cfg(test)]
mod oracle_tests {
    use super::*;

    const VECTORS: &str = include_str!("../../tests/vectors_text.json");

    fn vectors() -> serde_json::Value {
        serde_json::from_str(VECTORS).unwrap_or(serde_json::Value::Null)
    }

    fn body<'a>(v: &'a serde_json::Value, case: &serde_json::Value) -> &'a str {
        let index = case[0].as_u64().unwrap_or(0) as usize;
        v["bodies"]
            .as_array()
            .and_then(|b| b.get(index))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
    }

    /// Short window around the first differing code point, for readable failures.
    fn first_diff(a: &str, b: &str) -> String {
        let (ca, cb): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let at = ca
            .iter()
            .zip(cb.iter())
            .position(|(x, y)| x != y)
            .unwrap_or(ca.len().min(cb.len()));
        let show = |v: &[char]| {
            v[at.saturating_sub(12)..(at + 24).min(v.len())]
                .iter()
                .collect::<String>()
        };
        format!(
            "at char {at} (python len {}, rust len {})\n  python: {:?}\n  rust:   {:?}",
            ca.len(),
            cb.len(),
            show(&ca),
            show(&cb)
        )
    }

    #[test]
    fn mask_inline_code_linear_chunk_matches_python() {
        let v = vectors();
        let cases = v["mask_inline"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 1000, "vectors missing");
        for (n, case) in cases.iter().enumerate() {
            let got = mask_inline_code_linear_chunk(body(&v, case), "\u{0}");
            assert_eq!(
                got,
                case[1].as_str().unwrap_or(""),
                "mask_inline case {n}: {}",
                first_diff(case[1].as_str().unwrap_or(""), &got)
            );
        }
    }

    #[test]
    fn mask_markdown_for_graph_matches_python() {
        let v = vectors();
        let cases = v["mask_markdown"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 3000, "vectors missing");
        let mut changed = 0usize;
        for (n, case) in cases.iter().enumerate() {
            let src = body(&v, case);
            let repl = case[1].as_str().unwrap_or("");
            let want = case[2].as_str().unwrap_or("");
            let got = mask_markdown_for_graph(src, repl);
            assert_eq!(
                got,
                want,
                "mask_markdown case {n} (repl {repl:?}): {}",
                first_diff(want, &got)
            );
            if got != src {
                changed += 1;
            }
        }
        assert!(
            changed > 2000,
            "vectors must include bodies the mask actually changes"
        );
    }

    #[test]
    fn extract_clean_body_and_excerpt_matches_python() {
        let v = vectors();
        let cases = v["extract"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 5000, "vectors missing");
        for (n, case) in cases.iter().enumerate() {
            let max = case[1].as_i64().unwrap_or(0);
            let want = case[2].as_array().cloned().unwrap_or_default();
            let (got_body, got_excerpt) = extract_clean_body_and_excerpt(body(&v, case), max);
            assert_eq!(
                got_body,
                want[0].as_str().unwrap_or(""),
                "extract body case {n} (max {max}): {}",
                first_diff(want[0].as_str().unwrap_or(""), &got_body)
            );
            assert_eq!(
                got_excerpt,
                want[1].as_str().unwrap_or(""),
                "extract excerpt case {n} (max {max}): {}",
                first_diff(want[1].as_str().unwrap_or(""), &got_excerpt)
            );
        }
    }

    #[test]
    fn split_frontmatter_matches_okf() {
        let v = vectors();
        let cases = v["split_frontmatter"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(cases.len() > 1000, "vectors missing");
        let mut with_fm = 0usize;
        for (n, case) in cases.iter().enumerate() {
            let want = case[1].as_array().cloned().unwrap_or_default();
            let (got_prefix, got_yaml, got_body) = split_frontmatter(body(&v, case));
            assert_eq!(
                got_prefix,
                want[0].as_str().unwrap_or(""),
                "frontmatter prefix case {n}"
            );
            assert_eq!(
                got_yaml.as_deref(),
                want[1].as_str(),
                "frontmatter yaml case {n}"
            );
            assert_eq!(
                got_body,
                want[2].as_str().unwrap_or(""),
                "frontmatter body case {n}"
            );
            if got_yaml.is_some() {
                with_fm += 1;
            }
        }
        assert!(
            with_fm > 0,
            "vectors must include documents with frontmatter"
        );
    }
}
