//! Frontmatter splitting/parsing, document validation, migration, and stamping.

use super::dt::{UtcDt, has_control_char, parse_dt_value, parse_now_arg};
use super::fallback::{parse_okf_version_tuple, version_le_v02};
use super::jsonhash::{json_from_map, sha256_hex};
use super::markdown::{count_computation_fences, strip_code_and_comments_from_body};
use super::util::*;
use super::yaml::{check_forbidden_yaml_constructs, stdlib_parse_yaml};
use kc_vault_shared::pypath::{
    exists as path_exists, path_marker, path_method, pure_path_string, py_parts, py_resolve,
};
use serde_json::{Map, Value, json};

pub const SUPPORTED_OKF_VERSION: &str = "0.3";
pub const MAX_FRONTMATTER_BYTES: usize = 16 * 1024;

struct FmMatch {
    nl: String,
    group2: Option<String>,
    close_nl: String,
    body: String,
    body_start_char: usize,
}

pub fn opening_fence_only(text: &str) -> bool {
    let cs = chars(text);
    if cs.len() < 3 || cs[0] != '-' || cs[1] != '-' || cs[2] != '-' {
        return false;
    }
    let mut i = 3;
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    if i == cs.len() {
        return true;
    }
    if cs[i] == '\n' {
        return true;
    }
    cs[i] == '\r' && i + 1 < cs.len() && cs[i + 1] == '\n'
}

fn match_frontmatter(text: &str) -> Option<FmMatch> {
    let cs = chars(text);
    if cs.len() < 3 || cs[0] != '-' || cs[1] != '-' || cs[2] != '-' {
        return None;
    }
    let mut i = 3;
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    let nl: String;
    if i < cs.len() && cs[i] == '\r' && i + 1 < cs.len() && cs[i + 1] == '\n' {
        nl = "\r\n".to_string();
        i += 2;
    } else if i < cs.len() && cs[i] == '\n' {
        nl = "\n".to_string();
        i += 1;
    } else {
        return None;
    }
    let opening_end = i;

    let is_closing_at = |c: usize| -> bool {
        c + 3 <= cs.len() && cs[c] == '-' && cs[c + 1] == '-' && cs[c + 2] == '-'
    };
    let closing_suffix = |c: usize| -> Option<(String, String, usize)> {
        let mut p = c + 3;
        while p < cs.len() && (cs[p] == ' ' || cs[p] == '\t') {
            p += 1;
        }
        if p == cs.len() {
            return Some((String::new(), String::new(), p));
        }
        if cs[p] == '\r' && p + 1 < cs.len() && cs[p + 1] == '\n' {
            let body: String = cs[p + 2..].iter().collect();
            return Some(("\r\n".to_string(), body, p + 2));
        }
        if cs[p] == '\n' {
            let body: String = cs[p + 1..].iter().collect();
            return Some(("\n".to_string(), body, p + 1));
        }
        None
    };

    if is_closing_at(opening_end)
        && let Some((close_nl, body, start)) = closing_suffix(opening_end)
    {
        return Some(FmMatch {
            nl,
            group2: None,
            close_nl,
            body,
            body_start_char: start,
        });
    }
    for c in (opening_end + 1)..cs.len() {
        if is_closing_at(c) && cs[c - 1] == '\n' {
            let sep_start = if c >= 2 && cs[c - 2] == '\r' && c - 2 >= opening_end {
                c - 2
            } else {
                c - 1
            };
            if let Some((close_nl, body, start)) = closing_suffix(c) {
                let group2: String = cs[opening_end..sep_start].iter().collect();
                return Some(FmMatch {
                    nl,
                    group2: Some(group2),
                    close_nl,
                    body,
                    body_start_char: start,
                });
            }
        }
    }
    None
}

fn bom_prefix(content: &str) -> (&str, &str) {
    if let Some(rest) = content.strip_prefix('\u{feff}') {
        ("\u{feff}", rest)
    } else {
        ("", content)
    }
}

pub fn split_frontmatter_raw(content: &str) -> (String, Option<String>, String) {
    let (bom, text) = bom_prefix(content);
    if !text.starts_with("---") {
        return (String::new(), None, content.to_string());
    }
    let Some(m) = match_frontmatter(text) else {
        return (String::new(), None, content.to_string());
    };
    let yaml_text = m.group2.clone().unwrap_or_default();
    let fm_prefix = format!("{bom}{}", sub_chars(text, 0, m.body_start_char));
    (fm_prefix, Some(yaml_text), m.body)
}

pub fn has_unclosed_frontmatter_fence(content: &str) -> bool {
    let (_bom, text) = bom_prefix(content);
    if !opening_fence_only(text) {
        return false;
    }
    match_frontmatter(text).is_none()
}

pub fn parse_frontmatter_raw(
    yaml_text: &str,
    strict: bool,
    _use_pyyaml: bool,
) -> Result<Value, String> {
    let (bom, stripped) = bom_prefix(yaml_text);
    let mut text = stripped.to_string();
    if text.starts_with("---") {
        if let Some(m) = match_frontmatter(&text) {
            text = m.group2.clone().unwrap_or_default();
        } else if opening_fence_only(&text) {
            if strict {
                return Err("Unclosed YAML frontmatter fence".to_string());
            }
            return Ok(Value::Object(Map::new()));
        }
    }
    let _ = bom;
    let byte_len = text.len();
    if byte_len > MAX_FRONTMATTER_BYTES {
        if strict {
            return Err(format!(
                "YAML frontmatter size ({byte_len} bytes) exceeds 16 KiB limit ({MAX_FRONTMATTER_BYTES} bytes)"
            ));
        }
        return Ok(Value::Object(Map::new()));
    }
    if let Err(err) = check_forbidden_yaml_constructs(&text, true) {
        if strict {
            return Err(err);
        }
        return Ok(Value::Object(Map::new()));
    }
    if strip_ws(&text).is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    match stdlib_parse_yaml(&text, strict) {
        Ok(v) => Ok(v),
        Err(err) => {
            if strict {
                Err(err)
            } else {
                Ok(Value::Object(Map::new()))
            }
        }
    }
}

pub fn parse_frontmatter_public(
    yaml_text: String,
    strict: bool,
    use_pyyaml: bool,
) -> Result<Value, String> {
    parse_frontmatter_raw(&yaml_text, strict, use_pyyaml).map_err(|e| format!("OKFParseError: {e}"))
}

fn document_missing(strict: bool, msg: &str, content: &str) -> Result<Value, String> {
    if strict {
        return Err(msg.to_string());
    }
    Ok(object(vec![
        ("has_frontmatter", Value::Bool(false)),
        ("raw_frontmatter", Value::String(String::new())),
        ("yaml_text", Value::Null),
        ("frontmatter", Value::Object(Map::new())),
        ("body", Value::String(content.to_string())),
        ("errors", string_array(vec![msg.to_string()])),
    ]))
}

pub fn parse_okf_document_raw(
    content: &str,
    strict: bool,
    use_pyyaml: bool,
) -> Result<Value, String> {
    if has_unclosed_frontmatter_fence(content) {
        return document_missing(
            strict,
            "Unclosed YAML frontmatter fence (missing closing '---')",
            content,
        );
    }
    let (fm_prefix, yaml_opt, body) = split_frontmatter_raw(content);
    let Some(yaml_text) = yaml_opt else {
        return document_missing(
            strict,
            "Document is missing YAML frontmatter block",
            content,
        );
    };
    let mut errors: Vec<String> = Vec::new();
    let mut fm = Value::Object(Map::new());
    match parse_frontmatter_raw(&yaml_text, true, use_pyyaml) {
        Ok(v) => fm = v,
        Err(exc) => {
            if strict {
                return Err(exc);
            }
            errors.push(exc);
        }
    }
    Ok(object(vec![
        ("has_frontmatter", Value::Bool(errors.is_empty())),
        ("raw_frontmatter", Value::String(fm_prefix)),
        ("yaml_text", Value::String(yaml_text)),
        ("frontmatter", fm),
        ("body", Value::String(body)),
        ("errors", string_array(errors)),
    ]))
}

pub fn parse_okf_document_public(
    content: String,
    strict: bool,
    use_pyyaml: bool,
) -> Result<Value, String> {
    parse_okf_document_raw(&content, strict, use_pyyaml).map_err(|e| format!("OKFParseError: {e}"))
}

pub fn normalize_verified_list(verified_val: &Value) -> Vec<Value> {
    if matches!(verified_val, Value::Null) {
        return Vec::new();
    }
    if let Some(map) = as_dict(verified_val) {
        return vec![Value::Object(map.clone())];
    }
    if let Value::Array(items) = verified_val {
        return items
            .iter()
            .filter_map(|item| as_dict(item).cloned().map(Value::Object))
            .collect();
    }
    Vec::new()
}

pub fn is_valid_actor(val: &Value) -> bool {
    let Value::String(raw) = val else {
        return false;
    };
    let s = strip_ws(raw);
    if s.is_empty() || !is_actor_shape(&s) {
        return false;
    }
    if let Some((_, after)) = s.split_once(':')
        && strip_ws(after).is_empty()
    {
        return false;
    }
    true
}

fn extract_generated_at(frontmatter: &Map<String, Value>) -> Option<UtcDt> {
    let generated = get(frontmatter, "generated");
    let gmap = as_dict(&generated)?;
    let gen_at_raw = get(gmap, "at");
    if matches!(gen_at_raw, Value::Null)
        || matches!(&gen_at_raw, Value::String(s) if strip_ws(s).is_empty())
    {
        return None;
    }
    parse_dt_value(&gen_at_raw, true)
}

pub fn has_stale_verifications(frontmatter: &Value) -> bool {
    let Some(fmap) = as_dict(frontmatter) else {
        return false;
    };
    let Some(gen_at) = extract_generated_at(fmap) else {
        return false;
    };
    let entries = normalize_verified_list(&get(fmap, "verified"));
    let mut dated: Vec<UtcDt> = Vec::new();
    for entry in entries {
        let Some(emap) = as_dict(&entry) else {
            continue;
        };
        let by_raw = get(emap, "by");
        let Value::String(by_s) = by_raw else {
            continue;
        };
        if strip_ws(&by_s).is_empty() {
            continue;
        }
        if let Some(ver_at) = parse_dt_value(&get(emap, "at"), true) {
            dated.push(ver_at);
        }
    }
    !dated.is_empty() && dated.iter().all(|t| *t < gen_at)
}

pub fn derive_trust_tier(frontmatter: &Value) -> String {
    let Some(fmap) = as_dict(frontmatter) else {
        return "unverified".to_string();
    };
    let entries = normalize_verified_list(&get(fmap, "verified"));
    let gen_at = extract_generated_at(fmap);
    let mut has_machine = false;
    for entry in entries {
        let Some(emap) = as_dict(&entry) else {
            continue;
        };
        let by_raw = get(emap, "by");
        let Value::String(by_s) = by_raw else {
            continue;
        };
        let by_val = strip_ws(&by_s);
        if by_val.is_empty() {
            continue;
        }
        if let Some(gen_dt) = gen_at {
            let ver_at = parse_dt_value(&get(emap, "at"), true);
            if ver_at.is_none() || ver_at.is_some_and(|v| v < gen_dt) {
                continue;
            }
        }
        if by_val.starts_with("human:") {
            let human_id = strip_ws(&sub_chars(&by_val, 6, char_len(&by_val)));
            if !human_id.is_empty() {
                return "human-reviewed".to_string();
            }
        } else {
            has_machine = true;
        }
    }
    if has_machine {
        "machine-confirmed".to_string()
    } else {
        "unverified".to_string()
    }
}

pub fn parse_iso_datetime_public(val: &Value, require_offset: bool) -> Option<Value> {
    parse_dt_value(val, require_offset).map(|d| d.marker())
}

pub fn is_stale_value(frontmatter: &Value, now: Option<Value>) -> Result<bool, String> {
    let Some(fmap) = as_dict(frontmatter) else {
        return Ok(false);
    };
    let raw_stale = get(fmap, "stale_after");
    if matches!(raw_stale, Value::Null)
        || matches!(&raw_stale, Value::String(s) if strip_ws(s).is_empty())
    {
        return Ok(false);
    }
    let Some(stale_dt) = parse_dt_value(&raw_stale, true) else {
        return Ok(true);
    };
    let ref_now = parse_now_arg(&now)?;
    Ok(ref_now >= stale_dt)
}

pub fn is_current_status(frontmatter: &Value) -> bool {
    let Some(fmap) = as_dict(frontmatter) else {
        return true;
    };
    let raw = get(fmap, "status");
    if matches!(raw, Value::Null) {
        return true;
    }
    let Value::String(s) = raw else {
        return false;
    };
    let cleaned = strip_ws(&s);
    if cleaned.is_empty() {
        return true;
    }
    cleaned == "stable" || cleaned == "draft"
}

fn join_path(base: &str, rel: &str) -> String {
    if rel.starts_with('/') {
        return rel.to_string();
    }
    if rel.is_empty() {
        return base.to_string();
    }
    if base == "/" {
        format!("/{rel}")
    } else {
        format!("{base}/{rel}")
    }
}

fn path_parent(path: &str) -> String {
    let parts = py_parts(path);
    if parts.len() <= 1 {
        return if path.starts_with('/') {
            "/".to_string()
        } else {
            ".".to_string()
        };
    }
    let sliced: Vec<String> = parts[..parts.len() - 1].to_vec();
    if sliced.len() == 1 && sliced[0] == "/" {
        "/".to_string()
    } else if sliced.first().map(String::as_str) == Some("/") {
        format!("/{}", sliced[1..].join("/"))
    } else {
        sliced.join("/")
    }
}

fn is_relative_to(candidate: &str, bundle: &str) -> bool {
    let c = py_parts(candidate);
    let b = py_parts(bundle);
    c.len() >= b.len() && c[..b.len()] == b[..]
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h1), Some(h2)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            )
        {
            out.push((h1 * 16 + h2) as u8);
            i += 3;
            continue;
        }
        let ch = s[i..].chars().next().unwrap_or('\0');
        let mut buf = [0u8; 4];
        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
        i += ch.len_utf8();
    }
    String::from_utf8_lossy(&out).to_string()
}

fn path_require_path(value: &Value, method: &str) -> Result<std::path::PathBuf, String> {
    path_method(value, method)
}

/// Returns `(kind, path_value)` where kind is external/found/fallback/missing.
fn resolve_okf_path_raw(
    bundle_root: &Value,
    source_file: &Value,
    target: &str,
    field: bool,
    okf_version: &Option<String>,
) -> Result<(String, Value), String> {
    let raw = strip_ws(target);
    if raw.is_empty() || has_path_scheme(&raw) || raw.starts_with("//") {
        return Ok(("external".to_string(), Value::Null));
    }
    let before_hash = raw.split_once('#').map(|(a, _)| a).unwrap_or(&raw);
    let before_query = before_hash
        .split_once('?')
        .map(|(a, _)| a)
        .unwrap_or(before_hash);
    let clean = percent_decode(before_query);
    if clean.is_empty() {
        return Ok(("found".to_string(), source_file.clone()));
    }

    let bundle_path = path_require_path(bundle_root, "resolve")?;
    let bundle_resolved = py_resolve(&bundle_path);
    let bundle_str = bundle_resolved.to_string_lossy().to_string();
    let base = if clean.starts_with('/') {
        bundle_str.clone()
    } else {
        let source_path = path_require_path(source_file, "resolve")?;
        let source_resolved = py_resolve(&source_path);
        path_parent(&pure_path_string(&source_resolved.to_string_lossy()))
    };
    let joined = join_path(&base, clean.trim_start_matches('/'));
    let candidate = kc_vault_shared::pypath::py_normpath(&joined);
    if !is_relative_to(&candidate, &bundle_str) {
        return Ok(("external".to_string(), Value::Null));
    }
    if path_exists(std::path::Path::new(&candidate)) {
        return Ok((
            "found".to_string(),
            path_marker(std::path::Path::new(&candidate)),
        ));
    }

    let declared = parse_okf_version_tuple(&okf_version.clone().map(Value::String));
    let allow_v02 = version_le_v02(&declared);
    if field && allow_v02 && !clean.starts_with('/') {
        let alt_joined = join_path(&bundle_str, &clean);
        let alt = kc_vault_shared::pypath::py_normpath(&alt_joined);
        if !is_relative_to(&alt, &bundle_str) {
            return Ok(("missing".to_string(), Value::Null));
        }
        if path_exists(std::path::Path::new(&alt)) {
            return Ok((
                "fallback".to_string(),
                path_marker(std::path::Path::new(&alt)),
            ));
        }
    }
    Ok(("missing".to_string(), Value::Null))
}

pub fn resolve_okf_path_public(
    bundle_root: Value,
    source_file: Value,
    target: String,
    field: bool,
    okf_version: Option<String>,
) -> Result<Value, String> {
    let (kind, path) =
        resolve_okf_path_raw(&bundle_root, &source_file, &target, field, &okf_version)?;
    Ok(json!({"$tuple": [kind, path]}))
}

fn omap(map: &Map<String, Value>) -> Value {
    Value::Object(map.clone())
}

pub fn canonical_content_hash_public(content: String, _use_pyyaml: bool) -> String {
    let (_fm_prefix, yaml_opt, body) = split_frontmatter_raw(&content);
    let norm_body = body.replace("\r\n", "\n");
    let Some(yaml_text) = yaml_opt else {
        return sha256_hex(&format!("\n---\n{norm_body}"));
    };
    match parse_frontmatter_raw(&yaml_text, true, true) {
        Err(_) => {
            let replaced = yaml_text.replace("\r\n", "\n");
            let lines = py_lines(&replaced);
            let kept: Vec<String> = lines
                .into_iter()
                .filter(|line| !is_updated_line(line))
                .collect();
            let norm_yaml = kept.join("\n");
            let payload = format!("RAW_YAML:\n{norm_yaml}\n---\n{norm_body}");
            sha256_hex(&payload)
        }
        Ok(fm) => {
            let mut clean_fm = Map::new();
            if let Some(fmap) = as_dict(&fm) {
                for (k, v) in fmap {
                    if k == "updated" {
                        continue;
                    }
                    if k == "generated"
                        && let Some(gmap) = as_dict(v)
                    {
                        let mut inner = Map::new();
                        for (gk, gv) in gmap {
                            if gk != "at" {
                                inner.insert(gk.clone(), gv.clone());
                            }
                        }
                        clean_fm.insert(k.clone(), Value::Object(inner));
                    } else {
                        clean_fm.insert(k.clone(), v.clone());
                    }
                }
            }
            let fm_json = json_from_map(&clean_fm);
            let payload = format!("{fm_json}\n---\n{norm_body}");
            sha256_hex(&payload)
        }
    }
}

fn is_updated_line(line: &str) -> bool {
    let cs = chars(line);
    let prefix = "updated";
    let pcs: Vec<char> = prefix.chars().collect();
    if cs.len() < pcs.len() || cs[..pcs.len()] != pcs[..] {
        return false;
    }
    let mut i = pcs.len();
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    i < cs.len() && cs[i] == ':'
}

#[allow(clippy::too_many_arguments)]
fn check_path_field_warn(
    field_name: &str,
    raw_val: &Value,
    bundle_root: &Option<Value>,
    file_path: &Option<Value>,
    okf_version: &Option<String>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let (Some(bundle_root), Some(file_path)) = (bundle_root, file_path) else {
        return Ok(());
    };
    let Value::String(raw_s) = raw_val else {
        return Ok(());
    };
    let val_s = strip_ws(raw_s);
    if val_s.is_empty() || has_any_space(&val_s) {
        return Ok(());
    }
    if val_s.starts_with("[[") && val_s.ends_with("]]") {
        return Ok(());
    }
    let (kind, _) = resolve_okf_path_raw(bundle_root, file_path, &val_s, true, okf_version)?;
    if kind == "missing" {
        warnings.push(format!(
            "{field_name} {} does not resolve to a file in the bundle (OKF v0.3 §6.2)",
            py_repr_owned(&val_s)
        ));
    } else if kind == "fallback" {
        warnings.push(format!(
            "{field_name} {} resolves only via v0.2 bundle-root fallback; prefix with '/' as '/{val_s}' (OKF v0.3 §6.2)",
            py_repr_owned(&val_s)
        ));
    }
    Ok(())
}

fn okf_version_or(okf_version: &Option<String>) -> Value {
    match okf_version {
        Some(v) if !v.is_empty() => Value::String(v.clone()),
        _ => Value::String(SUPPORTED_OKF_VERSION.to_string()),
    }
}

fn validation_result(
    valid: bool,
    has_frontmatter: bool,
    errors: Vec<String>,
    warnings: Vec<String>,
    legacy_sources: bool,
    frontmatter: Value,
    trust_tier: String,
    is_stale: bool,
    stale_after: Option<String>,
    missing_footnotes: Vec<String>,
    is_current: bool,
    stale_verifications: bool,
    superseded_by: Option<String>,
    okf_version: &Option<String>,
) -> Value {
    object(vec![
        ("valid", Value::Bool(valid)),
        ("has_frontmatter", Value::Bool(has_frontmatter)),
        ("errors", string_array(errors)),
        ("warnings", string_array(warnings)),
        ("legacy_sources", Value::Bool(legacy_sources)),
        ("frontmatter", frontmatter),
        ("trust_tier", Value::String(trust_tier)),
        ("is_stale", Value::Bool(is_stale)),
        (
            "stale_after",
            stale_after.map(Value::String).unwrap_or(Value::Null),
        ),
        ("missing_footnotes", string_array(missing_footnotes)),
        ("is_current_status", Value::Bool(is_current)),
        ("stale_verifications", Value::Bool(stale_verifications)),
        (
            "superseded_by",
            superseded_by.map(Value::String).unwrap_or(Value::Null),
        ),
        ("okf_version", okf_version_or(okf_version)),
    ])
}

pub fn validate_okf_concept_public(
    content: String,
    is_reserved: bool,
    now: Option<Value>,
    use_pyyaml: bool,
    bundle_root: Option<Value>,
    file_path: Option<Value>,
    okf_version: Option<String>,
) -> Result<Value, String> {
    if is_reserved {
        let (_fm_prefix, yaml_opt, _body) = split_frontmatter_raw(&content);
        let fm = match yaml_opt {
            Some(y) => parse_frontmatter_raw(&y, false, use_pyyaml)
                .unwrap_or_else(|_| Value::Object(Map::new())),
            None => Value::Object(Map::new()),
        };
        let has_fm = split_frontmatter_raw(&content).1.is_some();
        let trust_tier = derive_trust_tier(&fm);
        let is_current = is_current_status(&fm);
        return Ok(validation_result(
            true,
            has_fm,
            Vec::new(),
            Vec::new(),
            false,
            fm,
            trust_tier,
            false,
            None,
            Vec::new(),
            is_current,
            false,
            None,
            &okf_version,
        ));
    }

    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut legacy_sources = false;
    let mut missing_footnotes: Vec<String> = Vec::new();

    if has_unclosed_frontmatter_fence(&content) {
        return Ok(validation_result(
            false,
            false,
            vec!["Unclosed YAML frontmatter fence (missing closing '---')".to_string()],
            Vec::new(),
            false,
            Value::Object(Map::new()),
            "unverified".to_string(),
            false,
            None,
            Vec::new(),
            true,
            false,
            None,
            &okf_version,
        ));
    }

    let (_fm_prefix, yaml_opt, body) = split_frontmatter_raw(&content);
    let Some(yaml_text) = yaml_opt else {
        return Ok(validation_result(
            false,
            false,
            vec!["Missing YAML frontmatter block".to_string()],
            Vec::new(),
            false,
            Value::Object(Map::new()),
            "unverified".to_string(),
            false,
            None,
            Vec::new(),
            true,
            false,
            None,
            &okf_version,
        ));
    };

    let frontmatter = match parse_frontmatter_raw(&yaml_text, true, use_pyyaml) {
        Ok(v) => v,
        Err(exc) => {
            return Ok(validation_result(
                false,
                false,
                vec![exc],
                Vec::new(),
                false,
                Value::Object(Map::new()),
                "unverified".to_string(),
                false,
                None,
                Vec::new(),
                true,
                false,
                None,
                &okf_version,
            ));
        }
    };
    let fm = as_dict(&frontmatter).cloned().unwrap_or_default();

    let concept_type = get(&fm, "type");
    let concept_type_str = match &concept_type {
        Value::String(s) if !strip_ws(s).is_empty() => strip_ws(s),
        _ => {
            errors.push(
                "Missing or invalid required frontmatter field 'type' (must be a non-empty string)"
                    .to_string(),
            );
            String::new()
        }
    };

    let raw_tags = get(&fm, "tags");
    if let Value::String(s) = &raw_tags
        && !strip_ws(s).is_empty()
    {
        if s.contains(',') {
            warnings.push(format!(
                "Write 'tags' as a YAML list (OKF v0.3 §4.1/§11.2); scalar {} is read as a single tag",
                value_repr(&raw_tags)
            ));
        }
    } else if !matches!(raw_tags, Value::Null) && !is_list(&raw_tags) {
        warnings.push("Write 'tags' as a YAML list of strings (OKF v0.3 §4.1)".to_string());
    }

    let raw_status = get(&fm, "status");
    let status_str = match &raw_status {
        Value::String(s) => strip_ws(s),
        _ => String::new(),
    };
    if !matches!(raw_status, Value::Null)
        && (!matches!(raw_status, Value::String(_))
            || (!status_str.is_empty()
                && !matches!(status_str.as_str(), "draft" | "stable" | "deprecated")))
    {
        warnings.push(format!(
            "Unknown 'status' value {} (expected draft, stable, or deprecated; treated as not current per OKF v0.3 §5.4)",
            value_repr(&raw_status)
        ));
    }

    let superseded_by_raw = get(&fm, "superseded_by");
    let mut superseded_by_str: Option<String> = None;
    if let Value::String(s) = &superseded_by_raw {
        let stripped = strip_ws(s);
        if !stripped.is_empty() {
            superseded_by_str = Some(stripped.clone());
            if status_str != "deprecated" {
                warnings.push(
                    "'superseded_by' has a meaning only with 'status: deprecated' (OKF v0.3 §5.4)"
                        .to_string(),
                );
            }
            check_path_field_warn(
                "superseded_by",
                &Value::String(stripped),
                &bundle_root,
                &file_path,
                &okf_version,
                &mut warnings,
            )?;
        }
    }

    let resource_val = get(&fm, "resource");
    if truthy(&resource_val) {
        check_path_field_warn(
            "resource",
            &resource_val,
            &bundle_root,
            &file_path,
            &okf_version,
            &mut warnings,
        )?;
    }

    let shared_window = get(&fm, "usage_window");
    if !matches!(shared_window, Value::Null) && !eq_empty_str_or_list(&shared_window) {
        let valid_window = if let Some(wmap) = as_dict(&shared_window) {
            parse_dt_value(&get(wmap, "from"), true).is_some()
                && parse_dt_value(&get(wmap, "to"), true).is_some()
        } else {
            false
        };
        if !valid_window {
            warnings.push(
                "'usage_window' must be a {from, to} mapping of RFC 3339 timestamps (OKF v0.3 §5.1)"
                    .to_string(),
            );
        }
    }

    let mut source_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    if fm.contains_key("sources") {
        let raw_sources = get(&fm, "sources");
        if !matches!(raw_sources, Value::Null) {
            let raw_sources_list: Option<Vec<Value>> = if is_dict(&raw_sources) {
                Some(vec![raw_sources.clone()])
            } else if let Value::Array(items) = &raw_sources {
                Some(items.clone())
            } else {
                errors.push("Frontmatter 'sources' must be a list".to_string());
                None
            };
            if let Some(items) = raw_sources_list {
                for (idx, item) in items.iter().enumerate() {
                    if let Value::String(s) = item {
                        if !strip_ws(s).is_empty() {
                            legacy_sources = true;
                            warnings.push(format!(
                                "sources[{idx}] uses legacy string format; run 'vault-lint --fix --migrate-sources' to upgrade to {{id, resource}}"
                            ));
                        } else {
                            warnings.push(format!("sources[{idx}] is an empty placeholder string"));
                        }
                    } else if let Some(item_map) = as_dict(item) {
                        let res_val = get(item_map, "resource");
                        if !matches!(&res_val, Value::String(s) if !strip_ws(s).is_empty()) {
                            errors.push(format!(
                                "sources[{idx}] mapping is missing required non-empty 'resource' field"
                            ));
                        } else {
                            check_path_field_warn(
                                &format!("sources[{idx}].resource"),
                                &res_val,
                                &bundle_root,
                                &file_path,
                                &okf_version,
                                &mut warnings,
                            )?;
                        }
                        if item_map.contains_key("id")
                            && !matches!(get(item_map, "id"), Value::Null)
                        {
                            let id_val = get(item_map, "id");
                            if !matches!(&id_val, Value::String(s) if !strip_ws(s).is_empty()) {
                                errors.push(format!(
                                    "sources[{idx}] mapping 'id' must be a non-empty string"
                                ));
                            } else if let Value::String(id_s) = &id_val {
                                let sid = strip_ws(id_s);
                                if source_ids.contains(&sid) {
                                    warnings.push(format!(
                                        "sources[{idx}].id {} is duplicated (OKF v0.3 §5.1)",
                                        py_repr_owned(&sid)
                                    ));
                                }
                                source_ids.insert(sid);
                            }
                        }
                        let author_val = get(item_map, "author");
                        if !in_none_empty_str(&author_val) && !is_valid_actor(&author_val) {
                            warnings.push(format!(
                                "sources[{idx}].author {} is not a valid OKF actor (OKF v0.3 §7)",
                                value_repr(&author_val)
                            ));
                        }
                        let lm = get(item_map, "last_modified");
                        if !in_none_empty_str(&lm) && parse_dt_value(&lm, true).is_none() {
                            warnings.push(format!(
                                "sources[{idx}].last_modified {} is not a valid RFC 3339 date/timestamp (OKF v0.3 §5)",
                                value_repr(&lm)
                            ));
                        }
                        let item_win = get(item_map, "usage_window");
                        if !in_none_empty_str_or_list(&item_win) {
                            let valid_win = if let Some(wmap) = as_dict(&item_win) {
                                parse_dt_value(&get(wmap, "from"), true).is_some()
                                    && parse_dt_value(&get(wmap, "to"), true).is_some()
                            } else {
                                false
                            };
                            if !valid_win {
                                warnings.push(format!(
                                    "sources[{idx}].usage_window must be a {{from, to}} mapping of RFC 3339 timestamps (OKF v0.3 §5.1)"
                                ));
                            }
                        }
                        let usage_count = get(item_map, "usage_count");
                        if !in_none_empty_str(&usage_count)
                            && in_none_empty_str_or_list(&shared_window)
                            && in_none_empty_str_or_list(&item_win)
                        {
                            warnings.push(format!(
                                "sources[{idx}].usage_count requires a 'usage_window' period (OKF v0.3 §5.1)"
                            ));
                        }
                    } else {
                        errors.push(format!(
                            "sources[{idx}] must be a mapping or string, got {}",
                            value_type_name(item)
                        ));
                    }
                }
            }
        }
    }

    let generated_val = get(&fm, "generated");
    if !in_none_empty_str_or_list(&generated_val) {
        let generated_ok = if let Some(gmap) = as_dict(&generated_val) {
            !strip_ws(&str_or_empty(&get(gmap, "by"))).is_empty()
        } else {
            false
        };
        if !generated_ok {
            warnings.push(
                "'generated' should be a mapping with a non-empty 'by' actor (OKF v0.3 §5.2)"
                    .to_string(),
            );
        } else if let Some(gmap) = as_dict(&generated_val) {
            let by_val = get(gmap, "by");
            if !is_valid_actor(&by_val) {
                warnings.push(format!(
                    "generated.by {} is not a valid OKF actor (OKF v0.3 §7)",
                    value_repr(&by_val)
                ));
            }
            let gen_at_raw = get(gmap, "at");
            if !in_none_empty_str(&gen_at_raw) && parse_dt_value(&gen_at_raw, true).is_none() {
                warnings.push(format!(
                    "generated.at {} must be an RFC 3339 date-time with UTC offset (OKF v0.3 §5)",
                    value_repr(&gen_at_raw)
                ));
            }
        }
    }

    if fm.contains_key("verified") {
        let raw_ver = get(&fm, "verified");
        if !matches!(raw_ver, Value::Null) {
            if !is_dict(&raw_ver) && !is_list(&raw_ver) {
                errors.push(
                    "Frontmatter 'verified' must be a mapping or list of mappings".to_string(),
                );
            } else {
                if let Value::Array(entries) = &raw_ver
                    && entries.iter().any(|v| !is_dict(v))
                {
                    errors.push(
                        "Every entry in frontmatter 'verified' must be a mapping".to_string(),
                    );
                }
                for (idx, v_entry) in normalize_verified_list(&raw_ver).iter().enumerate() {
                    let Some(emap) = as_dict(v_entry) else {
                        continue;
                    };
                    let by_val = get(emap, "by");
                    if !matches!(&by_val, Value::String(s) if !strip_ws(s).is_empty()) {
                        errors.push(format!(
                            "verified[{idx}] is missing required non-empty 'by' field"
                        ));
                    } else if let Value::String(by_s) = &by_val {
                        if strip_ws(by_s) == "human:" {
                            errors.push(format!(
                                "verified[{idx}] has empty human actor identifier 'human:'"
                            ));
                        } else if !is_valid_actor(&by_val) {
                            warnings.push(format!(
                                "verified[{idx}].by {} is not a valid OKF actor (OKF v0.3 §7)",
                                value_repr(&by_val)
                            ));
                        }
                    }
                    let at_val = get(emap, "at");
                    if in_none_empty_str(&at_val) {
                        warnings.push(format!(
                            "verified[{idx}] is missing 'at' timestamp (OKF v0.3 §5.2)"
                        ));
                    } else if parse_dt_value(&at_val, true).is_none() {
                        warnings.push(format!(
                            "verified[{idx}].at {} must be an RFC 3339 date-time with UTC offset (OKF v0.3 §5)",
                            value_repr(&at_val)
                        ));
                    }
                }
            }
        }
    }

    let stale_ver_flag = has_stale_verifications(&frontmatter);
    if stale_ver_flag {
        warnings.push(
            "No verification is current: every verified[].at is older than generated.at, so trust_tier is unverified (OKF v0.3 §5.3)"
                .to_string(),
        );
    }

    let stale_after_raw = get(&fm, "stale_after");
    let mut stale_after_str: Option<String> = None;
    let mut stale_flag = false;
    if !matches!(stale_after_raw, Value::Null) && !strip_ws(&value_str(&stale_after_raw)).is_empty()
    {
        stale_after_str = Some(strip_ws(&value_str(&stale_after_raw)));
        if parse_dt_value(&stale_after_raw, true).is_none() {
            stale_flag = true;
            errors.push(format!(
                "Invalid RFC 3339 date/datetime in 'stale_after': {}",
                value_repr(&stale_after_raw)
            ));
        } else {
            stale_flag = is_stale_value(&frontmatter, now.clone())?;
            if stale_flag {
                warnings.push(format!(
                    "Concept is stale (stale_after: {})",
                    stale_after_str.clone().unwrap_or_default()
                ));
            }
        }
    }

    let prose_body = strip_code_and_comments_from_body(&body);
    let mut body_defs: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (_pos, id) in footnote_defs(&prose_body) {
        body_defs.insert(strip_ws(&id));
    }
    let mut valid_targets = source_ids.clone();
    valid_targets.extend(body_defs);
    let mut referenced_ids: Vec<String> = Vec::new();
    let mut seen_unresolved: std::collections::HashSet<String> = std::collections::HashSet::new();
    for raw_ref in footnote_refs(&prose_body) {
        let ref_id = strip_ws(&raw_ref);
        if !ref_id.is_empty()
            && !valid_targets.contains(&ref_id)
            && !seen_unresolved.contains(&ref_id)
        {
            seen_unresolved.insert(ref_id.clone());
            referenced_ids.push(ref_id);
        }
    }
    if !referenced_ids.is_empty() {
        missing_footnotes = referenced_ids;
        errors.push(format!(
            "Unresolved footnote citation(s) in body matching neither sources[].id nor [^id]: definitions: {}",
            missing_footnotes.join(", ")
        ));
    }

    if concept_type_str == "Attested Computation" {
        let runtime_val = get(&fm, "runtime");
        let has_runtime = match &runtime_val {
            Value::String(s) => !strip_ws(s).is_empty(),
            v => as_dict(v).is_some_and(|m| !m.is_empty()),
        };
        if !has_runtime {
            errors.push(
                "Attested Computation concept is missing required 'runtime' field in frontmatter (OKF v0.3 §10.2)"
                    .to_string(),
            );
        }
        let comp_val = get(&fm, "computation");
        let has_fm_comp = match &comp_val {
            Value::String(s) => !strip_ws(s).is_empty(),
            v => as_dict(v).is_some_and(|m| !m.is_empty()),
        };
        let comp_fences = count_computation_fences(&body);
        let has_body_comp = comp_fences > 0 || super::util::search_computation_heading(&prose_body);
        if has_fm_comp {
            if let Value::String(s) = &comp_val {
                check_path_field_warn(
                    "computation",
                    &Value::String(s.clone()),
                    &bundle_root,
                    &file_path,
                    &okf_version,
                    &mut warnings,
                )?;
            }
            if comp_fences > 0 {
                warnings.push(
                    "Attested Computation declares both 'computation' file path and an inline fenced block in '# Computation' (OKF v0.3 §10.3)"
                        .to_string(),
                );
            }
        } else if !has_body_comp {
            errors.push(
                "Attested Computation concept requires either a 'computation' frontmatter field or a '# Computation' heading with a fenced code block in the body (OKF v0.3 §10.3)"
                    .to_string(),
            );
        } else if comp_fences == 0 {
            warnings.push(
                "Attested Computation '# Computation' section has no fenced code block (OKF v0.3 §10.3)"
                    .to_string(),
            );
        } else if comp_fences > 1 {
            warnings.push(format!(
                "Attested Computation '# Computation' section has {comp_fences} fenced blocks; consumers use only the first (OKF v0.3 §10.3)"
            ));
        }

        let raw_params = get(&fm, "parameters");
        if !in_none_empty_str_or_list(&raw_params) {
            let param_list: Vec<Value> = match &raw_params {
                Value::Array(items) => items.clone(),
                _ => vec![raw_params.clone()],
            };
            for (pidx, pitem) in param_list.iter().enumerate() {
                let valid_param = if let Some(pmap) = as_dict(pitem) {
                    !strip_ws(&str_or_empty(&get(pmap, "name"))).is_empty()
                        && !strip_ws(&str_or_empty(&get(pmap, "type"))).is_empty()
                } else {
                    false
                };
                if !valid_param {
                    warnings.push(format!(
                        "parameters[{pidx}] requires non-empty 'name' and 'type' fields (OKF v0.3 §10.2)"
                    ));
                }
            }
        }

        for ac_key in ["executor", "attester"] {
            let ac_val = get(&fm, ac_key);
            if in_none_empty_str_or_list(&ac_val) {
                continue;
            }
            let ac_ok = if let Some(amap) = as_dict(&ac_val) {
                !strip_ws(&str_or_empty(&get(amap, "resource"))).is_empty()
            } else {
                false
            };
            if !ac_ok {
                warnings.push(format!(
                    "'{ac_key}' must be a mapping with a non-empty 'resource' path (OKF v0.3 §10.2)"
                ));
            } else if let Some(amap) = as_dict(&ac_val) {
                let res = get(amap, "resource");
                check_path_field_warn(
                    &format!("{ac_key}.resource"),
                    &res,
                    &bundle_root,
                    &file_path,
                    &okf_version,
                    &mut warnings,
                )?;
                if ac_key == "executor"
                    && !matches!(get(amap, "receipt"), Value::Null)
                    && !is_list(&get(amap, "receipt"))
                {
                    warnings.push(
                        "'executor.receipt' must list the receipt fields returned by a run (OKF v0.3 §10.2)"
                            .to_string(),
                    );
                }
            }
        }
    }

    let trust_tier = derive_trust_tier(&frontmatter);
    let is_current = is_current_status(&frontmatter);
    Ok(validation_result(
        errors.is_empty(),
        true,
        errors,
        warnings,
        legacy_sources,
        omap(&fm),
        trust_tier,
        stale_flag,
        stale_after_str,
        missing_footnotes,
        is_current,
        stale_ver_flag,
        superseded_by_str,
        &okf_version,
    ))
}

fn format_escape_double_quoted(s: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push("\\\\".to_string()),
            '"' => out.push("\\\"".to_string()),
            '\n' => out.push("\\n".to_string()),
            '\r' => out.push("\\r".to_string()),
            '\t' => out.push("\\t".to_string()),
            '\0' => out.push("\\0".to_string()),
            '\u{85}' => out.push("\\x85".to_string()),
            '\u{2028}' => out.push("\\u2028".to_string()),
            '\u{2029}' => out.push("\\u2029".to_string()),
            c if (c as u32) < 32 || (c as u32) == 0x7f => {
                out.push(format!("\\x{:02x}", c as u32));
            }
            c => out.push(c.to_string()),
        }
    }
    out.concat()
}

fn format_yaml_scalar(val: &Value) -> String {
    if matches!(val, Value::Null) {
        return "null".to_string();
    }
    if let Value::Bool(b) = val {
        return if *b { "true" } else { "false" }.to_string();
    }
    if is_num_marker(val) {
        return value_str(val);
    }
    if let Value::Number(n) = val {
        if n.is_f64() {
            return py_float_str(n.as_f64().unwrap_or(0.0));
        }
        return n.to_string();
    }
    let s = value_str(val);
    let low = s.to_lowercase();
    let special = |c: char| {
        matches!(
            c,
            ':' | '#'
                | '['
                | ']'
                | '{'
                | '}'
                | ','
                | '"'
                | '\''
                | '\n'
                | '\r'
                | '\t'
                | '\\'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) || (c as u32) < 32
            || (c as u32) == 0x7f
    };
    let numeric_start = {
        let cs = chars(&s);
        let mut i = 0;
        if i < cs.len() && (cs[i] == '+' || cs[i] == '-') {
            i += 1;
        }
        i < cs.len() && cs[i].is_ascii_digit()
    };
    let needs_quotes = s.is_empty()
        || s.chars().any(special)
        || starts_any(
            &s,
            &[
                " ", "\t", "-", "&", "*", "?", "|", ">", "!", "%", "@", "`", ".", "+", "=",
            ],
        )
        || ends_any(&s, &[" ", "\t"])
        || numeric_start
        || matches!(
            low.as_str(),
            "null"
                | "~"
                | "true"
                | "false"
                | "yes"
                | "no"
                | "on"
                | "off"
                | "y"
                | "n"
                | ".inf"
                | "+.inf"
                | "-.inf"
                | ".nan"
                | "="
                | "<<"
        );
    if needs_quotes {
        format!("\"{}\"", format_escape_double_quoted(&s))
    } else {
        s
    }
}

fn format_yaml_value(val: &Value) -> String {
    if let Some(map) = as_dict(val) {
        if map.is_empty() {
            return "{}".to_string();
        }
        let pairs: Vec<String> = map
            .iter()
            .map(|(dk, dv)| {
                format!(
                    "{}: {}",
                    format_yaml_scalar(&Value::String(dk.clone())),
                    format_yaml_value(dv)
                )
            })
            .collect();
        return format!("{{ {} }}", pairs.join(", "));
    }
    if let Value::Array(items) = val {
        if items.is_empty() {
            return "[]".to_string();
        }
        let parts: Vec<String> = items.iter().map(format_yaml_value).collect();
        return format!("[{}]", parts.join(", "));
    }
    format_yaml_scalar(val)
}

fn replace_top_level_key_block(
    yaml_text: &str,
    key: &str,
    replacement_block: &str,
    nl: &str,
) -> String {
    let mut lines = py_lines(yaml_text);
    let mut start_line: Option<usize> = None;
    let mut end_line = lines.len();

    let mut in_block_scalar = false;
    let mut block_parent_indent = 0usize;
    let mut block_base_indent: Option<usize> = None;

    for i in 0..lines.len() {
        let line = lines[i].clone();
        if in_block_scalar {
            if strip_ws(&line).is_empty() {
                continue;
            }
            let sp = line.chars().take_while(|c| *c == ' ').count();
            if sp > block_parent_indent
                && (block_base_indent.is_none() || sp >= block_base_indent.unwrap_or(0))
            {
                if block_base_indent.is_none() {
                    block_base_indent = Some(sp);
                }
                continue;
            }
            in_block_scalar = false;
            block_base_indent = None;
        }
        let cleaned = super::yaml::strip_inline_comment(&line);
        if cleaned.contains(':') {
            let after_c = strip_ws(cleaned.split_once(':').map(|(_, b)| b).unwrap_or(""));
            if is_block_scalar_header(&after_c) {
                in_block_scalar = true;
                block_parent_indent = line.chars().take_while(|c| *c == ' ').count();
                let digit = super::yaml::extract_block_header_indent_digit(&after_c);
                block_base_indent = digit.map(|d| block_parent_indent + d);
            }
        }

        let colon_idx = super::fallback::matches_top_level_key(&line, key);
        if colon_idx >= 0 {
            start_line = Some(i);
            let ci = colon_idx as usize;
            let after = strip_ws(&sub_chars(&cleaned, ci + 1, char_len(&cleaned)));
            let mut flow_balance: i32 = 0;
            if after.starts_with('[') || after.starts_with('{') {
                flow_balance = super::yaml::flow_bracket_balance(&after)
                    .map(|v| v as i32)
                    .unwrap_or(0);
            }
            let mut j = i + 1;
            while j < lines.len() {
                let j_line = &lines[j];
                let j_stripped = strip_ws(j_line);
                if flow_balance > 0 {
                    let joined: Vec<String> = lines[i..=j]
                        .iter()
                        .map(|ln| super::yaml::strip_inline_comment(ln))
                        .collect();
                    flow_balance = super::yaml::flow_bracket_balance(&joined.join(" "))
                        .map(|v| v as i32)
                        .unwrap_or(0);
                    j += 1;
                    continue;
                }
                if j_stripped.is_empty() || j_stripped.starts_with('#') {
                    if j_stripped.starts_with('#') && !starts_any(j_line, &[" ", "\t"]) {
                        break;
                    }
                    let mut k = j + 1;
                    while k < lines.len() && strip_ws(&lines[k]).is_empty() {
                        k += 1;
                    }
                    if k < lines.len()
                        && (starts_any(&lines[k], &[" ", "\t"])
                            || strip_ws(&lines[k]) == "-"
                            || strip_ws(&lines[k]).starts_with("- "))
                    {
                        j += 1;
                        continue;
                    }
                    break;
                }
                if starts_any(j_line, &[" ", "\t"])
                    || j_stripped == "-"
                    || j_stripped.starts_with("- ")
                {
                    j += 1;
                    continue;
                }
                break;
            }
            end_line = j;
            break;
        }
    }

    let repl_lines = py_lines(replacement_block);
    let new_lines: Vec<String> = if let Some(start) = start_line {
        let mut n: Vec<String> = lines[..start].to_vec();
        n.extend(repl_lines);
        n.extend(lines[end_line..].iter().cloned());
        n
    } else {
        while lines.last().is_some_and(|l| strip_ws(l).is_empty()) {
            lines.pop();
        }
        lines.extend(repl_lines);
        lines
    };
    new_lines.join(nl)
}

fn derive_unique_source_id(
    resource_str: &str,
    used_ids: &mut std::collections::HashSet<String>,
    index: usize,
) -> String {
    let mut cleaned = strip_ws(resource_str);
    if cleaned.starts_with("[[") && cleaned.ends_with("]]") {
        let ccs = chars(&cleaned);
        let inner = sub_chars(&cleaned, 2, ccs.len() - 2);
        cleaned = strip_ws(inner.split_once('|').map(|(a, _)| a).unwrap_or(&inner));
    }
    if let Some(rest) = strip_scheme_prefix(&cleaned) {
        cleaned = rest;
    }
    let before_q = cleaned.split_once('?').map(|(a, _)| a).unwrap_or(&cleaned);
    let before_h = before_q.split_once('#').map(|(a, _)| a).unwrap_or(before_q);
    cleaned = before_h.trim_end_matches('/').to_string();
    let parts: Vec<&str> = cleaned.split('/').filter(|p| !p.is_empty()).collect();
    let mut candidate_raw = if let Some(last) = parts.last() {
        (*last).to_string()
    } else {
        format!("src-{}", index + 1)
    };
    let exts = [
        "md", "pptx", "pdf", "docx", "xlsx", "html", "mhtml", "txt", "json", "yaml", "yml", "csv",
    ];
    let lower = candidate_raw.to_lowercase();
    for ext in exts {
        let suffix = format!(".{ext}");
        if lower.ends_with(&suffix) {
            let keep = char_len(&candidate_raw) - (ext.chars().count() + 1);
            candidate_raw = sub_chars(&candidate_raw, 0, keep);
            break;
        }
    }
    let lower = candidate_raw.to_lowercase();
    let mut slug = String::new();
    for ch in lower.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug = slug.trim_matches('-').to_string();
    let first_is_digit = slug.chars().next().is_some_and(|c| c.is_ascii_digit());
    if slug.is_empty()
        || first_is_digit
        || matches!(
            slug.as_str(),
            "null" | "true" | "false" | "yes" | "no" | "on" | "off" | "y" | "n"
        )
    {
        slug = if slug.is_empty() {
            format!("src-{}", index + 1)
        } else {
            format!("src-{slug}")
        };
    }
    slug = sub_chars(&slug, 0, char_len(&slug).min(32));
    slug = slug.trim_end_matches('-').to_string();
    let base_slug = slug.clone();
    let mut counter = 2;
    while used_ids.contains(&slug) {
        slug = format!("{base_slug}-{counter}");
        counter += 1;
    }
    used_ids.insert(slug.clone());
    slug
}

fn strip_scheme_prefix(s: &str) -> Option<String> {
    if !has_path_scheme(s) {
        return None;
    }
    let cs = chars(s);
    let mut i = 0;
    while i < cs.len() && cs[i] != ':' {
        i += 1;
    }
    if i + 2 < cs.len() && cs[i + 1] == '/' && cs[i + 2] == '/' {
        Some(cs[i + 3..].iter().collect())
    } else {
        Some(cs[i + 1..].iter().collect())
    }
}

pub fn migrate_legacy_sources_public(content: String, use_pyyaml: bool) -> Result<Value, String> {
    let (bom, text) = bom_prefix(&content);
    let Some(m) = match_frontmatter(text) else {
        return Ok(json!({"$tuple": [content, false]}));
    };
    let nl = m.nl.clone();
    let yaml_text = m.group2.clone().unwrap_or_default();
    let close_nl = m.close_nl.clone();
    let body = m.body.clone();

    let fm = match parse_frontmatter_raw(&yaml_text, true, use_pyyaml) {
        Ok(v) => v,
        Err(_) => return Ok(json!({"$tuple": [content, false]})),
    };
    let Some(fmap) = as_dict(&fm) else {
        return Ok(json!({"$tuple": [content, false]}));
    };
    let raw_sources = get(fmap, "sources");
    let Value::Array(items) = &raw_sources else {
        return Ok(json!({"$tuple": [content, false]}));
    };
    let has_legacy_str = items
        .iter()
        .any(|item| matches!(item, Value::String(s) if !strip_ws(s).is_empty()));
    if !has_legacy_str {
        return Ok(json!({"$tuple": [content, false]}));
    }
    let mut used_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    for item in items {
        if let Some(imap) = as_dict(item)
            && let Value::String(id) = get(imap, "id")
        {
            let sid = strip_ws(&id);
            if !sid.is_empty() {
                used_ids.insert(sid);
            }
        }
    }
    let mut migrated_items: Vec<Value> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if let Value::String(s) = item {
            let res = strip_ws(s);
            if res.is_empty() {
                continue;
            }
            let sid = derive_unique_source_id(&res, &mut used_ids, idx);
            migrated_items.push(object(vec![
                ("id", Value::String(sid)),
                ("resource", Value::String(res)),
            ]));
        } else if let Some(imap) = as_dict(item) {
            migrated_items.push(Value::Object(imap.clone()));
        }
    }

    let mut block_lines = vec!["sources:".to_string()];
    for entry in &migrated_items {
        let Some(emap) = as_dict(entry) else {
            continue;
        };
        let mut first_kv = true;
        let mut ordered_keys: Vec<String> = Vec::new();
        for preferred in ["id", "resource"] {
            if emap.contains_key(preferred) {
                ordered_keys.push(preferred.to_string());
            }
        }
        for k in emap.keys() {
            if !ordered_keys.contains(k) {
                ordered_keys.push(k.clone());
            }
        }
        for k in ordered_keys {
            let val = get(emap, &k);
            let formatted_v = format_yaml_value(&val);
            let prefix = if first_kv { "  - " } else { "    " };
            block_lines.push(format!("{prefix}{k}: {formatted_v}"));
            first_kv = false;
        }
    }
    let new_yaml = replace_top_level_key_block(&yaml_text, "sources", &block_lines.join(&nl), &nl);
    if new_yaml == yaml_text {
        return Ok(json!({"$tuple": [content, false]}));
    }
    let new_content = format!("{bom}---{nl}{new_yaml}{nl}---{close_nl}{body}");
    Ok(json!({"$tuple": [new_content, true]}))
}

fn fmt_stamp_time(d: &UtcDt) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        d.year, d.month, d.day, d.hour, d.minute, d.second
    )
}

pub fn stamp_human_verification_public(
    content: String,
    actor: String,
    at_iso: Option<String>,
    use_pyyaml: bool,
) -> Result<String, String> {
    let _ = use_pyyaml;
    let stamp = |msg: String| -> String { format!("OKFParseError: {msg}") };
    if has_control_char(&actor) {
        return Err(stamp(format!(
            "Invalid control or newline character in verification actor: {}",
            py_repr_owned(&actor)
        )));
    }
    let mut clean_actor = strip_ws(&actor);
    if clean_actor.is_empty() {
        return Err(stamp(
            "Human verification actor cannot be empty".to_string(),
        ));
    }
    if clean_actor.contains(':') && !clean_actor.starts_with("human:") {
        return Err(stamp(format!(
            "Human verification actor must use 'human:<id>' namespace, got {}",
            py_repr_owned(&actor)
        )));
    }
    if !clean_actor.starts_with("human:") {
        clean_actor = format!("human:{clean_actor}");
    }
    let human_id = strip_ws(&sub_chars(&clean_actor, 6, char_len(&clean_actor)));
    if human_id.is_empty() {
        return Err(stamp(
            "Human verification actor ID after 'human:' cannot be empty".to_string(),
        ));
    }
    if !is_human_id(&human_id) {
        return Err(stamp(format!(
            "Invalid characters in human verification actor ID: {}",
            py_repr_owned(&human_id)
        )));
    }
    clean_actor = format!("human:{human_id}");

    let timestamp = match at_iso {
        None => fmt_stamp_time(&UtcDt::now_utc()),
        Some(raw) => {
            if has_control_char(&raw) {
                return Err(stamp(format!(
                    "Invalid ISO-8601 verification timestamp: {}",
                    py_repr_owned(&raw)
                )));
            }
            let ts = strip_ws(&raw);
            if parse_dt_value(&Value::String(ts.clone()), false).is_none() {
                return Err(stamp(format!(
                    "Invalid ISO-8601 verification timestamp: {}",
                    py_repr_owned(&raw)
                )));
            }
            ts
        }
    };

    let (bom, text) = bom_prefix(&content);
    let Some(m) = match_frontmatter(text) else {
        return Err(stamp(
            "Cannot stamp human verification on document without valid YAML frontmatter"
                .to_string(),
        ));
    };
    let nl = m.nl;
    let yaml_text = m.group2.unwrap_or_default();
    let close_nl = m.close_nl;
    let body = m.body;

    let fm = parse_frontmatter_raw(&yaml_text, true, true).map_err(stamp)?;
    let fmap = as_dict(&fm).cloned().unwrap_or_default();
    let existing = normalize_verified_list(&get(&fmap, "verified"));
    let mut updated_list: Vec<Value> = Vec::new();
    let mut matched = false;
    for entry in existing {
        let Some(emap) = as_dict(&entry) else {
            continue;
        };
        let mut entry_copy = emap.clone();
        let by_text = strip_ws(&value_str(&get_or_empty_str(emap, "by")));
        if by_text == clean_actor {
            entry_copy.insert("by".to_string(), Value::String(clean_actor.clone()));
            entry_copy.insert("at".to_string(), Value::String(timestamp.clone()));
            matched = true;
        }
        updated_list.push(Value::Object(entry_copy));
    }
    if !matched {
        updated_list.push(object(vec![
            ("by", Value::String(clean_actor)),
            ("at", Value::String(timestamp)),
        ]));
    }
    let mut block_lines = vec!["verified:".to_string()];
    for entry in &updated_list {
        let Some(emap) = as_dict(entry) else {
            continue;
        };
        let mut first_kv = true;
        let mut ordered_keys: Vec<String> = Vec::new();
        for preferred in ["by", "at"] {
            if emap.contains_key(preferred) {
                ordered_keys.push(preferred.to_string());
            }
        }
        for k in emap.keys() {
            if !ordered_keys.contains(k) {
                ordered_keys.push(k.clone());
            }
        }
        for k in ordered_keys {
            let val = get(emap, &k);
            let formatted_v = format_yaml_value(&val);
            let prefix = if first_kv { "  - " } else { "    " };
            block_lines.push(format!("{prefix}{k}: {formatted_v}"));
            first_kv = false;
        }
    }
    let new_yaml = replace_top_level_key_block(&yaml_text, "verified", &block_lines.join(&nl), &nl);
    Ok(format!("{bom}---{nl}{new_yaml}{nl}---{close_nl}{body}"))
}
