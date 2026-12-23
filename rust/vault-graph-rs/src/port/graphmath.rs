#![forbid(unsafe_code)]
//! Pure-Python-compatible slice ported from `scripts/vault_graph.py`
//! (graph math and classification helpers).
//!
//! Every public entry point mirrors the Python function of the same name,
//! including Python's value formatting, rounding, takeover semantics and
//! error messages for the handled inputs.

use serde_json::{Map, Number, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// The Python literal `6.2831853` used in `deterministic_initial_coords`
/// (intentionally not `std::f64::consts::TAU`).
#[allow(clippy::approx_constant)]
const PY_TWO_PI_APPROX: f64 = 6.2831853;

// ---------------------------------------------------------------------------
// Python-compatibility helpers
// ---------------------------------------------------------------------------

/// Python's `Py_UNICODE_ISSPACE` / `str.strip()` whitespace set.
fn py_is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n'
            | '\u{0b}'
            | '\u{0c}'
            | '\r'
            | ' '
            | '\u{1c}'
            | '\u{1d}'
            | '\u{1e}'
            | '\u{1f}'
            | '\u{85}'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
    )
}

fn py_strip(s: &str) -> &str {
    s.trim_matches(py_is_space)
}

fn is_cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase()
}

/// Approximation of Unicode `Case_Ignorable` (used only for final sigma).
fn is_case_ignorable(c: char) -> bool {
    matches!(
        c,
        '\'' | '.'
            | ':'
            | '^'
            | '`'
            | '\u{00a8}'
            | '\u{00ad}'
            | '\u{00af}'
            | '\u{00b4}'
            | '\u{00b7}'
            | '\u{00b8}'
            | '\u{02b9}'
            | '\u{0387}'
            | '\u{0559}'
            | '\u{05f4}'
            | '\u{2019}'
            | '\u{2024}'
            | '\u{2027}'
            | '\u{fe13}'
            | '\u{fe55}'
            | '\u{ff07}'
            | '\u{ff0e}'
            | '\u{ff1a}'
            | '\u{ff3e}'
            | '\u{ff40}'
            | '\u{ff70}'
    )
}

/// Python `str.lower()` (including the Greek capital sigma final-sigma rule).
pub(crate) fn py_lower(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        if c == '\u{3a3}' {
            // final sigma iff preceded (skipping case-ignorable) by cased and
            // not followed (skipping case-ignorable) by cased.
            let mut prev_cased = false;
            let mut j = i;
            while j > 0 {
                j -= 1;
                let p = chars[j];
                if is_case_ignorable(p) {
                    continue;
                }
                prev_cased = is_cased(p);
                break;
            }
            let mut next_cased = false;
            let mut k = i + 1;
            while k < chars.len() {
                let n = chars[k];
                if is_case_ignorable(n) {
                    k += 1;
                    continue;
                }
                next_cased = is_cased(n);
                break;
            }
            if prev_cased && !next_cased {
                out.push('\u{3c2}');
            } else {
                out.push('\u{3c3}');
            }
        } else {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

/// Python `str.upper()`.
pub(crate) fn py_upper(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        for uc in c.to_uppercase() {
            out.push(uc);
        }
    }
    out
}

/// Exact decimal significant digits (no trailing zeros) and first-digit
/// exponent K of a finite non-zero `x >= 0`.
fn exact_decimal(x_abs: f64) -> (Vec<u8>, i32) {
    let s = format!("{:.*e}", 768usize, x_abs);
    let (mant, exp_str) = match s.split_once('e') {
        Some((m, e)) => (m, e),
        None => return (vec![0], 0),
    };
    let k: i32 = exp_str.parse().unwrap_or(0);
    let mut digits: Vec<u8> = Vec::with_capacity(mant.len());
    for b in mant.bytes() {
        if b != b'.' {
            digits.push(b - b'0');
        }
    }
    while digits.len() > 1 && digits[digits.len() - 1] == 0 {
        digits.pop();
    }
    (digits, k)
}

/// Round exact significant digits to `keep` significant digits, ties to
/// even.  Returns the kept digits (trailing zeros trimmed) and the exponent
/// carry (0 or 1).
fn round_sig(digits: &[u8], keep: usize) -> (Vec<u8>, i32) {
    if keep == 0 || keep >= digits.len() {
        let mut d = digits.to_vec();
        while d.len() > 1 && d[d.len() - 1] == 0 {
            d.pop();
        }
        return (d, 0);
    }
    let mut kept: Vec<u8> = digits[..keep].to_vec();
    let d = digits[keep];
    let round_up = if d > 5 {
        true
    } else if d < 5 {
        false
    } else if digits.len() > keep + 1 {
        true
    } else {
        kept[keep - 1] % 2 == 1
    };
    let mut carry = 0;
    if round_up {
        let mut i = keep;
        loop {
            if i == 0 {
                kept.insert(0, 1);
                kept.pop();
                carry = 1;
                break;
            }
            i -= 1;
            if kept[i] == 9 {
                kept[i] = 0;
            } else {
                kept[i] += 1;
                break;
            }
        }
    }
    while kept.len() > 1 && kept[kept.len() - 1] == 0 {
        kept.pop();
    }
    (kept, carry)
}

fn digits_to_prefixed(digits: &[u8]) -> String {
    let mut out = String::with_capacity(digits.len() + 8);
    out.push((b'0' + digits[0]) as char);
    if digits.len() > 1 {
        out.push('.');
        for &d in &digits[1..] {
            out.push((b'0' + d) as char);
        }
    }
    out
}

/// Python's `repr(float)` (shortest round-trip digits, ties to even, and
/// Python's fixed/scientific switch at -4 <= exp10 < 16).
pub fn py_float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    if x == 0.0 {
        return if x.is_sign_negative() {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        };
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let (exact, k0) = exact_decimal(ax);
    // Shortest round-trip digit string (Python / David Gay mode 0).
    let mut chosen_digits: Vec<u8> = exact.clone();
    let mut chosen_k = k0;
    for l in 1..=17usize {
        if l < exact.len() {
            let (cand, carry) = round_sig(&exact, l);
            let cand_k = k0 + carry;
            let mut probe = digits_to_prefixed(&cand);
            probe.push('e');
            probe.push_str(&cand_k.to_string());
            if probe.parse::<f64>().map(|v| v == ax).unwrap_or(false) {
                chosen_digits = cand;
                chosen_k = cand_k;
                break;
            }
        } else {
            chosen_digits = exact.clone();
            chosen_k = k0;
            break;
        }
    }
    let d: String = chosen_digits.iter().map(|&v| (v + b'0') as char).collect();
    let e10 = chosen_k;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if (-4..16).contains(&e10) {
        if e10 >= 0 {
            let ip = e10 as usize + 1;
            if d.len() > ip {
                out.push_str(&d[..ip]);
                out.push('.');
                out.push_str(&d[ip..]);
            } else {
                out.push_str(&d);
                for _ in 0..(ip - d.len()) {
                    out.push('0');
                }
                out.push_str(".0");
            }
        } else {
            out.push_str("0.");
            for _ in 0..(-e10 - 1) {
                out.push('0');
            }
            out.push_str(&d);
        }
    } else {
        out.push_str(&d[..1]);
        if d.len() > 1 {
            out.push('.');
            out.push_str(&d[1..]);
        }
        out.push('e');
        if e10 < 0 {
            out.push('-');
        } else {
            out.push('+');
        }
        let ae = e10.unsigned_abs();
        if ae < 10 {
            out.push('0');
            out.push((b'0' + ae as u8) as char);
        } else {
            out.push_str(&ae.to_string());
        }
    }
    out
}

fn is_py_printable(c: char) -> bool {
    if c == ' ' {
        return true;
    }
    if c.is_control() {
        return false;
    }
    let cp = c as u32;
    if cp < 0x7f {
        return cp >= 0x20;
    }
    !matches!(
        cp,
        0x80..=0xa0
            | 0xad
            | 0x1680
            | 0x2000..=0x200f
            | 0x2028
            | 0x2029
            | 0x202f
            | 0x205f
            | 0x2060..=0x2064
            | 0x3000
    )
}

fn py_repr_str(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            c if c == quote => {
                out.push('\\');
                out.push(quote);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if is_py_printable(c) => out.push(c),
            c => {
                let cp = c as u32;
                if cp < 0x100 {
                    out.push_str(&format!("\\x{cp:02x}"));
                } else if cp < 0x10000 {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    out.push_str(&format!("\\U{cp:08x}"));
                }
            }
        }
    }
    out.push(quote);
    out
}

pub(crate) fn py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::Bool(b) => if *b { "True" } else { "False" }.to_string(),
        Value::Number(n) => {
            if n.is_f64() {
                py_float_repr(n.as_f64().unwrap_or(f64::NAN))
            } else if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                n.to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            let parts: Vec<String> = a.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(o) => {
            let parts: Vec<String> = o
                .iter()
                .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(v: &Value) -> String {
    match v {
        Value::String(s) => py_repr_str(s),
        _ => py_str(v),
    }
}

pub(crate) fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i != 0
            } else if let Some(u) = n.as_u64() {
                u != 0
            } else {
                n.as_f64().unwrap_or(0.0) != 0.0
            }
        }
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub(crate) fn py_type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// Python `round(float, ndigits)` for a float `x` (correctly rounded decimal
/// round, ties to even, on the exact binary value).  Returns `x` for
/// NaN/infinity/zero.  On decimal overflow (Python raises OverflowError) this
/// returns +/-infinity because the public signature cannot fail.
pub(crate) fn py_round(x: f64, ndigits: i32) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    if x == 0.0 {
        return x;
    }
    let neg = x.is_sign_negative();
    let (digits, k) = exact_decimal(x.abs());
    let n_keep: i64 = k as i64 + ndigits as i64 + 1;
    if n_keep >= digits.len() as i64 {
        return x;
    }
    let mut kept: Vec<u8>;
    let mut new_k = k;
    if n_keep <= 0 {
        let round_up = if n_keep == 0 {
            if digits[0] > 5 {
                true
            } else if digits[0] < 5 {
                false
            } else {
                digits.len() > 1
            }
        } else {
            false
        };
        if !round_up {
            return if neg { -0.0 } else { 0.0 };
        }
        kept = vec![1];
        new_k = -ndigits;
    } else {
        let (cand, carry) = round_sig(&digits, n_keep as usize);
        kept = cand;
        new_k += carry;
    }
    while kept.len() > 1 && kept[kept.len() - 1] == 0 {
        kept.pop();
    }
    let mut out = String::with_capacity(kept.len() + 16);
    if neg {
        out.push('-');
    }
    out.push_str(&digits_to_prefixed(&kept));
    out.push('e');
    out.push_str(&new_k.to_string());
    match out.parse::<f64>() {
        Ok(v) => v,
        Err(_) => {
            if neg {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }
        }
    }
}

/// `pathlib.PurePosixPath(path).name` on Unix.
pub fn py_path_name(path: &str) -> String {
    path.split('/')
        .rfind(|seg| !seg.is_empty() && *seg != ".")
        .unwrap_or("")
        .to_string()
}

/// CPython 3.12+ builtin `sum()` over floats (Neumaier compensated summation).
pub fn py_compensated_sum(values: &[f64]) -> f64 {
    let mut result: f64 = 0.0;
    let mut error: f64 = 0.0;
    for &x in values {
        let t = result + x;
        if result.abs() >= x.abs() {
            error += (result - t) + x;
        } else {
            error += (x - t) + result;
        }
        result = t;
    }
    result + error
}

/// Correctly rounded `num / den` (integer true division) for `den > 0`.
fn int_ratio_to_f64(num: i128, den: i128) -> f64 {
    debug_assert!(den > 0);
    if num == 0 {
        return 0.0;
    }
    let neg = num < 0;
    let n = num.unsigned_abs();
    let d = den as u128;
    let bn = 128 - n.leading_zeros() as i64;
    let bd = 128 - d.leading_zeros() as i64;
    let k: i64 = 55 + bd - bn;
    let (q, rem) = if k >= 0 {
        let shifted = n << (k as u32);
        (shifted / d, shifted % d)
    } else {
        let dd = d << ((-k) as u32);
        (n / dd, n % dd)
    };
    let l = 128 - q.leading_zeros() as i64;
    let t = l - 53;
    let mut lower = q >> (t as u32);
    let round_bit = (q >> ((t - 1) as u32)) & 1;
    let sticky = (q & ((1u128 << ((t - 1) as u32)) - 1)) != 0 || rem != 0;
    let mut t_eff = t;
    if round_bit == 1 && (sticky || (lower & 1) == 1) {
        lower += 1;
        if lower == (1u128 << 53) {
            lower >>= 1;
            t_eff += 1;
        }
    }
    let exp = (t_eff - k) as i32;
    let v = (lower as f64) * 2.0f64.powi(exp);
    if neg { -v } else { v }
}

fn json_float(x: f64) -> Value {
    match Number::from_f64(x) {
        Some(n) => Value::Number(n),
        None => Value::Null,
    }
}

// ---------------------------------------------------------------------------
// Ported functions
// ---------------------------------------------------------------------------

/// `discover_remote_tier_nodes()` (line 82-83): local bundle mode returns [].
pub fn discover_remote_tier_nodes() -> Result<Vec<Value>, String> {
    Ok(Vec::new())
}

const KEYWORDS: [&str; 5] = [
    "corroborates",
    "complements",
    "extends",
    "contradicts",
    "supersedes",
];

fn fold_letter(c: char) -> Option<char> {
    match c {
        'A'..='Z' => Some(c.to_ascii_lowercase()),
        'a'..='z' => Some(c),
        '\u{130}' | '\u{131}' => Some('i'),
        '\u{17f}' => Some('s'),
        _ => None,
    }
}

/// Python `(?<![A-Za-z0-9_-])\b` before the keyword: the previous character
/// must not be a word character (`\w` = alnum or '_') nor '-'.
fn boundary_ok(s: &str, pos: usize) -> bool {
    match s[..pos].chars().next_back() {
        None => true,
        Some(c) => !(c.is_alphanumeric() || c == '_' || c == '-'),
    }
}

/// Match one of the epistemic keywords case-insensitively at byte `start`.
/// Returns (end_byte_offset, uppercased matched text).
fn match_keyword(s: &str, start: usize) -> Option<(usize, String)> {
    for kw in KEYWORDS {
        let mut consumed = start;
        let mut ok = true;
        let mut it = s[start..].chars();
        for ec in kw.chars() {
            match it.next() {
                Some(c) if fold_letter(c) == Some(ec) => consumed += c.len_utf8(),
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            let matched = &s[start..consumed];
            let mut up = String::new();
            for c in matched.chars() {
                for uc in c.to_uppercase() {
                    up.push(uc);
                }
            }
            return Some((consumed, up));
        }
    }
    None
}

fn all_spaces(b: &[u8]) -> bool {
    b.iter().all(|&x| x == b' ' || x == b'\t')
}

/// Search for either the PREFIX or the COMPLETE inline epistemic pattern.
fn search_epistemic(s: &str, complete: bool) -> Option<String> {
    let end_limit = if s.ends_with('\n') {
        s.len() - 1
    } else {
        s.len()
    };
    let bytes_all = s.as_bytes();
    for (pos, _c) in s.char_indices() {
        if pos >= end_limit {
            break;
        }
        if !boundary_ok(s, pos) {
            continue;
        }
        let (kw_end, matched) = match match_keyword(s, pos) {
            Some(v) => v,
            None => continue,
        };
        // `[ \t]{0,32}::`
        let mut p = kw_end;
        let mut cnt = 0;
        while p < end_limit && cnt < 32 && (bytes_all[p] == b' ' || bytes_all[p] == b'\t') {
            p += 1;
            cnt += 1;
        }
        if p + 2 > end_limit || &bytes_all[p..p + 2] != b"::" {
            continue;
        }
        p += 2;
        let b = &bytes_all[p..end_limit];
        if !complete {
            // alt: [ \t]{0,32}$  or  [ \t]{0,32}\[\[[ \t]{0,32}$
            if b.len() <= 32 && all_spaces(b) {
                return Some(matched);
            }
            let mut i = 0;
            let mut c1 = 0;
            while i < b.len() && c1 < 32 && (b[i] == b' ' || b[i] == b'\t') {
                i += 1;
                c1 += 1;
            }
            if i + 2 <= b.len() && b[i] == b'[' && b[i + 1] == b'[' {
                let tail = &b[i + 2..];
                if tail.len() <= 32 && all_spaces(tail) {
                    return Some(matched);
                }
            }
            continue;
        }
        // COMPLETE: [ \t]{0,32}(\[\[[^\[\]\n]{1,512}\]\]|\[[^\[\]\n]{1,256}\]\([^()\n]{1,512}\))
        let mut i = 0;
        let mut c1 = 0;
        while i < b.len() && c1 < 32 && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
            c1 += 1;
        }
        let mut link_end: Option<usize> = None;
        if i + 2 <= b.len() && b[i] == b'[' && b[i + 1] == b'[' {
            let j = i + 2;
            let mut k = j;
            while k < b.len() && b[k] != b'[' && b[k] != b']' && b[k] != b'\n' {
                k += 1;
            }
            let content_len = k - j;
            if (1..=512).contains(&content_len)
                && k + 2 <= b.len()
                && b[k] == b']'
                && b[k + 1] == b']'
            {
                link_end = Some(k + 2);
            }
        } else if i < b.len() && b[i] == b'[' {
            let j = i + 1;
            let mut k = j;
            while k < b.len() && b[k] != b'[' && b[k] != b']' && b[k] != b'\n' {
                k += 1;
            }
            let content_len = k - j;
            if (1..=256).contains(&content_len)
                && k + 1 < b.len()
                && b[k] == b']'
                && b[k + 1] == b'('
            {
                let t0 = k + 2;
                let mut m = t0;
                while m < b.len() && b[m] != b'(' && b[m] != b')' && b[m] != b'\n' {
                    m += 1;
                }
                let target_len = m - t0;
                if (1..=512).contains(&target_len) && m < b.len() && b[m] == b')' {
                    link_end = Some(m + 1);
                }
            }
        }
        let le = match link_end {
            Some(v) => v,
            None => continue,
        };
        let tail = &b[le..];
        let mut punct: Option<usize> = None;
        let mut ok = true;
        for (idx, &ch) in tail.iter().enumerate() {
            if ch == b' ' || ch == b'\t' {
                continue;
            }
            if matches!(ch, b'.' | b',' | b';' | b':') && punct.is_none() {
                punct = Some(idx);
            } else {
                ok = false;
                break;
            }
        }
        if ok {
            ok = match punct {
                None => tail.len() <= 64,
                Some(pi) => pi <= 32 && (tail.len() - pi - 1) <= 32,
            };
        }
        if ok {
            return Some(matched);
        }
    }
    None
}

/// `infer_epistemic_edge_type(context_line, explicit_type=None)` (line 209-222).
pub fn infer_epistemic_edge_type(
    context_line: String,
    explicit_type: Option<String>,
) -> Result<String, String> {
    if let Some(ex) = explicit_type.filter(|e| !e.is_empty()) {
        let up = py_upper(py_strip(&ex));
        if EPISTEMIC_KEYS.contains(&up.as_str()) {
            return Ok(up);
        }
    }
    if !context_line.is_empty() && context_line.contains("::") {
        if let Some(m) = search_epistemic(&context_line, false) {
            return Ok(m);
        }
        if let Some(m) = search_epistemic(&context_line, true) {
            return Ok(m);
        }
    }
    Ok("LINKS_TO".to_string())
}

const EPISTEMIC_KEYS: [&str; 6] = [
    "CORROBORATES",
    "COMPLEMENTS",
    "EXTENDS",
    "CONTRADICTS",
    "SUPERSEDES",
    "LINKS_TO",
];

/// `classify_note(rel_path, fm)` (line 419-443).
pub fn classify_note(rel_path: String, fm: Option<Value>) -> Result<String, String> {
    let fmv = fm.unwrap_or(Value::Null);
    let obj: Option<&Map<String, Value>> = if py_truthy(&fmv) {
        match &fmv {
            Value::Object(o) => Some(o),
            other => {
                return Err(format!(
                    "AttributeError: '{}' object has no attribute 'get'",
                    py_type_name(other)
                ));
            }
        }
    } else {
        None
    };
    let type_val = obj
        .and_then(|o| o.get("type"))
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()));
    let fm_type = py_lower(py_strip(&py_str(&type_val)));

    if rel_path.starts_with("raw/") {
        return Ok("raw".to_string());
    }
    let base_name_lower = py_lower(&py_path_name(&rel_path));
    if matches!(
        rel_path.as_str(),
        "index.md" | "purpose.md" | "log.md" | "GEMINI.md" | "wiki/skill-impact.md"
    ) || base_name_lower == "index.md"
        || base_name_lower == "log.md"
        || rel_path.starts_with("tables/")
    {
        return Ok("anchor".to_string());
    }
    if rel_path.starts_with("wiki/patterns/") || fm_type == "pattern" {
        return Ok("pattern".to_string());
    }
    if rel_path.starts_with("wiki/entities/") || fm_type == "entity" {
        return Ok("entity".to_string());
    }
    if rel_path.starts_with("wiki/synthesis/") || fm_type == "synthesis" {
        return Ok("synthesis".to_string());
    }
    if rel_path.starts_with("wiki/sources/") || fm_type == "source" || fm_type == "source-summary" {
        return Ok("source".to_string());
    }
    if rel_path.starts_with("wiki/concepts/") || fm_type == "concept" {
        return Ok("concept".to_string());
    }
    Ok("concept".to_string())
}

fn subscript_error(v: &Value) -> String {
    match v {
        Value::Null => "TypeError: 'NoneType' object is not subscriptable".to_string(),
        Value::Bool(_) => "TypeError: 'bool' object is not subscriptable".to_string(),
        Value::Number(n) => {
            if n.is_f64() {
                "TypeError: 'float' object is not subscriptable".to_string()
            } else {
                "TypeError: 'int' object is not subscriptable".to_string()
            }
        }
        Value::String(_) => "TypeError: string indices must be integers, not 'str'".to_string(),
        Value::Array(_) => {
            "TypeError: list indices must be integers or slices, not str".to_string()
        }
        Value::Object(_) => "KeyError: 'source'".to_string(),
    }
}

fn unhashable_error(v: &Value) -> Option<String> {
    match v {
        Value::Array(_) => Some("TypeError: unhashable type: 'list'".to_string()),
        Value::Object(_) => Some("TypeError: unhashable type: 'dict'".to_string()),
        _ => None,
    }
}

/// `compute_pagerank(node_ids, edges, damping=0.85, iterations=24)` (line 467-500).
pub fn compute_pagerank(
    node_ids: Vec<String>,
    edges: Vec<Value>,
    damping: f64,
    iterations: i64,
) -> Result<Value, String> {
    let n = node_ids.len();
    if n == 0 {
        return Ok(Value::Object(Map::new()));
    }
    let nf = n as f64;
    let mut order: Vec<String> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for nid in &node_ids {
        if !index.contains_key(nid) {
            index.insert(nid.clone(), order.len());
            order.push(nid.clone());
        }
    }
    let m = order.len();
    let mut ranks: Vec<f64> = vec![1.0 / nf; m];
    let mut out_adj: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut in_adj: Vec<Vec<usize>> = vec![Vec::new(); m];

    for edge in &edges {
        let (s, t) = match edge {
            Value::Object(o) => {
                let s = match o.get("source") {
                    Some(v) => v,
                    None => return Err("KeyError: 'source'".to_string()),
                };
                let t = match o.get("target") {
                    Some(v) => v,
                    None => return Err("KeyError: 'target'".to_string()),
                };
                (s, t)
            }
            other => return Err(subscript_error(other)),
        };
        // `s in out_adj` : membership of an unhashable value raises.
        if let Some(e) = unhashable_error(s) {
            return Err(e);
        }
        let si = match s {
            Value::String(x) => match index.get(x.as_str()) {
                Some(&i) => i,
                None => continue,
            },
            _ => continue,
        };
        if let Some(e) = unhashable_error(t) {
            return Err(e);
        }
        let ti = match t {
            Value::String(x) => match index.get(x.as_str()) {
                Some(&i) => i,
                None => continue,
            },
            _ => continue,
        };
        if si != ti {
            out_adj[si].push(ti);
            in_adj[ti].push(si);
        }
    }

    let iters = iterations.max(0);
    for _ in 0..iters {
        let mut dangling_vals: Vec<f64> = Vec::new();
        for nid in &node_ids {
            let i = index[nid];
            if out_adj[i].is_empty() {
                dangling_vals.push(ranks[i]);
            }
        }
        let dangling_sum = py_compensated_sum(&dangling_vals);
        let base = (1.0 - damping) / nf + damping * (dangling_sum / nf);
        let mut next: Vec<f64> = vec![0.0; m];
        for nid in &node_ids {
            let i = index[nid];
            let mut parts: Vec<f64> = Vec::with_capacity(in_adj[i].len());
            for &src in &in_adj[i] {
                parts.push(ranks[src] / out_adj[src].len() as f64);
            }
            let incoming = py_compensated_sum(&parts);
            next[i] = base + damping * incoming;
        }
        ranks = next;
    }

    let mut max_pr = ranks[0];
    let mut min_pr = ranks[0];
    for &v in &ranks {
        if v > max_pr {
            max_pr = v;
        }
        if v < min_pr {
            min_pr = v;
        }
    }
    let span_candidate = max_pr - min_pr;
    let span = if 1e-9 > span_candidate {
        1e-9
    } else {
        span_candidate
    };
    let mut out = Map::new();
    for (i, nid) in order.iter().enumerate() {
        let r = py_round((ranks[i] - min_pr) / span, 4);
        out.insert(nid.clone(), json_float(r));
    }
    Ok(Value::Object(out))
}

/// `deterministic_initial_coords(rel_path, group, index, total)` (line 503-530).
pub fn deterministic_initial_coords(
    rel_path: String,
    group: String,
    index: i64,
    total: i64,
) -> Result<Value, String> {
    let (cx, cy, cz): (f64, f64, f64) = match group.as_str() {
        "anchor" => (0.0, 0.0, 0.0),
        "entity" => (-220.0, -90.0, 60.0),
        "concept" => (210.0, -80.0, -50.0),
        "pattern" => (190.0, 180.0, 80.0),
        "synthesis" => (-190.0, 170.0, -70.0),
        "ce_pattern" => (290.0, 40.0, 130.0),
        "remote_tier" => (0.0, -240.0, 190.0),
        "source" => (0.0, 240.0, 110.0),
        "raw" => (0.0, -280.0, -140.0),
        _ => (0.0, 0.0, 0.0),
    };
    let digest = Sha256::digest(rel_path.as_bytes());
    let u1 = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]) as f64 / 4294967295.0;
    let u2 = u32::from_be_bytes([digest[4], digest[5], digest[6], digest[7]]) as f64 / 4294967295.0;
    let u3 =
        u32::from_be_bytes([digest[8], digest[9], digest[10], digest[11]]) as f64 / 4294967295.0;

    let golden_angle = std::f64::consts::PI * (3.0 - 5.0f64.sqrt());
    let theta = index as f64 * golden_angle + u1 * PY_TWO_PI_APPROX;
    let denom: i128 = if total > 1 { total as i128 } else { 1 };
    let ratio = int_ratio_to_f64(index as i128 + 1, denom);
    if ratio < 0.0 {
        return Err("ValueError: math domain error".to_string());
    }
    let radius = 60.0 + 180.0 * ratio.sqrt() * (0.5 + 0.5 * u2);
    let z_offset = (u3 - 0.5) * 260.0;

    let x = py_round(cx + theta.cos() * radius, 2);
    let y = py_round(cy + theta.sin() * radius, 2);
    let z = py_round(cz + z_offset, 2);

    let mut m = Map::new();
    m.insert(
        "$tuple".to_string(),
        Value::Array(vec![json_float(x), json_float(y), json_float(z)]),
    );
    Ok(Value::Object(m))
}

// ---------------------------------------------------------------------------
// Tests: oracle-driven vector harness
// ---------------------------------------------------------------------------

/// Oracle-driven parity tests against `tests/vectors_graph.json`, generated
/// from the live Python module (a trimmed copy: 5,000 random plus the
/// hand-picked `py_round` cases and 3,000 `py_compensated_sum` cases of the
/// original 36.8 MB set).
#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../tests/vectors_graph.json");

    fn canon_result(res: &Result<Value, String>, kind: &str) -> Value {
        match res {
            Err(e) => serde_json::json!({"error": e}),
            Ok(v) => {
                let ok = match kind {
                    "pagerank" => {
                        let mut m = Map::new();
                        for (k, val) in v.as_object().unwrap() {
                            let f = val.as_f64().unwrap_or(f64::NAN);
                            m.insert(k.clone(), Value::String(py_float_repr(f)));
                        }
                        Value::Object(m)
                    }
                    "coords" => {
                        let tuple = v.as_object().unwrap().get("$tuple").unwrap();
                        let arr: Vec<Value> = tuple
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|x| Value::String(py_float_repr(x.as_f64().unwrap_or(f64::NAN))))
                            .collect();
                        serde_json::json!({"$tuple": arr})
                    }
                    _ => v.clone(),
                };
                serde_json::json!({"ok": ok})
            }
        }
    }

    /// Compare ordered maps entry-by-entry (Map equality is order-insensitive).
    fn values_equal(kind: &str, actual: &Value, expected: &Value) -> bool {
        if kind == "pagerank" {
            let (Some(a), Some(e)) = (
                actual.get("ok").and_then(|v| v.as_object()),
                expected.get("ok").and_then(|v| v.as_object()),
            ) else {
                return actual == expected;
            };
            let av: Vec<(String, String)> = a
                .iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                .collect();
            let ev: Vec<(String, String)> = e
                .iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                .collect();
            return av == ev;
        }
        actual == expected
    }

    fn parse_float(s: &str) -> f64 {
        match s {
            "nan" => f64::NAN,
            "inf" => f64::INFINITY,
            "-inf" => f64::NEG_INFINITY,
            other => other.parse::<f64>().unwrap(),
        }
    }

    #[test]
    fn oracle_vectors() {
        let root: Value = serde_json::from_str(VECTORS).expect("vectors.json parses");
        let mut total = 0usize;
        let mut passed = 0usize;
        let mut failures: Vec<String> = Vec::new();

        // discover_remote_tier_nodes
        for vec in root["discover_remote_tier_nodes"].as_array().unwrap() {
            total += 1;
            let res = discover_remote_tier_nodes().map(Value::Array);
            let actual = canon_result(&res, "identity");
            let expected = &vec["expected"];
            if actual["ok"]
                .as_array()
                .map(|a| a.is_empty())
                .unwrap_or(false)
                && expected["ok"]
                    .as_array()
                    .map(|a| a.is_empty())
                    .unwrap_or(false)
            {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!("discover: {actual} != {expected}"));
            }
        }

        // infer_epistemic_edge_type
        for vec in root["infer_epistemic_edge_type"].as_array().unwrap() {
            total += 1;
            let ctx = vec["args"][0].as_str().unwrap().to_string();
            let ex = vec["args"][1].as_str().map(|s| s.to_string());
            let res = infer_epistemic_edge_type(ctx.clone(), ex.clone()).map(Value::String);
            let actual = canon_result(&res, "string");
            if actual == vec["expected"] {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!(
                    "infer({ctx:?}, {ex:?}): actual {actual} expected {}",
                    vec["expected"]
                ));
            }
        }

        // classify_note
        for vec in root["classify_note"].as_array().unwrap() {
            total += 1;
            let p = vec["args"][0].as_str().unwrap().to_string();
            let fm = if vec["args"][1].is_null() {
                None
            } else {
                Some(vec["args"][1].clone())
            };
            let res = classify_note(p.clone(), fm.clone()).map(Value::String);
            let actual = canon_result(&res, "string");
            if actual == vec["expected"] {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!(
                    "classify({p:?}, {fm:?}): actual {actual} expected {}",
                    vec["expected"]
                ));
            }
        }

        // compute_pagerank
        for vec in root["compute_pagerank"].as_array().unwrap() {
            total += 1;
            let nodes: Vec<String> = vec["args"][0]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();
            let edges: Vec<Value> = vec["args"][1].as_array().unwrap().clone();
            let damping = parse_float(vec["args"][2].as_str().unwrap());
            let iters = vec["args"][3].as_i64().unwrap();
            let res = compute_pagerank(nodes.clone(), edges.clone(), damping, iters);
            let actual = canon_result(&res, "pagerank");
            if values_equal("pagerank", &actual, &vec["expected"]) {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!(
                    "pagerank({nodes:?}, {edges:?}, {damping}, {iters}): actual {actual} expected {}",
                    vec["expected"]
                ));
            }
        }

        // deterministic_initial_coords
        for vec in root["deterministic_initial_coords"].as_array().unwrap() {
            total += 1;
            let p = vec["args"][0].as_str().unwrap().to_string();
            let g = vec["args"][1].as_str().unwrap().to_string();
            let i = vec["args"][2].as_i64().unwrap();
            let t = vec["args"][3].as_i64().unwrap();
            let res = deterministic_initial_coords(p.clone(), g.clone(), i, t);
            let actual = canon_result(&res, "coords");
            if actual == vec["expected"] {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!(
                    "coords({p:?}, {g:?}, {i}, {t}): actual {actual} expected {}",
                    vec["expected"]
                ));
            }
        }

        // py_round
        for vec in root["py_round"].as_array().unwrap() {
            total += 1;
            let bits = vec["args"][0].as_u64().unwrap();
            let n = vec["args"][1].as_i64().unwrap() as i32;
            let x = f64::from_bits(bits);
            let r = py_round(x, n);
            let actual = py_float_repr(r);
            let expected = vec["expected"]["ok"].as_str().unwrap();
            if actual == expected {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!("round({x:?}, {n}): {actual} != {expected}"));
            }
        }

        // py_path_name
        for vec in root["py_path_name"].as_array().unwrap() {
            total += 1;
            let p = vec["args"][0].as_str().unwrap().to_string();
            let actual = py_path_name(&p);
            let expected = vec["expected"]["ok"].as_str().unwrap();
            if actual == expected {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!("path_name({p:?}): {actual:?} != {expected:?}"));
            }
        }

        // py_compensated_sum
        let pool: Vec<f64> = root["py_compensated_sum_pool"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| parse_float(v.as_str().unwrap()))
            .collect();
        for vec in root["py_compensated_sum"].as_array().unwrap() {
            total += 1;
            let vals: Vec<f64> = vec["args"][0]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| pool[v.as_u64().unwrap() as usize])
                .collect();
            let actual = py_float_repr(py_compensated_sum(&vals));
            let expected = vec["expected"]["ok"].as_str().unwrap();
            if actual == expected {
                passed += 1;
            } else if failures.len() < 10 {
                failures.push(format!("sum(len {}): {actual} != {expected}", vals.len()));
            }
        }

        if !failures.is_empty() {
            panic!(
                "vectors failed: {}/{} passed\n{}",
                passed,
                total,
                failures.join("\n")
            );
        }
        assert_eq!(passed, total);
        println!("vectors passed: {passed}/{total}");
    }
}
