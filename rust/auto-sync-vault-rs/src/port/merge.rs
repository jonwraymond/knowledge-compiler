//! OKF Markdown union / three-way merges (`log.md`, `index.md`, notes).

use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use super::proc::{ProcResult, run_cmd};
use super::pytext::{is_py_space, py_lstrip, py_rstrip, py_splitlines, py_strip};

fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

/// `\d{4}-\d{2}-\d{2}` at `pos` (ASCII digits), returning the end offset.
fn date_at(s: &str, pos: usize) -> Option<usize> {
    let b = s.as_bytes();
    if pos + 10 > b.len() {
        return None;
    }
    for (i, off) in (0..10).enumerate() {
        let ch = b[pos + off];
        let ok = match i {
            4 | 7 => ch == b'-',
            _ => is_digit(ch),
        };
        if !ok {
            return None;
        }
    }
    Some(pos + 10)
}

/// `FRONTMATTER_RE.match(text)`: `\A(---\r?\n.*?\r?\n---\r?\n?)(.*)\Z`.
pub fn split_frontmatter(text: &str) -> Option<(String, String)> {
    if !text.starts_with("---") {
        return None;
    }
    let mut i = 3;
    if text[i..].starts_with('\r') {
        i += 1;
    }
    if !text[i..].starts_with('\n') {
        return None;
    }
    i += 1;
    let search = i;
    let rel = text[search..].find("\n---")?;
    let mut end = search + rel + 4;
    if text[end..].starts_with('\r') {
        end += 1;
    }
    if text[end..].starts_with('\n') {
        end += 1;
    }
    Some((text[..end].to_string(), text[end..].to_string()))
}

/// One `UPDATED_LINE_RE` match inside frontmatter.
pub struct UpdatedMatch {
    pub start: usize,
    pub end: usize,
    pub group1: String,
    pub date: String,
    pub group3: String,
}

/// `UPDATED_LINE_RE.search(fm)`: `^(updated:\s*['"]?)(\d{4}-\d{2}-\d{2})(['"]?\s*)$`.
fn find_updated(fm: &str) -> Option<UpdatedMatch> {
    let mut offsets = vec![0usize];
    for (i, b) in fm.bytes().enumerate() {
        if b == b'\n' {
            offsets.push(i + 1);
        }
    }
    for line_start in offsets {
        let mut matched: Option<UpdatedMatch> = None;
        let rest = &fm[line_start..];
        if rest.starts_with("updated:") {
            let mut i = line_start + 8;
            while let Some(c) = fm[i..].chars().next() {
                if is_py_space(c) {
                    i += c.len_utf8();
                } else {
                    break;
                }
            }
            if fm[i..].starts_with('\'') || fm[i..].starts_with('"') {
                let c = fm[i..].chars().next().unwrap_or('\0');
                i += c.len_utf8();
            }
            let date_start = i;
            if let Some(date_end) = date_at(fm, i) {
                let date = fm[i..date_end].to_string();
                let mut j = date_end;
                if fm[j..].starts_with('\'') || fm[j..].starts_with('"') {
                    let c = fm[j..].chars().next().unwrap_or('\0');
                    j += c.len_utf8();
                }
                // Greedy `\s*$`: keep the furthest whitespace position that is a line end.
                let mut best: Option<usize> = None;
                if j == fm.len() || fm[j..].starts_with('\n') {
                    best = Some(j);
                }
                let mut k = j;
                while let Some(c) = fm[k..].chars().next() {
                    if !is_py_space(c) {
                        break;
                    }
                    k += c.len_utf8();
                    if k == fm.len() || fm[k..].starts_with('\n') {
                        best = Some(k);
                    }
                }
                if let Some(end) = best {
                    matched = Some(UpdatedMatch {
                        start: line_start,
                        end,
                        group1: fm[line_start..date_start].to_string(),
                        date,
                        group3: fm[date_end..end].to_string(),
                    });
                }
            }
        }
        if let Some(m) = matched {
            return Some(m);
        }
    }
    None
}

pub fn extract_updated_date(text: &str) -> String {
    let Some((fm, _)) = split_frontmatter(text) else {
        return String::new();
    };
    match find_updated(&fm) {
        Some(m) => m.date,
        None => String::new(),
    }
}

pub fn normalize_updated_frontmatter(text: &str, target_date: &str) -> String {
    if target_date.is_empty() {
        return text.to_string();
    }
    let Some((fm, body)) = split_frontmatter(text) else {
        return text.to_string();
    };
    match find_updated(&fm) {
        Some(m) => {
            let mut out = String::new();
            out.push_str(&fm[..m.start]);
            out.push_str(&m.group1);
            out.push_str(target_date);
            out.push_str(&m.group3);
            out.push_str(&fm[m.end..]);
            out.push_str(&body);
            out
        }
        None => text.to_string(),
    }
}

/// Split before every line start matching `pred` (Python's lookahead split).
fn split_at_line_starts(body: &str, pred: impl Fn(&str) -> bool) -> Vec<String> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let b = body.as_bytes();
    while i < b.len() {
        if (i == 0 || b[i - 1] == b'\n') && pred(&body[i..]) {
            parts.push(body[start..i].to_string());
            start = i;
        }
        i += body[i..].chars().next().map(char::len_utf8).unwrap_or(1);
    }
    parts.push(body[start..].to_string());
    parts
}

/// `LOG_HEADING_SPLIT_RE.split(body)`: split before each `## [YYYY-MM-DD]` or
/// `## YYYY-MM-DD` date heading (line start).
fn split_log_headings(body: &str) -> Vec<String> {
    split_at_line_starts(body, is_log_heading_start)
}

fn is_log_heading_start(s: &str) -> bool {
    if !s.starts_with("## ") {
        return false;
    }
    let rest = &s[3..];
    if rest.starts_with('[') {
        if let Some(end) = date_at(rest, 1) {
            return rest[end..].starts_with(']');
        }
        return false;
    }
    match date_at(rest, 0) {
        Some(end) => rest[end..].chars().next().is_none_or(is_py_space),
        None => false,
    }
}

/// `_PLAIN_V03_LOG_HEADING_RE.match(heading)`: `^## (\d{4}-\d{2}-\d{2})\s*$`.
fn plain_v03_date(heading: &str) -> Option<String> {
    if !heading.starts_with("## ") {
        return None;
    }
    let rest = &heading[3..];
    let end = date_at(rest, 0)?;
    if rest[end..].chars().all(is_py_space) {
        Some(rest[..end].to_string())
    } else {
        None
    }
}

/// `LOG_DATE_RE.match(heading)`: `^## (?:\[(YYYY-MM-DD)\]|(YYYY-MM-DD)(?=\s|$))`.
fn log_date_key(heading: &str) -> Option<String> {
    if !heading.starts_with("## ") {
        return None;
    }
    let rest = &heading[3..];
    if let Some(after_bracket) = rest.strip_prefix('[') {
        let end = date_at(after_bracket, 0)?;
        if after_bracket[end..].starts_with(']') {
            return Some(after_bracket[..end].to_string());
        }
        return None;
    }
    let end = date_at(rest, 0)?;
    let next = rest[end..].chars().next();
    match next {
        None => Some(rest[..end].to_string()),
        Some(c) if is_py_space(c) => Some(rest[..end].to_string()),
        Some(_) => None,
    }
}

/// `SECTION_SPLIT_RE.split(body)`: split before each line starting `## `.
fn split_sections(body: &str) -> Vec<String> {
    split_at_line_starts(body, |s| s.starts_with("## "))
}

/// `WIKILINK_TARGET_RE.search(stripped)` for `\[\[([^\]|#]+)`.
fn wikilink_target(stripped: &str) -> Option<String> {
    let mut from = 0usize;
    while let Some(rel) = stripped[from..].find("[[") {
        let start = from + rel + 2;
        let mut end = start;
        for c in stripped[start..].chars() {
            if c == ']' || c == '|' || c == '#' {
                break;
            }
            end += c.len_utf8();
        }
        if end > start {
            return Some(stripped[start..end].to_string());
        }
        from = start;
    }
    None
}

/// `_bullet_identity(line)`.
fn bullet_identity(line: &str) -> String {
    let stripped = py_strip(line);
    if let Some(target) = wikilink_target(stripped) {
        let mut target = py_strip(&target).to_lowercase();
        if target.ends_with(".md") {
            target.truncate(target.len() - 3);
        }
        let tail = target.rsplit('/').next().unwrap_or("");
        return format!("wl:{tail}");
    }
    format!("raw:{}", stripped.to_lowercase())
}

fn lstrip_crlf(s: &str) -> &str {
    s.trim_start_matches(['\r', '\n'])
}

/// `merge_log_markdown(remote_text, local_text)`.
pub fn merge_log_markdown(remote_text: &str, local_text: &str) -> String {
    let max_date = std::cmp::max(
        extract_updated_date(remote_text),
        extract_updated_date(local_text),
    );
    let base_doc = normalize_updated_frontmatter(remote_text, &max_date);

    let (frontmatter, remote_body) = match split_frontmatter(&base_doc) {
        Some((fm, body)) => (fm, body),
        None => (String::new(), base_doc.clone()),
    };
    let local_body = match split_frontmatter(local_text) {
        Some((_, body)) => body,
        None => local_text.to_string(),
    };

    let remote_parts = split_log_headings(&remote_body);
    let local_parts = split_log_headings(&local_body);

    let mut preamble = remote_parts.first().cloned().unwrap_or_default();
    if py_strip(&preamble).is_empty()
        && let Some(first) = local_parts.first()
    {
        preamble = first.clone();
    }

    let mut entries: Vec<(String, i32, String)> = Vec::new();
    let mut seen_signatures: Vec<String> = Vec::new();
    let mut v03_blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut v03_seen: Vec<(String, Vec<String>)> = Vec::new();

    for (source_priority, blocks) in [(1i32, &local_parts), (0i32, &remote_parts)] {
        for raw_block in blocks.iter().skip(1) {
            let cleaned = py_strip(raw_block).to_string();
            if cleaned.is_empty() {
                continue;
            }
            let lines = py_splitlines(&cleaned);
            if lines.is_empty() {
                continue;
            }
            let heading = py_strip(&lines[0]).to_string();
            if let Some(date_key) = plain_v03_date(&heading) {
                let idx = match v03_blocks.iter().position(|(k, _)| *k == date_key) {
                    Some(i) => i,
                    None => {
                        v03_blocks.push((date_key.clone(), vec![format!("## {date_key}")]));
                        v03_seen.push((date_key.clone(), Vec::new()));
                        v03_blocks.len() - 1
                    }
                };
                for body_line in lines.iter().skip(1) {
                    let norm_line = py_strip(body_line).to_string();
                    if norm_line.is_empty() {
                        continue;
                    }
                    let seen = &mut v03_seen[idx].1;
                    if !seen.contains(&norm_line) {
                        seen.push(norm_line);
                        v03_blocks[idx].1.push(py_rstrip(body_line).to_string());
                    }
                }
                continue;
            }
            let sig_body = lines
                .iter()
                .take(3)
                .map(|l| py_strip(l))
                .collect::<Vec<_>>()
                .join("\n");
            if seen_signatures.contains(&sig_body) {
                continue;
            }
            seen_signatures.push(sig_body);
            let date_key = log_date_key(&heading).unwrap_or_else(|| "0000-00-00".to_string());
            entries.push((date_key, source_priority, cleaned));
        }
    }

    for (date_key, block_lines) in &v03_blocks {
        entries.push((date_key.clone(), 1, block_lines.join("\n")));
    }

    // Stable sort: newest date first; on the same date local (1) before remote (0).
    entries.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));

    let mut assembled_body = py_rstrip(&preamble).to_string();
    if !entries.is_empty() {
        assembled_body.push_str("\n\n");
        assembled_body.push_str(
            &entries
                .iter()
                .map(|e| e.2.clone())
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
        assembled_body.push('\n');
    } else {
        assembled_body.push('\n');
    }
    if frontmatter.is_empty() {
        assembled_body
    } else {
        format!("{}{}", frontmatter, lstrip_crlf(&assembled_body))
    }
}

/// `merge_index_markdown(remote_text, local_text)`.
pub fn merge_index_markdown(remote_text: &str, local_text: &str) -> String {
    let max_date = std::cmp::max(
        extract_updated_date(remote_text),
        extract_updated_date(local_text),
    );
    let remote_norm = normalize_updated_frontmatter(remote_text, &max_date);

    let (frontmatter, r_body) = match split_frontmatter(&remote_norm) {
        Some((fm, body)) => (fm, body),
        None => (String::new(), remote_norm.clone()),
    };
    let l_body = match split_frontmatter(local_text) {
        Some((_, body)) => body,
        None => local_text.to_string(),
    };

    let r_sections = split_sections(&r_body);
    let l_sections = split_sections(&l_body);

    let preamble = r_sections
        .first()
        .or_else(|| l_sections.first())
        .cloned()
        .unwrap_or_default();

    let mut global_seen: Vec<String> = Vec::new();
    for line in &py_splitlines(&r_body) {
        if py_lstrip(line).starts_with("- ") {
            global_seen.push(bullet_identity(line));
        }
    }

    let mut local_by_header: Vec<(String, Vec<String>)> = Vec::new();
    let mut local_section_order: Vec<(String, String)> = Vec::new();
    for sec in l_sections.iter().skip(1) {
        let sec_lines = py_splitlines(sec);
        if sec_lines.is_empty() {
            continue;
        }
        let hdr = py_strip(&sec_lines[0]).to_string();
        local_section_order.push((hdr.clone(), sec.clone()));
        let bullets: Vec<String> = sec_lines
            .iter()
            .skip(1)
            .filter(|ln| py_lstrip(ln).starts_with("- "))
            .cloned()
            .collect();
        match local_by_header.iter_mut().find(|(k, _)| *k == hdr) {
            Some((_, list)) => list.extend(bullets),
            None => local_by_header.push((hdr, bullets)),
        }
    }

    let mut merged_sections: Vec<String> = Vec::new();
    let mut seen_headers: Vec<String> = Vec::new();

    for sec in r_sections.iter().skip(1) {
        let sec_lines = py_splitlines(sec);
        if sec_lines.is_empty() {
            continue;
        }
        let hdr = py_strip(&sec_lines[0]).to_string();
        if !seen_headers.contains(&hdr) {
            seen_headers.push(hdr.clone());
        }
        let mut extra_bullets: Vec<String> = Vec::new();
        let candidates = local_by_header
            .iter()
            .find(|(k, _)| *k == hdr)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        for candidate in candidates {
            let ident = bullet_identity(&candidate);
            if !global_seen.contains(&ident) {
                global_seen.push(ident);
                extra_bullets.push(candidate);
            }
        }

        if extra_bullets.is_empty() {
            merged_sections.push(py_rstrip(sec).to_string());
        } else {
            let trimmed = py_splitlines(py_rstrip(sec));
            let mut insert_idx = trimmed.len();
            while insert_idx > 1 {
                let last = py_strip(&trimmed[insert_idx - 1]);
                if last.is_empty() || last == "---" {
                    insert_idx -= 1;
                } else {
                    break;
                }
            }
            let mut rebuilt: Vec<String> = Vec::new();
            rebuilt.extend(trimmed[..insert_idx].iter().cloned());
            rebuilt.extend(extra_bullets);
            rebuilt.extend(trimmed[insert_idx..].iter().cloned());
            merged_sections.push(py_rstrip(&rebuilt.join("\n")).to_string());
        }
    }

    for (hdr, raw_sec) in &local_section_order {
        if !seen_headers.contains(hdr) {
            seen_headers.push(hdr.clone());
            merged_sections.push(py_rstrip(raw_sec).to_string());
        }
    }

    let mut out_body = py_rstrip(&preamble).to_string();
    if !merged_sections.is_empty() {
        out_body.push_str("\n\n");
        out_body.push_str(&merged_sections.join("\n\n"));
        out_body.push('\n');
    } else {
        out_body.push('\n');
    }
    if frontmatter.is_empty() {
        out_body
    } else {
        format!("{}{}", frontmatter, lstrip_crlf(&out_body))
    }
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// `tempfile.mkdtemp(prefix)`: a new 0700 directory under `gettempdir()`.
fn mkdtemp(prefix: &str) -> std::io::Result<std::path::PathBuf> {
    let base = super::pypath::py_tempdir();
    for _ in 0..100 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = base.join(format!("{prefix}{:08x}", std::process::id() ^ seq as u32));
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "temp dir",
    ))
}

/// `merge_living_note_three_way(base_text, remote_text, local_text, repo_dir)`.
pub fn merge_living_note_three_way(
    base_text: &str,
    remote_text: &str,
    local_text: &str,
    repo_dir: &serde_json::Value,
) -> Result<Option<String>, String> {
    let max_date = [
        extract_updated_date(base_text),
        extract_updated_date(remote_text),
        extract_updated_date(local_text),
    ]
    .into_iter()
    .max()
    .unwrap_or_default();
    let b_norm = normalize_updated_frontmatter(base_text, &max_date);
    let r_norm = normalize_updated_frontmatter(remote_text, &max_date);
    let l_norm = normalize_updated_frontmatter(local_text, &max_date);

    let tmp = mkdtemp("kc_merge_").map_err(|e| {
        format!(
            "OSError: [Errno {}] {}: '{}'",
            e.raw_os_error().unwrap_or(0),
            e.kind(),
            super::pypath::py_tempdir().display()
        )
    })?;
    let f_local = tmp.join("local.md");
    let f_base = tmp.join("base.md");
    let f_remote = tmp.join("remote.md");
    let io_err = |e: std::io::Error, p: &Path| -> String {
        let errno = e.raw_os_error().unwrap_or(0);
        let text = match errno {
            2 => "No such file or directory",
            13 => "Permission denied",
            21 => "Is a directory",
            _ => "I/O error",
        };
        format!("OSError: [Errno {errno}] {text}: '{}'", p.to_string_lossy())
    };
    let result: Result<Option<String>, String> = (|| {
        std::fs::write(&f_local, &l_norm).map_err(|e| io_err(e, &f_local))?;
        std::fs::write(&f_base, &b_norm).map_err(|e| io_err(e, &f_base))?;
        std::fs::write(&f_remote, &r_norm).map_err(|e| io_err(e, &f_remote))?;
        let proc: ProcResult = run_cmd(
            vec![
                "git".to_string(),
                "merge-file".to_string(),
                "-p".to_string(),
                f_local.to_string_lossy().to_string(),
                f_base.to_string_lossy().to_string(),
                f_remote.to_string_lossy().to_string(),
            ],
            repo_dir.clone(),
            5,
            None,
        )?;
        if proc.returncode == 0 && !proc.stdout.contains("<<<<<<<") {
            return Ok(Some(proc.stdout));
        }
        Ok(None)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result
}
