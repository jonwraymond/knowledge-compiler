//! Python value formatting the error messages and `str()` calls depend on.

use serde_json::Value;

/// `repr(x)` for a Python `float` (shortest round-trip digits, CPython's
/// exponent thresholds: positional for `1e-4 <= |x| < 1e16`, else `d.ddde[+-]NN`).
pub fn py_float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0" } else { "0.0" }.to_string();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let mut buffer = ryu::Buffer::new();
    let sci = buffer.format_finite(x.abs());
    let (mantissa, exponent) = match sci.split_once('e') {
        Some((m, e)) => (m, e.parse::<i32>().unwrap_or(0)),
        None => (sci, 0),
    };
    let int_digits = mantissa.find('.').unwrap_or(mantissa.len()) as i32;
    let all_digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    let leading_zeros = all_digits.chars().take_while(|c| *c == '0').count() as i32;
    let mut digits: String = all_digits.chars().skip(leading_zeros as usize).collect();
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    let n = digits.len() as i32;
    let decpt = int_digits + exponent - leading_zeros;
    if !(-3..=16).contains(&decpt) {
        let mut m = String::from(&digits[..1]);
        if n > 1 {
            m.push('.');
            m.push_str(&digits[1..]);
        }
        let e = decpt - 1;
        format!(
            "{}{}e{}{:02}",
            sign,
            m,
            if e < 0 { "-" } else { "+" },
            e.abs()
        )
    } else if decpt <= 0 {
        format!("{}0.{}{}", sign, "0".repeat((-decpt) as usize), digits)
    } else if decpt >= n {
        format!("{}{}{}.0", sign, digits, "0".repeat((decpt - n) as usize))
    } else {
        format!(
            "{}{}.{}",
            sign,
            &digits[..decpt as usize],
            &digits[decpt as usize..]
        )
    }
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

/// `repr(s)` for a Python `str`.
pub fn py_repr_str(s: &str) -> String {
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

/// Python `str(value)` for a JSON-decoded bridge value.
pub fn py_str(v: &Value) -> String {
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

pub fn py_repr(v: &Value) -> String {
    match v {
        Value::String(s) => py_repr_str(s),
        _ => py_str(v),
    }
}

/// Python truthiness of a bridge value.
pub fn py_truthy(v: &Value) -> bool {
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

/// CPython's `json.dumps` string escaping with `ensure_ascii=True`.
pub fn py_json_ascii_string(s: &str) -> String {
    let mut out = String::new();
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{09}' => out.push_str("\\t"),
            '\u{0a}' => out.push_str("\\n"),
            '\u{0c}' => out.push_str("\\f"),
            '\u{0d}' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) < 0x7f => out.push(c),
            c => {
                let cp = c as u32;
                if cp <= 0xffff {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    let v = cp - 0x10000;
                    out.push_str(&format!(
                        "\\u{:04x}\\u{:04x}",
                        0xd800 + (v >> 10),
                        0xdc00 + (v & 0x3ff)
                    ));
                }
            }
        }
    }
    out.push('"');
    out
}

/// A dict-shaped value: the source calls `value.get(...)` on it.
pub fn expect_dict<'a>(
    value: &'a Value,
    method: &str,
) -> Result<&'a serde_json::Map<String, Value>, String> {
    match value {
        Value::Object(map) => Ok(map),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute '{}'",
            super::pypath::py_type_name(other),
            method
        )),
    }
}

/// Validate Python's numeric underscores: each `_` sits between two digits.
fn underscores_ok(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if *c == '_' {
            let before = i > 0 && chars[i - 1].is_ascii_digit();
            let after = chars.get(i + 1).is_some_and(|d| d.is_ascii_digit());
            if !before || !after {
                return false;
            }
        }
    }
    true
}

/// `float(value)` for a bridge value (`TypeError:` / `ValueError:` on failure).
pub fn py_float_of(value: &Value) -> Result<f64, String> {
    match value {
        Value::Null => Err(
            "TypeError: float() argument must be a string or a real number, not 'NoneType'"
                .to_string(),
        ),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::Number(n) => Ok(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => {
            let text = s.trim_matches(|c: char| c.is_whitespace());
            if text.is_empty() {
                return Err(format!(
                    "ValueError: could not convert string to float: {}",
                    py_repr_str(s)
                ));
            }
            let lowered = text.to_ascii_lowercase();
            let body = lowered.trim_start_matches(['+', '-']);
            if matches!(body, "inf" | "infinity" | "nan") {
                return text.parse::<f64>().map_err(|_| {
                    format!(
                        "ValueError: could not convert string to float: {}",
                        py_repr_str(s)
                    )
                });
            }
            if underscores_ok(text) {
                let cleaned: String = text.chars().filter(|c| *c != '_').collect();
                if let Ok(v) = cleaned.parse::<f64>() {
                    return Ok(v);
                }
            }
            Err(format!(
                "ValueError: could not convert string to float: {}",
                py_repr_str(s)
            ))
        }
        other => Err(format!(
            "TypeError: float() argument must be a string or a real number, not '{}'",
            super::pypath::py_type_name(other)
        )),
    }
}

/// `int(value)` for a bridge value, saturated to `i128`; errors keep Python's class.
pub fn py_int_of(value: &Value) -> Result<i128, String> {
    match value {
        Value::Null => Err(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, not 'NoneType'"
                .to_string(),
        ),
        Value::Bool(b) => Ok(if *b { 1 } else { 0 }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                return Ok(i as i128);
            }
            if let Some(u) = n.as_u64() {
                return Ok(u as i128);
            }
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_nan() {
                return Err("ValueError: cannot convert float NaN to integer".to_string());
            }
            if f.is_infinite() {
                return Err("OverflowError: cannot convert float infinity to integer".to_string());
            }
            Ok(f.trunc() as i128)
        }
        Value::String(s) => {
            let text = s.trim_matches(|c: char| c.is_whitespace());
            if text.is_empty() {
                return Err(format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    py_repr_str(s)
                ));
            }
            let (sign, digits) = match text.strip_prefix('-') {
                Some(rest) => (-1i128, rest),
                None => (1i128, text.strip_prefix('+').unwrap_or(text)),
            };
            if digits.is_empty() || !underscores_ok(digits) || !digits.chars().all(|c| c.is_ascii_digit() || c == '_') {
                return Err(format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    py_repr_str(s)
                ));
            }
            let cleaned: String = digits.chars().filter(|c| *c != '_').collect();
            let mut acc: i128 = 0;
            for c in cleaned.chars() {
                let d = (c as u8 - b'0') as i128;
                acc = acc.saturating_mul(10).saturating_add(d);
            }
            Ok(sign * acc)
        }
        other => Err(format!(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, not '{}'",
            super::pypath::py_type_name(other)
        )),
    }
}
