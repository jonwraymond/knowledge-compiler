//! The Rust port of `scripts/wikiskill_eval.py`.
//!
//! This crate ports the deterministic offline Asymmetric Rollback Evaluator:
//! the isolation-violation scanner, the SKILL.md frontmatter/budget validator,
//! the required/forbidden pattern suite runner, the `difflib.unified_diff`
//! summary (a faithful SequenceMatcher port), the SHA-256 CAS
//! `wiki/skill-impact.md` ledger append, and `evaluate_skill_update`.
//!
//! `okf_rs::port` supplies `split_frontmatter` / `parse_frontmatter`,
//! `init_vault_rs::init_templates` supplies the `skill-impact.md` template,
//! and `fancy-regex` matches Python's `re` patterns. `main` stays in Python.
//! `src/lib.rs` maps `FileNotFoundError` (added after `rust-anything
//! refresh`); `rust/tools` (`kc-tools generated`) supplies the `Path` marker
//! additions to `src/pyconv.rs` and the Python shim.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use kc_vault_shared::pypath::{path_from_any, py_expanduser, py_resolve};
use kc_vault_shared::pystr::{py_str, py_truthy};
use kc_vault_shared::pytext::py_splitlines;

const WIKILINK_RE: &str =
    r"\[\[\s*(?:wiki|patterns|concepts|entities|synthesis|sources|raw)/[^\]\n]+\]\]";
const MDLINK_RE: &str =
    r"\]\(\s*(?:\.\./)*(?:wiki|patterns|concepts|entities|synthesis|sources|raw)/[^\)\n]+\)";

fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("re.error: {e}"))
}

fn os_err(path: &Path, e: &std::io::Error) -> String {
    let errno = e.raw_os_error().unwrap_or(0);
    let class = match errno {
        2 => "FileNotFoundError",
        13 | 1 => "PermissionError",
        17 => "FileExistsError",
        _ => "OSError",
    };
    let phrase = match errno {
        2 => "No such file or directory",
        13 => "Permission denied",
        17 => "File exists",
        21 => "Is a directory",
        20 => "Not a directory",
        _ => "Unknown error",
    };
    format!(
        "{}: [Errno {}] {}: '{}'",
        class,
        errno,
        phrase,
        path.to_string_lossy()
    )
}

fn is_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file())
        .unwrap_or(false)
}

fn is_dir(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false)
}

fn exists(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}

fn is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

fn path_name(path: &Path) -> String {
    kc_vault_shared::pypath::py_path_name(&path.to_string_lossy())
}

fn read_text_strict(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| os_err(path, &e))?;
    match String::from_utf8(bytes) {
        Ok(s) => Ok(s),
        Err(e) => {
            let utf8 = e.utf8_error();
            let upto = utf8.valid_up_to();
            let byte = e.as_bytes().get(upto).copied().unwrap_or(0);
            Err(format!(
                "UnicodeDecodeError: 'utf-8' codec can't decode byte 0x{:02x} in position {}: invalid start byte",
                byte, upto
            ))
        }
    }
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn utc_today() -> String {
    if let Ok(out) = std::process::Command::new("date")
        .args(["-u", "+%F"])
        .output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if text.len() == 10 {
            return text;
        }
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 }.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn path_from_value(value: &Value) -> Result<PathBuf, String> {
    path_from_any(value)
}

fn value_get<'a>(value: &'a Value, key: &str) -> &'a Value {
    value
        .as_object()
        .and_then(|o| o.get(key))
        .unwrap_or(&Value::Null)
}

fn string_list(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.iter().map(py_str).collect(),
        _ => Vec::new(),
    }
}

fn pattern_matches(text: &str, pattern: &str) -> bool {
    if pattern.is_empty() {
        return true;
    }
    if text.to_lowercase().contains(&pattern.to_lowercase()) {
        return true;
    }
    match rx(&format!("(?i)(?m){pattern}")) {
        Ok(re) => matches!(re.find(text), Ok(Some(_))),
        Err(_) => false,
    }
}

/// Port of `detect_isolation_violations` (`scripts/wikiskill_eval.py:100`).
pub fn detect_isolation_violations(skill_text: String) -> Result<Vec<String>, String> {
    let mut violations: Vec<String> = Vec::new();
    for pattern in [WIKILINK_RE, MDLINK_RE] {
        let re = rx(&format!("(?i){pattern}"))?;
        for found in re.find_iter(&skill_text) {
            let Ok(m) = found else { break };
            let snippet = m.as_str().trim().to_string();
            if !violations.contains(&snippet) {
                violations.push(snippet);
            }
        }
    }
    Ok(violations)
}

fn oktf_split(content: &str) -> Result<(String, Option<String>, String), String> {
    let value = okf_rs::port::split_frontmatter(content.to_string())?;
    let arr = value
        .get("$tuple")
        .and_then(Value::as_array)
        .ok_or_else(|| "ValueError: split_frontmatter returned no tuple".to_string())?;
    let raw = arr
        .first()
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let yaml = arr.get(1).and_then(Value::as_str).map(str::to_string);
    let body = arr.get(2).and_then(Value::as_str).unwrap_or("").to_string();
    Ok((raw, yaml, body))
}

fn validate_skill_frontmatter(skill_text: &str, max_bytes: i64) -> Result<Value, String> {
    let utf8_bytes = skill_text.len() as i64;
    let size_ok = utf8_bytes <= max_bytes;
    let (has_fm, yaml_block, _body) = oktf_split(skill_text)?;
    let mut errors: Vec<Value> = Vec::new();
    let mut name_val = String::new();
    let mut desc_val = String::new();
    if has_fm.is_empty() || yaml_block.is_none() {
        errors.push(json!("Missing YAML frontmatter block (`--- ... ---`)."));
    } else if let Some(yaml_text) = yaml_block {
        let parsed = okf_rs::port::parse_frontmatter(yaml_text, true, true)?;
        if !py_truthy(&parsed) {
            errors.push(json!("Invalid or unparseable YAML frontmatter."));
        } else {
            let name_raw = value_get(&parsed, "name");
            let desc_raw = value_get(&parsed, "description");
            match name_raw {
                Value::String(s) if !s.trim().is_empty() => name_val = s.trim().to_string(),
                _ => errors.push(json!("Frontmatter must include a non-empty `name` string.")),
            }
            match desc_raw {
                Value::String(s) if !s.trim().is_empty() => desc_val = s.trim().to_string(),
                _ => errors.push(json!(
                    "Frontmatter must include a non-empty `description` string."
                )),
            }
        }
    }
    if !size_ok {
        errors.push(json!(format!(
            "Candidate SKILL.md exceeds max byte budget ({utf8_bytes} > {max_bytes} bytes)."
        )));
    }
    let budget_errors = errors
        .iter()
        .filter(|e| !e.as_str().unwrap_or("").contains("budget"))
        .count();
    let mut out = Map::new();
    out.insert("valid_frontmatter".to_string(), json!(budget_errors == 0));
    out.insert("size_ok".to_string(), json!(size_ok));
    out.insert("utf8_bytes".to_string(), json!(utf8_bytes));
    out.insert("max_bytes".to_string(), json!(max_bytes));
    out.insert("skill_name".to_string(), json!(name_val));
    out.insert("description".to_string(), json!(desc_val));
    out.insert("errors".to_string(), Value::Array(errors));
    Ok(Value::Object(out))
}

fn evaluate_cases(skill_text: &str, cases: &[Value]) -> Result<Map<String, Value>, String> {
    let mut results = Map::new();
    for (idx, case) in cases.iter().enumerate() {
        let obj = case.as_object().ok_or_else(|| {
            format!("ValueError: Eval suite case at index {idx} must be a JSON object.")
        })?;
        let id_val = obj.get("id").unwrap_or(&Value::Null);
        let case_id = if py_truthy(id_val) {
            py_str(id_val)
        } else {
            format!("case-{}", idx + 1)
        };
        let req_raw = obj.get("required_patterns").unwrap_or(&Value::Null);
        let forb_raw = obj.get("forbidden_patterns").unwrap_or(&Value::Null);
        let req = if py_truthy(req_raw) {
            req_raw.clone()
        } else {
            Value::Array(Vec::new())
        };
        let forb = if py_truthy(forb_raw) {
            forb_raw.clone()
        } else {
            Value::Array(Vec::new())
        };
        let (Value::Array(req_items), Value::Array(forb_items)) = (&req, &forb) else {
            return Err(format!(
                "ValueError: Eval case '{case_id}' required_patterns and forbidden_patterns must be lists."
            ));
        };
        let missing: Vec<Value> = req_items
            .iter()
            .map(py_str)
            .filter(|p| !pattern_matches(skill_text, p))
            .map(Value::String)
            .collect();
        let forbidden_hits: Vec<Value> = forb_items
            .iter()
            .map(py_str)
            .filter(|p| pattern_matches(skill_text, p))
            .map(Value::String)
            .collect();
        let passed = missing.is_empty() && forbidden_hits.is_empty();
        let target_sig = obj.get("target_error_signature").unwrap_or(&Value::Null);
        let sig = if py_truthy(target_sig) {
            py_str(target_sig)
        } else {
            String::new()
        };
        let mut item = Map::new();
        item.insert("id".to_string(), json!(case_id));
        item.insert("passed".to_string(), json!(passed));
        item.insert("missing_required".to_string(), Value::Array(missing));
        item.insert("forbidden_hits".to_string(), Value::Array(forbidden_hits));
        item.insert("target_error_signature".to_string(), json!(sig));
        results.insert(case_id, Value::Object(item));
    }
    Ok(results)
}

struct SequenceMatcher {
    a: Vec<String>,
    b: Vec<String>,
    b2j: HashMap<String, Vec<usize>>,
}

type Opcode = (String, usize, usize, usize, usize);

impl SequenceMatcher {
    fn new(a: &[String], b: &[String]) -> Self {
        let mut b2j: HashMap<String, Vec<usize>> = HashMap::new();
        for (j, item) in b.iter().enumerate() {
            b2j.entry(item.clone()).or_default().push(j);
        }
        // autojunk (CPython default True): drop popular elements when n >= 200.
        let n = b.len();
        if n >= 200 {
            let ntest = n / 100 + 1;
            let popular: Vec<String> = b2j
                .iter()
                .filter(|(_, idxs)| idxs.len() > ntest)
                .map(|(k, _)| k.clone())
                .collect();
            for key in popular {
                b2j.remove(&key);
            }
        }
        SequenceMatcher {
            a: a.to_vec(),
            b: b.to_vec(),
            b2j,
        }
    }

    fn find_longest_match(
        &self,
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> (usize, usize, usize) {
        let mut besti = alo;
        let mut bestj = blo;
        let mut bestsize = 0usize;
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut newj2len: HashMap<usize, usize> = HashMap::new();
            if let Some(indices) = self.b2j.get(&self.a[i]) {
                for &j in indices {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len.get(&j.wrapping_sub(1)).copied().unwrap_or(0) + 1;
                    newj2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }
        while besti > alo && bestj > blo && self.a[besti - 1] == self.b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && self.a[besti + bestsize] == self.b[bestj + bestsize]
        {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    fn matching_blocks(&self) -> Vec<(usize, usize, usize)> {
        let la = self.a.len();
        let lb = self.b.len();
        let mut queue = vec![(0usize, la, 0usize, lb)];
        let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.find_longest_match(alo, ahi, blo, bhi);
            if k > 0 {
                blocks.push((i, j, k));
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        blocks.sort();
        blocks.push((la, lb, 0));
        blocks
    }

    fn opcodes(&self) -> Vec<Opcode> {
        let mut answer = Vec::new();
        let mut i = 0usize;
        let mut j = 0usize;
        for (ai, bj, size) in self.matching_blocks() {
            let mut tag = "";
            if i < ai && j < bj {
                tag = "replace";
            } else if i < ai {
                tag = "delete";
            } else if j < bj {
                tag = "insert";
            }
            if !tag.is_empty() {
                answer.push((tag.to_string(), i, ai, j, bj));
            }
            i = ai + size;
            j = bj + size;
            if size > 0 {
                answer.push(("equal".to_string(), ai, i, bj, j));
            }
        }
        answer
    }

    fn grouped_opcodes(&self, n: usize) -> Vec<Vec<Opcode>> {
        let mut codes = self.opcodes();
        if codes.is_empty() {
            codes.push(("equal".to_string(), 0, 1, 0, 1));
        }
        if let Some(first) = codes.first_mut()
            && first.0 == "equal"
        {
            let (i1, i2, j1, j2) = (first.1, first.2, first.3, first.4);
            *first = (
                "equal".to_string(),
                i1.max(i2.saturating_sub(n)),
                i2,
                j1.max(j2.saturating_sub(n)),
                j2,
            );
        }
        if let Some(last) = codes.last_mut()
            && last.0 == "equal"
        {
            let (i1, i2, j1, j2) = (last.1, last.2, last.3, last.4);
            *last = ("equal".to_string(), i1, i2.min(i1 + n), j1, j2.min(j1 + n));
        }
        let nn = n + n;
        let mut groups: Vec<Vec<Opcode>> = Vec::new();
        let mut group: Vec<Opcode> = Vec::new();
        for (tag, mut i1, i2, mut j1, j2) in codes {
            if tag == "equal" && i2 - i1 > nn {
                group.push((tag.clone(), i1, i2.min(i1 + n), j1, j2.min(j1 + n)));
                groups.push(std::mem::take(&mut group));
                i1 = i1.max(i2.saturating_sub(n));
                j1 = j1.max(j2.saturating_sub(n));
                let _ = j2;
            }
            group.push((tag, i1, i2, j1, j2));
        }
        if !group.is_empty() && !(group.len() == 1 && group[0].0 == "equal") {
            groups.push(group);
        }
        groups
    }
}

fn format_range_unified(start: usize, stop: usize) -> String {
    let mut beginning = start + 1;
    let length = stop.saturating_sub(start);
    if length == 0 {
        beginning -= 1;
    }
    if length <= 1 {
        format!("{beginning}")
    } else {
        format!("{beginning},{length}")
    }
}

fn unified_diff(
    baseline: &[String],
    candidate: &[String],
    fromfile: &str,
    tofile: &str,
    n: usize,
    lineterm: &str,
) -> Vec<String> {
    let matcher = SequenceMatcher::new(baseline, candidate);
    let mut out: Vec<String> = Vec::new();
    let mut started = false;
    for group in matcher.grouped_opcodes(n) {
        if !started {
            started = true;
            out.push(format!("--- {fromfile}{lineterm}"));
            out.push(format!("+++ {tofile}{lineterm}"));
        }
        let first = &group[0];
        let last = &group[group.len() - 1];
        let file1_range = format_range_unified(first.1, last.2);
        let file2_range = format_range_unified(first.3, last.4);
        out.push(format!("@@ -{file1_range} +{file2_range} @@{lineterm}"));
        for (tag, i1, i2, j1, j2) in &group {
            if tag == "equal" {
                for line in &baseline[*i1..*i2] {
                    out.push(format!(" {line}"));
                }
                continue;
            }
            if tag == "replace" || tag == "delete" {
                for line in &baseline[*i1..*i2] {
                    out.push(format!("-{line}"));
                }
            }
            if tag == "replace" || tag == "insert" {
                for line in &candidate[*j1..*j2] {
                    out.push(format!("+{line}"));
                }
            }
        }
    }
    out
}

fn build_diff_summary(baseline_text: &str, candidate_text: &str) -> String {
    let base_lines = py_splitlines(baseline_text);
    let cand_lines = py_splitlines(candidate_text);
    let mut diff_lines = unified_diff(
        &base_lines,
        &cand_lines,
        "baseline/SKILL.md",
        "candidate/SKILL.md",
        2,
        "",
    );
    if diff_lines.len() > 60 {
        diff_lines.truncate(60);
        diff_lines.push("... (diff truncated)".to_string());
    }
    diff_lines.join("\n")
}

fn skill_impact_template(today: &str) -> Result<String, String> {
    let templates = init_vault_rs::init_templates::templates(today);
    templates
        .into_iter()
        .find(|(path, _)| *path == "wiki/skill-impact.md")
        .map(|(_, text)| text)
        .ok_or_else(|| "ValueError: skill-impact template missing".to_string())
}

fn append_skill_impact_ledger(
    vault_root: &Path,
    eval_report: &Value,
    diff_summary: &str,
) -> Result<PathBuf, String> {
    if is_symlink(vault_root) {
        return Err(format!(
            "ValueError: Refusing symlinked vault root: {}",
            vault_root.to_string_lossy()
        ));
    }
    let vault_resolved = py_resolve(vault_root);
    let wiki_dir = vault_resolved.join("wiki");
    if !is_dir(&wiki_dir) || is_symlink(&wiki_dir) {
        return Err(format!(
            "ValueError: Invalid or missing wiki/ directory inside vault: {}",
            wiki_dir.to_string_lossy()
        ));
    }
    let impact_path = wiki_dir.join("skill-impact.md");
    if is_symlink(&impact_path) {
        return Err(format!(
            "ValueError: Refusing symlinked ledger path: {}",
            impact_path.to_string_lossy()
        ));
    }
    let resolved_impact = py_resolve(&impact_path);
    if resolved_impact.parent() != Some(py_resolve(&wiki_dir).as_path())
        || path_name(&resolved_impact) != "skill-impact.md"
    {
        return Err(format!(
            "ValueError: Ledger containment violation: {}",
            resolved_impact.to_string_lossy()
        ));
    }
    let today = utc_today();
    let (expected_sha, existing_text) = if exists(&impact_path) {
        let raw_before = std::fs::read(&impact_path).map_err(|e| os_err(&impact_path, &e))?;
        let sha = sha256_hex(&raw_before);
        let text = match String::from_utf8(raw_before) {
            Ok(s) => s,
            Err(e) => {
                let utf8 = e.utf8_error();
                let upto = utf8.valid_up_to();
                let byte = e.as_bytes().get(upto).copied().unwrap_or(0);
                return Err(format!(
                    "UnicodeDecodeError: 'utf-8' codec can't decode byte 0x{:02x} in position {}: invalid start byte",
                    byte, upto
                ));
            }
        };
        (Some(sha), text)
    } else {
        (None, skill_impact_template(&today)?)
    };

    let decision = value_get(eval_report, "decision").as_str().unwrap_or("");
    let decision_label = if decision == "ACCEPTED" {
        "Accepted"
    } else {
        "Rejected"
    };
    let skill_name_raw = value_get(eval_report, "skill_name");
    let skill_name = if py_truthy(skill_name_raw) {
        py_str(skill_name_raw)
    } else {
        let candidate = value_get(eval_report, "candidate_skill")
            .as_str()
            .unwrap_or("");
        Path::new(candidate)
            .parent()
            .map(path_name)
            .unwrap_or_default()
    };
    let total_cases = value_get(eval_report, "total_cases").as_i64().unwrap_or(0);
    let baseline_passed = value_get(eval_report, "baseline_passed")
        .as_i64()
        .unwrap_or(0);
    let candidate_passed = value_get(eval_report, "candidate_passed")
        .as_i64()
        .unwrap_or(0);
    let regressions = string_list(value_get(eval_report, "regressions"));
    let isolation = string_list(value_get(eval_report, "isolation_violations"));
    let fm_errors = string_list(value_get(eval_report, "frontmatter_errors"));

    let mut entry_lines: Vec<String> = vec![
        String::new(),
        format!("## [{today}] {decision_label} | `{skill_name}`"),
        format!("- **Baseline Pass Rate**: {baseline_passed}/{total_cases}"),
        format!("- **Candidate Pass Rate**: {candidate_passed}/{total_cases}"),
        format!("- **Regressions**: {}", regressions.len()),
        format!("- **Isolation Violations**: {}", isolation.len()),
    ];
    if !regressions.is_empty() {
        entry_lines.push(format!("- **Regressed Cases**: {}", regressions.join(", ")));
    }
    if !isolation.is_empty() {
        let joined: Vec<String> = isolation.iter().map(|v| format!("`{v}`")).collect();
        entry_lines.push(format!("- **Isolation Matches**: {}", joined.join(", ")));
    }
    if !fm_errors.is_empty() {
        entry_lines.push(format!(
            "- **Schema/Budget Errors**: {}",
            fm_errors.join("; ")
        ));
    }
    if !diff_summary.is_empty() {
        entry_lines.push(String::new());
        entry_lines.push("```diff".to_string());
        entry_lines.push(diff_summary.to_string());
        entry_lines.push("```".to_string());
    }
    let new_text = format!(
        "{}\n{}\n",
        existing_text.trim_end_matches('\n'),
        entry_lines.join("\n")
    );

    // Verify CAS immediately prior to the atomic write.
    if let Some(expected) = &expected_sha {
        if !exists(&impact_path) || is_symlink(&impact_path) {
            return Err(
                "RuntimeError: CAS conflict: skill-impact.md disappeared or became a symlink."
                    .to_string(),
            );
        }
        let raw = std::fs::read(&impact_path).map_err(|e| os_err(&impact_path, &e))?;
        let cur_sha = sha256_hex(&raw);
        if &cur_sha != expected {
            return Err(format!(
                "RuntimeError: CAS conflict on {}: expected {}, found {}",
                impact_path.to_string_lossy(),
                expected,
                cur_sha
            ));
        }
    } else if exists(&impact_path) {
        return Err(format!(
            "RuntimeError: CAS conflict: {} was created concurrently.",
            impact_path.to_string_lossy()
        ));
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_path = wiki_dir.join(format!(
        ".skill-impact.{}.{:08x}.tmp",
        std::process::id(),
        (nanos as u32) ^ (nanos >> 32) as u32
    ));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .open(&tmp_path)
        .map_err(|e| os_err(&tmp_path, &e))?;
    let write_result = (|| -> Result<(), String> {
        file.write_all(new_text.as_bytes())
            .map_err(|e| os_err(&tmp_path, &e))?;
        file.flush().map_err(|e| os_err(&tmp_path, &e))?;
        file.sync_all().map_err(|e| os_err(&tmp_path, &e))?;
        drop(file);
        std::fs::rename(&tmp_path, &impact_path).map_err(|e| os_err(&impact_path, &e))?;
        Ok(())
    })();
    if let Err(err) = write_result {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(impact_path)
}

/// Port of `evaluate_skill_update` (`scripts/wikiskill_eval.py:243`).
///
/// `max_bytes` defaults to `32768`, `vault_path` to `None` and `apply_impact`
/// to `False`.
pub fn evaluate_skill_update(
    baseline_skill: Value,
    candidate_skill: Value,
    eval_suite_path: Value,
    max_bytes: i64,
    vault_path: Option<Value>,
    apply_impact: bool,
) -> Result<Value, String> {
    let base_p = py_expanduser(&path_from_value(&baseline_skill)?);
    let cand_p = py_expanduser(&path_from_value(&candidate_skill)?);
    let suite_p = py_expanduser(&path_from_value(&eval_suite_path)?);

    for (lbl, p) in [
        ("baseline skill", &base_p),
        ("candidate skill", &cand_p),
        ("eval suite", &suite_p),
    ] {
        if !is_file(p) || is_symlink(p) {
            return Err(format!(
                "FileNotFoundError: Missing or invalid {lbl} file: {}",
                p.to_string_lossy()
            ));
        }
    }
    if apply_impact && vault_path.is_none() {
        return Err(
            "ValueError: --vault is required when --apply-impact is specified.".to_string(),
        );
    }

    let baseline_text = read_text_strict(&base_p)?;
    let candidate_text = read_text_strict(&cand_p)?;
    let suite_raw_text = read_text_strict(&suite_p)?;
    let suite_raw: Value =
        serde_json::from_str(&suite_raw_text).map_err(|e| format!("JSONDecodeError: {e}"))?;
    let cases_value = match &suite_raw {
        Value::Object(obj) => obj.get("cases").cloned().unwrap_or(Value::Null),
        Value::Array(_) => suite_raw.clone(),
        _ => {
            return Err(
                "ValueError: Eval suite JSON must be an object with 'cases' list or a list."
                    .to_string(),
            );
        }
    };
    let Value::Array(cases) = cases_value else {
        return Err("ValueError: Eval suite 'cases' field must be a list.".to_string());
    };

    let fm_info = validate_skill_frontmatter(&candidate_text, max_bytes)?;
    let isolation_violations = detect_isolation_violations(candidate_text.clone())?;
    let base_results = evaluate_cases(&baseline_text, &cases)?;
    let cand_results = evaluate_cases(&candidate_text, &cases)?;

    let total_cases = cases.len() as i64;
    let baseline_passed = base_results
        .values()
        .filter(|r| value_get(r, "passed").as_bool().unwrap_or(false))
        .count() as i64;
    let candidate_passed = cand_results
        .values()
        .filter(|r| value_get(r, "passed").as_bool().unwrap_or(false))
        .count() as i64;
    let mut regressions: Vec<Value> = Vec::new();
    for (cid, b_res) in &base_results {
        let b_pass = value_get(b_res, "passed").as_bool().unwrap_or(false);
        let c_pass = cand_results
            .get(cid)
            .map(|c| value_get(c, "passed").as_bool().unwrap_or(false))
            .unwrap_or(false);
        if b_pass && !c_pass {
            regressions.push(json!(cid));
        }
    }

    let accepted = value_get(&fm_info, "valid_frontmatter")
        .as_bool()
        .unwrap_or(false)
        && value_get(&fm_info, "size_ok").as_bool().unwrap_or(false)
        && isolation_violations.is_empty()
        && regressions.is_empty()
        && total_cases > 0
        && (candidate_passed > baseline_passed || candidate_passed == total_cases);
    let decision = if accepted { "ACCEPTED" } else { "REJECTED" };
    let diff_summary = build_diff_summary(&baseline_text, &candidate_text);

    let fm_skill_name = value_get(&fm_info, "skill_name").as_str().unwrap_or("");
    let skill_name = if !fm_skill_name.is_empty() {
        fm_skill_name.to_string()
    } else {
        cand_p.parent().map(path_name).unwrap_or_default()
    };

    let case_results: Vec<Value> = base_results
        .keys()
        .map(|cid| {
            let c_res = cand_results.get(cid).cloned().unwrap_or(Value::Null);
            json!({
                "id": cid,
                "baseline_passed": value_get(&base_results[cid], "passed").as_bool().unwrap_or(false),
                "candidate_passed": value_get(&c_res, "passed").as_bool().unwrap_or(false),
                "missing_required": value_get(&c_res, "missing_required").clone(),
                "forbidden_hits": value_get(&c_res, "forbidden_hits").clone(),
            })
        })
        .collect();

    let mut report = Map::new();
    report.insert("success".to_string(), json!(true));
    report.insert("decision".to_string(), json!(decision));
    report.insert("accepted".to_string(), json!(accepted));
    report.insert("skill_name".to_string(), json!(skill_name));
    report.insert(
        "baseline_skill".to_string(),
        json!(py_resolve(&base_p).to_string_lossy()),
    );
    report.insert(
        "candidate_skill".to_string(),
        json!(py_resolve(&cand_p).to_string_lossy()),
    );
    report.insert(
        "eval_suite".to_string(),
        json!(py_resolve(&suite_p).to_string_lossy()),
    );
    report.insert(
        "valid_frontmatter".to_string(),
        value_get(&fm_info, "valid_frontmatter").clone(),
    );
    report.insert(
        "size_ok".to_string(),
        value_get(&fm_info, "size_ok").clone(),
    );
    report.insert(
        "utf8_bytes".to_string(),
        value_get(&fm_info, "utf8_bytes").clone(),
    );
    report.insert("max_bytes".to_string(), json!(max_bytes));
    report.insert(
        "frontmatter_errors".to_string(),
        value_get(&fm_info, "errors").clone(),
    );
    report.insert(
        "isolation_violations".to_string(),
        Value::Array(
            isolation_violations
                .iter()
                .cloned()
                .map(Value::String)
                .collect(),
        ),
    );
    report.insert("total_cases".to_string(), json!(total_cases));
    report.insert("baseline_passed".to_string(), json!(baseline_passed));
    report.insert("candidate_passed".to_string(), json!(candidate_passed));
    report.insert("regressions".to_string(), Value::Array(regressions));
    report.insert("case_results".to_string(), Value::Array(case_results));
    report.insert("diff_summary".to_string(), json!(diff_summary));
    report.insert("impact_ledger_updated".to_string(), Value::Null);

    if apply_impact && let Some(v_path) = &vault_path {
        let v_dir = py_expanduser(&path_from_value(v_path)?);
        let ledger_path =
            append_skill_impact_ledger(&v_dir, &Value::Object(report.clone()), &diff_summary)?;
        report.insert(
            "impact_ledger_updated".to_string(),
            json!(ledger_path.to_string_lossy()),
        );
    }

    Ok(json!({"$tuple": [Value::Object(report), json!(if accepted { 0 } else { 1 })]}))
}
