//! Values, strings, and YAML token helpers shared by the port modules.

use kc_vault_shared::pypath::py_type_name;
use kc_vault_shared::pystr::{py_float_repr, py_repr, py_repr_str, py_str, py_truthy};
use kc_vault_shared::pytext::{is_py_space, py_lstrip, py_splitlines, py_strip};
use serde_json::{Map, Value, json};

pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

pub fn sub_chars(s: &str, start: usize, end: usize) -> String {
    s.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

pub fn char_len(s: &str) -> usize {
    s.chars().count()
}

pub fn strip_ws(s: &str) -> String {
    py_strip(s).to_string()
}

pub fn lstrip_sp_tab(s: &str) -> &str {
    s.trim_start_matches([' ', '\t'])
}

pub fn rstrip_sp_tab(s: &str) -> &str {
    s.trim_end_matches([' ', '\t'])
}

pub fn lstrip_ws(s: &str) -> &str {
    py_lstrip(s)
}

pub fn py_lines(s: &str) -> Vec<String> {
    py_splitlines(s)
}

pub fn is_num_marker(v: &Value) -> bool {
    if let Value::Object(o) = v
        && o.len() == 1
        && let Some(Value::String(kind)) = o.get("$num")
    {
        return matches!(kind.as_str(), "Infinity" | "-Infinity" | "NaN" | "-0");
    }
    false
}

pub fn is_dict(v: &Value) -> bool {
    matches!(v, Value::Object(_)) && !is_num_marker(v)
}

pub fn is_list(v: &Value) -> bool {
    matches!(v, Value::Array(_))
}

pub fn as_dict(v: &Value) -> Option<&Map<String, Value>> {
    match v {
        Value::Object(o) if !is_num_marker(v) => Some(o),
        _ => None,
    }
}

pub fn value_type_name(v: &Value) -> String {
    if is_num_marker(v) && !matches!(v.get("$num"), Some(Value::String(s)) if s == "-0") {
        return "float".to_string();
    }
    py_type_name(v)
}

pub fn value_str(v: &Value) -> String {
    if is_num_marker(v) {
        return match v.get("$num").and_then(Value::as_str) {
            Some("Infinity") => "inf".to_string(),
            Some("-Infinity") => "-inf".to_string(),
            Some("NaN") => "nan".to_string(),
            _ => "-0.0".to_string(),
        };
    }
    py_str(v)
}

pub fn value_repr(v: &Value) -> String {
    if is_num_marker(v) {
        return value_str(v);
    }
    py_repr(v)
}

pub fn truthy(v: &Value) -> bool {
    if is_num_marker(v) {
        return matches!(
            v.get("$num").and_then(Value::as_str),
            Some("Infinity" | "-Infinity") | Some("NaN")
        );
    }
    py_truthy(v)
}

pub fn str_or_empty(v: &Value) -> String {
    if truthy(v) {
        value_str(v)
    } else {
        String::new()
    }
}

pub fn get(map: &Map<String, Value>, key: &str) -> Value {
    map.get(key).cloned().unwrap_or(Value::Null)
}

pub fn get_or_empty_str(map: &Map<String, Value>, key: &str) -> Value {
    map.get(key)
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()))
}

pub fn object(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

pub fn string_array(items: Vec<String>) -> Value {
    Value::Array(items.into_iter().map(Value::String).collect())
}

pub fn float_inf(negative: bool) -> Value {
    json!({"$num": if negative { "-Infinity" } else { "Infinity" }})
}

pub fn py_repr_owned(s: &str) -> String {
    py_repr_str(s)
}

pub fn py_float_str(x: f64) -> String {
    py_float_repr(x)
}

pub fn eq_empty_str_or_list(v: &Value) -> bool {
    match v {
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        _ => false,
    }
}

pub fn eq_empty_str(v: &Value) -> bool {
    matches!(v, Value::String(s) if s.is_empty())
}

pub fn in_none_empty_str(v: &Value) -> bool {
    matches!(v, Value::Null) || eq_empty_str(v)
}

pub fn in_none_empty_str_or_list(v: &Value) -> bool {
    matches!(v, Value::Null) || eq_empty_str_or_list(v)
}

pub fn strip_chars(s: &str, set: &[char]) -> String {
    s.trim_matches(|c| set.contains(&c)).to_string()
}

pub fn strip_quotes(s: &str, quote: char) -> String {
    s.trim_matches(quote).to_string()
}

pub fn strip_flow_chars_ws(s: &str) -> String {
    s.trim_matches(|c| matches!(c, '[' | ']' | ' ' | '\t' | '\r' | '\n'))
        .to_string()
}

/// `s.startswith((...))` for a list of literal prefixes.
pub fn starts_any(s: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|p| s.starts_with(p))
}

pub fn ends_any(s: &str, suffixes: &[&str]) -> bool {
    suffixes.iter().any(|p| s.ends_with(p))
}

/// Match the explicit tag prefix `^![^\s,\[\]\{\}]*[ \t]*(.*)$` (DOTALL).
pub fn parse_tag(s: &str) -> Option<(String, String)> {
    if !s.starts_with('!') {
        return None;
    }
    let cs = chars(s);
    let mut i = 1;
    while i < cs.len() {
        let c = cs[i];
        if is_py_space(c) || matches!(c, ',' | '[' | ']' | '{' | '}') {
            break;
        }
        i += 1;
    }
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    let rest: String = cs[i..].iter().collect();
    let tag_tok: String = cs[..i].iter().collect();
    Some((strip_ws(&tag_tok), rest))
}

/// Match `^(?:&[A-Za-z0-9_-]+|![^\s,\[\]\{\}]*)[ \t]*(.*)$` and return the rest.
pub fn strip_one_node_property(s: &str) -> Option<String> {
    let cs = chars(s);
    if cs.is_empty() {
        return None;
    }
    let mut i;
    if cs[0] == '&' {
        i = 1;
        let start = i;
        while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '_' || cs[i] == '-') {
            i += 1;
        }
        if i == start {
            return None;
        }
    } else if cs[0] == '!' {
        i = 1;
        while i < cs.len() {
            let c = cs[i];
            if is_py_space(c) || matches!(c, ',' | '[' | ']' | '{' | '}') {
                break;
            }
            i += 1;
        }
    } else {
        return None;
    }
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    Some(cs[i..].iter().collect())
}

/// `_strip_yaml_node_properties`.
pub fn strip_node_properties(s: &str) -> String {
    let mut out = strip_ws(s);
    loop {
        if out.is_empty() {
            break;
        }
        match strip_one_node_property(&out) {
            Some(rest) => out = strip_ws(&rest),
            None => break,
        }
    }
    out
}

/// Match `^(?:&[A-Za-z0-9_-]+|![^\s,\[\]\{\}]+)` for flow item properties.
pub fn parse_flow_property(s: &str) -> Option<String> {
    let cs = chars(s);
    if cs.is_empty() {
        return None;
    }
    let mut i;
    if cs[0] == '&' {
        i = 1;
        let start = i;
        while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '_' || cs[i] == '-') {
            i += 1;
        }
        if i == start {
            return None;
        }
    } else if cs[0] == '!' {
        i = 1;
        let start = i;
        while i < cs.len() {
            let c = cs[i];
            if is_py_space(c) || matches!(c, ',' | '[' | ']' | '{' | '}') {
                break;
            }
            i += 1;
        }
        if i == start {
            return None;
        }
    } else {
        return None;
    }
    Some(cs[..i].iter().collect())
}

/// `_BLOCK_SCALAR_HEADER_RE`.
pub fn is_block_scalar_header(s: &str) -> bool {
    let cs = chars(s);
    if cs.is_empty() || (cs[0] != '|' && cs[0] != '>') {
        return false;
    }
    let rest = &cs[1..];
    if rest.len() == 1 && (rest[0] == '-' || rest[0] == '+') {
        return true;
    }
    if rest.len() == 2 && (rest[0] == '-' || rest[0] == '+') && ('1'..='9').contains(&rest[1]) {
        return true;
    }
    if !rest.is_empty()
        && ('1'..='9').contains(&rest[0])
        && rest[1..].iter().all(|c| *c == '-' || *c == '+')
    {
        return true;
    }
    rest.iter().all(|c| c.is_ascii_digit())
}

/// `_INT_RE`: `^[+-]?(?:0|[1-9][0-9]*)$`.
pub fn is_int_literal(s: &str) -> bool {
    let cs = chars(s);
    let mut i = 0;
    if i < cs.len() && (cs[i] == '+' || cs[i] == '-') {
        i += 1;
    }
    if i >= cs.len() {
        return false;
    }
    if cs[i] == '0' {
        return i + 1 == cs.len();
    }
    if !('1'..='9').contains(&cs[i]) {
        return false;
    }
    i += 1;
    while i < cs.len() {
        if !cs[i].is_ascii_digit() {
            return false;
        }
        i += 1;
    }
    true
}

/// `_HEX_INT_RE`: `^[+-]?0[xX][0-9a-fA-F]+$`.
pub fn is_hex_int_literal(s: &str) -> bool {
    let cs = chars(s);
    let mut i = 0;
    if i < cs.len() && (cs[i] == '+' || cs[i] == '-') {
        i += 1;
    }
    if i + 1 >= cs.len() || cs[i] != '0' || (cs[i + 1] != 'x' && cs[i + 1] != 'X') {
        return false;
    }
    i += 2;
    let start = i;
    while i < cs.len() && cs[i].is_ascii_hexdigit() {
        i += 1;
    }
    i > start && i == cs.len()
}

/// `_FLOAT_RE`: `^[+-]?(?:[0-9]+\.[0-9]*|\.[0-9]+)(?:[eE][+-][0-9]+)?$`.
pub fn is_float_literal(s: &str) -> bool {
    let cs = chars(s);
    let mut i = 0;
    if i < cs.len() && (cs[i] == '+' || cs[i] == '-') {
        i += 1;
    }
    let int_start = i;
    while i < cs.len() && cs[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = i - int_start;
    if i < cs.len() && cs[i] == '.' {
        i += 1;
    } else {
        return false;
    }
    let frac_start = i;
    while i < cs.len() && cs[i].is_ascii_digit() {
        i += 1;
    }
    let frac_digits = i - frac_start;
    if int_digits == 0 && frac_digits == 0 {
        return false;
    }
    if i < cs.len() && (cs[i] == 'e' || cs[i] == 'E') {
        i += 1;
        if i >= cs.len() || (cs[i] != '+' && cs[i] != '-') {
            return false;
        }
        i += 1;
        let exp_start = i;
        while i < cs.len() && cs[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return false;
        }
    }
    i == cs.len()
}

/// `_PATH_SCHEME_RE`: `^[a-zA-Z][a-zA-Z0-9+.-]*:`.
pub fn has_path_scheme(s: &str) -> bool {
    let cs = chars(s);
    if cs.is_empty() || !cs[0].is_ascii_alphabetic() {
        return false;
    }
    let mut i = 1;
    while i < cs.len() && (cs[i].is_ascii_alphanumeric() || matches!(cs[i], '+' | '.' | '-')) {
        i += 1;
    }
    i < cs.len() && cs[i] == ':'
}

/// `_HUMAN_ID_RE`: `^[A-Za-z0-9._@-]+$`.
pub fn is_human_id(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '@' | '-'))
}

/// `_ACTOR_RE`: `^([^\s/:]+/\S+|[A-Za-z][A-Za-z0-9+.-]*:\S+)$`.
pub fn is_actor_shape(s: &str) -> bool {
    let cs = chars(s);
    if cs.is_empty() {
        return false;
    }
    // Alternative 1: [^\s/:]+/\S+
    let mut i = 0;
    while i < cs.len() && !is_py_space(cs[i]) && cs[i] != '/' && cs[i] != ':' {
        i += 1;
    }
    if i > 0 && i < cs.len() && cs[i] == '/' {
        let rest = &cs[i + 1..];
        if !rest.is_empty() && rest.iter().all(|c| !is_py_space(*c)) {
            return true;
        }
    }
    // Alternative 2: [A-Za-z][A-Za-z0-9+.-]*:\S+
    if cs[0].is_ascii_alphabetic() {
        let mut i = 1;
        while i < cs.len() && (cs[i].is_ascii_alphanumeric() || matches!(cs[i], '+' | '.' | '-')) {
            i += 1;
        }
        if i < cs.len() && cs[i] == ':' {
            let rest = &cs[i + 1..];
            if !rest.is_empty() && rest.iter().all(|c| !is_py_space(*c)) {
                return true;
            }
        }
    }
    false
}

/// `_ATX_HEADING_RE.match(line)` -> `(depth, content)`.
pub fn atx_heading(line: &str) -> Option<(usize, String)> {
    let cs = chars(line);
    let mut i = 0;
    while i < cs.len() && i < 3 && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    // The lookahead `[ \t]{0,3}` is bounded; a fourth space means no match.
    if i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        return None;
    }
    let hash_start = i;
    while i < cs.len() && cs[i] == '#' {
        i += 1;
    }
    let depth = i - hash_start;
    if depth == 0 || depth > 6 {
        return None;
    }
    let space_start = i;
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    if i == space_start || i == cs.len() && space_start == cs.len() {
        return None;
    }
    if i == space_start {
        return None;
    }
    // group 2 captures up to trailing spaces/tabs, hashes, spaces/tabs.
    let mut content: Vec<char> = cs[i..].to_vec();
    while content.last().is_some_and(|c| *c == ' ' || *c == '\t') {
        content.pop();
    }
    while content.last() == Some(&'#') {
        content.pop();
    }
    while content.last().is_some_and(|c| *c == ' ' || *c == '\t') {
        content.pop();
    }
    Some((depth, content.into_iter().collect()))
}

/// `_FENCE_LINE_RE.match(line)` -> `(marker, tail)`.
pub fn fence_line(line: &str) -> Option<(String, String)> {
    let cs = chars(line);
    let mut i = 0;
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    loop {
        if i < cs.len() && cs[i] == '>' {
            i += 1;
            while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
                i += 1;
            }
        } else {
            break;
        }
    }
    if i >= cs.len() || (cs[i] != '`' && cs[i] != '~') {
        return None;
    }
    let ch = cs[i];
    let start = i;
    while i < cs.len() && cs[i] == ch {
        i += 1;
    }
    if i - start < 3 {
        return None;
    }
    let marker: String = cs[start..i].iter().collect();
    let tail: String = cs[i..].iter().collect();
    Some((marker, tail))
}

/// Runs of backticks as `(start, end, len)` character offsets.
pub fn backtick_runs(line: &str) -> Vec<(usize, usize, usize)> {
    let cs = chars(line);
    let mut runs = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '`' {
            let start = i;
            while i < cs.len() && cs[i] == '`' {
                i += 1;
            }
            runs.push((start, i, i - start));
        } else {
            i += 1;
        }
    }
    runs
}

/// `re.findall(r"\*([A-Za-z0-9_-]+)", s)`.
pub fn find_star_refs(s: &str) -> Vec<String> {
    let cs = chars(s);
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '*' {
            let start = i + 1;
            let mut j = start;
            while j < cs.len() && (cs[j].is_ascii_alphanumeric() || cs[j] == '_' || cs[j] == '-') {
                j += 1;
            }
            if j > start {
                out.push(cs[start..j].iter().collect());
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Anchor definitions with their match positions.
pub fn find_anchor_defs(line: &str) -> Vec<(usize, usize, String)> {
    let cs = chars(line);
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let prev_ok =
            i == 0 || is_py_space(cs[i - 1]) || matches!(cs[i - 1], ':' | '[' | ',' | '{');
        if prev_ok && i + 1 < cs.len() && cs[i + 1] == '&' {
            let amp = i + 1;
            let start = amp + 1;
            let mut j = start;
            while j < cs.len() && (cs[j].is_ascii_alphanumeric() || cs[j] == '_' || cs[j] == '-') {
                j += 1;
            }
            if j > start {
                let name: String = cs[start..j].iter().collect();
                let mut end = j;
                while end < cs.len() && (cs[end] == ' ' || cs[end] == '\t') {
                    end += 1;
                }
                out.push((amp, end, name));
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// `_DEEP_BRACKET_RE.search(text)`.
pub fn deep_bracket_search(text: &str) -> bool {
    let cs = chars(text);
    for open in ['[', '{'] {
        let mut i = 0;
        while i < cs.len() {
            if cs[i] == open {
                let mut j = i;
                let mut count = 0;
                while count < 65 {
                    if j >= cs.len() || cs[j] != open {
                        break;
                    }
                    count += 1;
                    j += 1;
                    while j < cs.len() && is_py_space(cs[j]) {
                        j += 1;
                    }
                }
                if count == 65 {
                    return true;
                }
            }
            i += 1;
        }
    }
    false
}

/// `re.search(r"(?:^|[\s,\[\{:])\*[A-Za-z0-9_-]+", text) is not None`.
pub fn search_star_alias(text: &str) -> bool {
    let cs = chars(text);
    for i in 0..cs.len() {
        if cs[i] == '*' {
            let prev_ok =
                i == 0 || is_py_space(cs[i - 1]) || matches!(cs[i - 1], ',' | '[' | '{' | ':');
            let next_ok = i + 1 < cs.len()
                && (cs[i + 1].is_ascii_alphanumeric() || cs[i + 1] == '_' || cs[i + 1] == '-');
            if prev_ok && next_ok {
                return true;
            }
        }
    }
    false
}

/// `_FOOTNOTE_DEF_RE` captures `(id)` with match iteration.
pub fn footnote_defs(text: &str) -> Vec<(usize, String)> {
    let cs = chars(text);
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let at_line_start = i == 0 || cs[i - 1] == '\n' || cs[i - 1] == '\r';
        if at_line_start {
            let mut j = i;
            while j < cs.len() && (cs[j] == ' ' || cs[j] == '\t') {
                j += 1;
            }
            if j + 3 < cs.len() && cs[j] == '[' && cs[j + 1] == '^' {
                let start = j + 2;
                let mut k = start;
                while k < cs.len() && cs[k] != ']' && !is_py_space(cs[k]) {
                    k += 1;
                }
                if k > start && k + 1 < cs.len() && cs[k] == ']' && cs[k + 1] == ':' {
                    let id: String = cs[start..k].iter().collect();
                    out.push((i, id));
                    i = k + 2;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

/// `_FOOTNOTE_REF_RE` captures `(id)` for `[^id]` not followed by a colon.
pub fn footnote_refs(text: &str) -> Vec<String> {
    let cs = chars(text);
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '[' && i + 2 < cs.len() && cs[i + 1] == '^' {
            let start = i + 2;
            let mut j = start;
            while j < cs.len() && cs[j] != ']' && !is_py_space(cs[j]) {
                j += 1;
            }
            if j > start && j < cs.len() && cs[j] == ']' {
                let after = cs.get(j + 1);
                if after != Some(&':') {
                    out.push(cs[start..j].iter().collect());
                    i = j + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

/// `_COMPUTATION_HEADING_RE.search(text)`.
pub fn search_computation_heading(text: &str) -> bool {
    let cs = chars(text);
    for i in 0..cs.len() {
        let at_line_start = i == 0 || cs[i - 1] == '\n' || cs[i - 1] == '\r';
        if !at_line_start {
            continue;
        }
        let mut j = i;
        let start_spaces = j;
        while j < cs.len() && j - start_spaces < 3 && (cs[j] == ' ' || cs[j] == '\t') {
            j += 1;
        }
        let hash_start = j;
        while j < cs.len() && cs[j] == '#' {
            j += 1;
        }
        let depth = j - hash_start;
        if depth == 0 || depth > 6 {
            continue;
        }
        let space_start = j;
        while j < cs.len() && (cs[j] == ' ' || cs[j] == '\t') {
            j += 1;
        }
        if j == space_start {
            continue;
        }
        let word = "Computation";
        let wcs: Vec<char> = word.chars().collect();
        if j + wcs.len() <= cs.len() && cs[j..j + wcs.len()] == wcs[..] {
            let after = cs.get(j + wcs.len());
            let boundary = match after {
                None => true,
                Some(c) => !(*c == '_' || c.is_alphanumeric()),
            };
            if boundary {
                return true;
            }
        }
    }
    false
}

/// `re.match(r"\s", val_s)`.
pub fn has_any_space(s: &str) -> bool {
    s.chars().any(is_py_space)
}
