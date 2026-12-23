//! Markdown scans and footnote handling.

use super::util::{atx_heading, chars, fence_line, py_lines};
use kc_vault_shared::pytext::is_py_space;

fn splitlines_keepends(text: &str) -> Vec<String> {
    let cs = chars(text);
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let take = if c == '\r' {
            if i + 1 < cs.len() && cs[i + 1] == '\n' {
                2
            } else {
                1
            }
        } else if matches!(
            c,
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            1
        } else {
            0
        };
        if take > 0 {
            out.push(cs[start..i + take].iter().collect());
            i += take;
            start = i;
        } else {
            i += 1;
        }
    }
    if start < cs.len() {
        out.push(cs[start..].iter().collect());
    }
    out
}

/// `_strip_html_comments_linear`.
pub fn strip_html_comments_linear(text: &str) -> String {
    if !text.contains("<!--") {
        return text.to_string();
    }
    let mut out = Vec::new();
    let mut pos = 0;
    let n = text.len();
    while pos < n {
        let rest = &text[pos..];
        let Some(rel) = rest.find("<!--") else {
            out.push(text[pos..].to_string());
            break;
        };
        let start = pos + rel;
        out.push(text[pos..start].to_string());
        let after = start + 4;
        let Some(end_rel) = text[after..].find("-->") else {
            out.push(text[start..].to_string());
            break;
        };
        pos = after + end_rel + 3;
    }
    out.concat()
}

/// `_strip_fenced_code_linear`.
pub fn strip_fenced_code_linear(text: &str) -> String {
    if !text.contains("```") && !text.contains("~~~") {
        return text.to_string();
    }
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut fence_ch = '\0';
    let mut fence_len = 0usize;
    for line in splitlines_keepends(text) {
        let stripped = line.trim_end_matches(['\r', '\n']);
        let m = fence_line(stripped);
        if !in_fence {
            if let Some((marker, info)) = m {
                let first = marker.chars().next().unwrap_or('\0');
                if first == '`' && info.contains('`') {
                    out.push(line);
                    continue;
                }
                in_fence = true;
                fence_ch = first;
                fence_len = marker.chars().count();
                continue;
            }
            out.push(line);
        } else if let Some((marker, tail)) = m {
            let first = marker.chars().next().unwrap_or('\0');
            let tail_stripped = tail.trim_matches(|c: char| c == ' ' || c == '\t');
            if first == fence_ch && marker.chars().count() >= fence_len && tail_stripped.is_empty()
            {
                in_fence = false;
                fence_ch = '\0';
                fence_len = 0;
            }
        }
    }
    out.concat()
}

/// `_strip_inline_code_linear`.
pub fn strip_inline_code_linear(text: &str) -> String {
    if !text.contains('`') {
        return text.to_string();
    }
    let mut out_lines = Vec::new();
    for line in splitlines_keepends(text) {
        if !line.contains('`') {
            out_lines.push(line);
            continue;
        }
        let cs = chars(&line);
        let runs = super::util::backtick_runs(&line);
        if runs.len() < 2 {
            out_lines.push(line);
            continue;
        }
        let mut by_len: std::collections::HashMap<usize, Vec<usize>> =
            std::collections::HashMap::new();
        for (idx, &(_s, _e, rlen)) in runs.iter().enumerate() {
            by_len.entry(rlen).or_default().push(idx);
        }
        let mut cursors: std::collections::HashMap<usize, usize> =
            by_len.keys().map(|k| (*k, 0usize)).collect();
        let mut pieces: Vec<String> = Vec::new();
        let mut last_char_pos = 0usize;
        let mut i = 0usize;
        let n_runs = runs.len();
        while i < n_runs {
            let (s_i, _e_i, rlen) = runs[i];
            let idx_list = match by_len.get(&rlen) {
                Some(v) => v,
                None => {
                    i += 1;
                    continue;
                }
            };
            if idx_list.len() < 2 {
                i += 1;
                continue;
            }
            let cursor = cursors.entry(rlen).or_insert(0);
            while *cursor < idx_list.len() && idx_list[*cursor] <= i {
                *cursor += 1;
            }
            if *cursor >= idx_list.len() {
                i += 1;
                continue;
            }
            let match_run_idx = idx_list[*cursor];
            *cursor += 1;
            let (_s_j, e_j, _) = runs[match_run_idx];
            pieces.push(cs[last_char_pos..s_i].iter().collect());
            last_char_pos = e_j;
            i = match_run_idx + 1;
        }
        if last_char_pos == 0 {
            out_lines.push(line);
        } else {
            pieces.push(cs[last_char_pos..].iter().collect());
            out_lines.push(pieces.concat());
        }
    }
    out_lines.concat()
}

/// `_strip_code_and_comments_from_body`.
pub fn strip_code_and_comments_from_body(body: &str) -> String {
    let cleaned = strip_html_comments_linear(body);
    let cleaned = strip_fenced_code_linear(&cleaned);
    strip_inline_code_linear(&cleaned)
}

/// `_count_computation_fences`.
pub fn count_computation_fences(body: &str) -> usize {
    let mut level: Option<usize> = None;
    let mut count = 0usize;
    let mut fence_ch = '\0';
    let mut fence_len = 0usize;
    let mut in_fence = false;
    for line in py_lines(body) {
        let m_fence = fence_line(&line);
        if in_fence {
            if let Some((marker, tail)) = m_fence {
                let first = marker.chars().next().unwrap_or('\0');
                let tail_stripped = tail.trim_matches(|c: char| c == ' ' || c == '\t');
                if first == fence_ch
                    && marker.chars().count() >= fence_len
                    && tail_stripped.is_empty()
                {
                    in_fence = false;
                }
            }
            continue;
        }
        if let Some((marker, info)) = m_fence {
            let first = marker.chars().next().unwrap_or('\0');
            if !(first == '`' && info.contains('`')) {
                in_fence = true;
                fence_ch = first;
                fence_len = marker.chars().count();
                if level.is_some() {
                    count += 1;
                }
                continue;
            }
        }
        if let Some((depth, content)) = atx_heading(&line) {
            if let Some(lv) = level
                && depth <= lv
            {
                break;
            }
            if level.is_none()
                && content.trim_matches(is_py_space).to_lowercase().as_str() == "computation"
            {
                level = Some(depth);
            }
        }
    }
    count
}
