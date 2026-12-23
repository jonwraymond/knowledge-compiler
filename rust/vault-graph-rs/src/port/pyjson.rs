//! Python-shaped JSON output and the graph HTML renderer.
//!
//! Ports of `scripts/vault_graph.py` lines 1457-1476
//! (`_serialize_graph_html_payload`, `_escape_json_for_html_script`) and
//! 8172-8207 (`_render_graph_html_from_payload`, `render_graph_html`).
//!
//! `json.dumps(graph_data, ensure_ascii=False)` has its own layout (item
//! separator `", "`, key separator `": "`, CPython's `float.__repr__`), which
//! serde_json's compact writer does not reproduce, so the serializer is
//! written out here. `HTML_TEMPLATE` (lines 1731-8164) is data: it is carried
//! verbatim in `html_template.txt` and proven byte-identical to the Python
//! constant by the parity test.

use once_cell::sync::Lazy;
use serde_json::Value;

const HTML_TEMPLATE: &str = include_str!("html_template.txt");

static TEMPLATE_PARTS: Lazy<(&'static str, &'static str)> = Lazy::new(|| {
    HTML_TEMPLATE
        .split_once("__GRAPH_JSON_PAYLOAD__")
        .unwrap_or((HTML_TEMPLATE, ""))
});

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
    // Shortest round-trip digits from ryu: it breaks exact ties (a double
    // that is the midpoint of two equally short decimals) to the even digit,
    // as CPython's repr() does. Rust's own formatter rounds those the other
    // way (e.g. -1623488989376400.25 prints as ...400.3 instead of ...400.2).
    let mut buffer = ryu::Buffer::new();
    let sci = buffer.format_finite(x.abs());
    let (mantissa, exponent) = match sci.split_once('e') {
        Some((m, e)) => (m, e.parse::<i32>().unwrap_or(0)),
        None => (sci, 0),
    };
    let int_digits = mantissa.find('.').unwrap_or(mantissa.len()) as i32;
    let all_digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    // ryu prints `1e-5` as `0.00001`: leading zeros move the decimal point.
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

/// CPython's JSON string escaping with `ensure_ascii=False`: only `"`, `\`
/// and the C0 controls are escaped (`\b \t \n \f \r`, else `\u00xx`).
fn py_json_string(s: &str, out: &mut String) {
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
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `json.dumps(v, ensure_ascii=False)` with the default separators.
pub fn py_json_dumps(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_f64() {
                let f = n.as_f64().unwrap_or(0.0);
                if f.is_nan() {
                    out.push_str("NaN");
                } else if f.is_infinite() {
                    out.push_str(if f > 0.0 { "Infinity" } else { "-Infinity" });
                } else {
                    out.push_str(&py_float_repr(f));
                }
            } else {
                out.push_str(&n.to_string());
            }
        }
        Value::String(s) => py_json_string(s, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                py_json_dumps(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (k, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                py_json_string(k, out);
                out.push_str(": ");
                py_json_dumps(item, out);
            }
            out.push('}');
        }
    }
}

/// Port of `_escape_json_for_html_script` (line 1469).
pub fn escape_json_for_html_script(json_str: &str) -> String {
    json_str
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// Port of `_serialize_graph_html_payload` (line 1457): serialize graph JSON
/// with strict HTML/script breakout escaping.
pub fn serialize_graph_html_payload(graph_data: &Value) -> String {
    let mut json = String::new();
    py_json_dumps(graph_data, &mut json);
    escape_json_for_html_script(&json)
}

/// Port of `_render_graph_html_from_payload` (line 8172): substitute the
/// preload tag, CSP nonce and pre-serialized JSON payload into the template.
pub fn render_graph_html_from_payload(
    payload_json: &str,
    sidecar_mode: bool,
    csp_nonce: Option<&str>,
) -> String {
    let (template_before, template_after) = *TEMPLATE_PARTS;
    let (before, after) = match csp_nonce {
        Some(nonce) if !nonce.is_empty() => {
            let safe_nonce: String = nonce
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            let preload_tag = if sidecar_mode {
                format!("<script nonce=\"{safe_nonce}\" src=\"/preload.js\"></script>")
            } else {
                String::new()
            };
            (
                template_before
                    .replace("__SIDECAR_PRELOAD_SCRIPT__", &preload_tag)
                    .replace("__CSP_NONCE__", &safe_nonce),
                template_after.replace("__CSP_NONCE__", &safe_nonce),
            )
        }
        _ => {
            let preload_tag = if sidecar_mode {
                "<script src=\"/preload.js\"></script>"
            } else {
                ""
            };
            (
                template_before
                    .replace("__SIDECAR_PRELOAD_SCRIPT__", preload_tag)
                    .replace(" nonce=\"__CSP_NONCE__\"", ""),
                template_after.replace(" nonce=\"__CSP_NONCE__\"", ""),
            )
        }
    };
    format!("{before}{payload_json}{after}")
}

/// Port of `render_graph_html` (line 8198): compile the self-contained WebGL
/// Graph Visualizer HTML document.
pub fn render_graph_html(
    graph_data: &Value,
    sidecar_mode: bool,
    csp_nonce: Option<&str>,
) -> String {
    let payload_json = serialize_graph_html_payload(graph_data);
    render_graph_html_from_payload(&payload_json, sidecar_mode, csp_nonce)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn float_repr_matches_cpython() {
        let cases: &[(f64, &str)] = &[
            (1e16, "1e+16"),
            (1e15, "1000000000000000.0"),
            (1e-5, "1e-05"),
            (1e-4, "0.0001"),
            (2.675, "2.675"),
            (0.1, "0.1"),
            (100.0, "100.0"),
            (-0.001, "-0.001"),
            (0.30000000000000004, "0.30000000000000004"),
            (9007199254740992.0, "9007199254740992.0"),
            (123456789012345680.0, "1.2345678901234568e+17"),
            (3e-320, "3e-320"),
            (1.7976931348623157e308, "1.7976931348623157e+308"),
            (-0.0, "-0.0"),
            (0.0, "0.0"),
            (f64::NAN, "nan"),
            (f64::INFINITY, "inf"),
        ];
        for (x, want) in cases {
            assert_eq!(py_float_repr(*x), *want, "repr({x})");
        }
    }

    #[test]
    fn json_dumps_layout_matches_cpython() {
        let v =
            json!({"a": 1, "b": [1.0, 2, null, true, "x\"\\\n\u{1f}"], "c": {"d": 1e16}, "e": 0.5});
        let mut out = String::new();
        py_json_dumps(&v, &mut out);
        assert_eq!(
            out,
            r#"{"a": 1, "b": [1.0, 2, null, true, "x\"\\\n\u001f"], "c": {"d": 1e+16}, "e": 0.5}"#
        );
    }

    #[test]
    fn template_is_split_on_the_payload_marker() {
        let (before, after) = *TEMPLATE_PARTS;
        assert_eq!(
            before.len() + "__GRAPH_JSON_PAYLOAD__".len() + after.len(),
            HTML_TEMPLATE.len()
        );
        assert!(after.starts_with(";\n  </script>"));
        let html = render_graph_html(&json!({}), false, Some("ab!c"));
        assert!(!html.contains("<script nonce=\"abc\" src=\"/preload.js\"></script>"));
        assert!(!html.contains("__CSP_NONCE__"));
        assert!(!html.contains("__SIDECAR_PRELOAD_SCRIPT__"));
        let html = render_graph_html(&json!({}), true, None);
        assert!(html.contains("<script src=\"/preload.js\"></script>"));
        assert!(!html.contains(" nonce="));
    }
}

/// Oracle-driven parity tests against `tests/vectors_text.json` (generated
/// from the live Python module by `gen_text_vectors.py`).
#[cfg(test)]
mod oracle_tests {
    use super::*;
    use serde_json::json;
    use sha2::{Digest, Sha256};

    const VECTORS: &str = include_str!("../../tests/vectors_text.json");

    fn vectors() -> Value {
        serde_json::from_str(VECTORS).unwrap_or(Value::Null)
    }

    #[test]
    fn float_repr_matches_cpython_vectors() {
        let v = vectors();
        let cases = v["float_repr"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 3000, "vectors missing");
        for (n, case) in cases.iter().enumerate() {
            let bits = u64::from_str_radix(case[0].as_str().unwrap_or(""), 16).unwrap_or(0);
            let got = py_float_repr(f64::from_bits(bits));
            assert_eq!(
                got,
                case[1].as_str().unwrap_or(""),
                "float_repr case {n} bits {bits:016x}"
            );
        }
    }

    #[test]
    fn json_dumps_matches_cpython_vectors() {
        let v = vectors();
        let cases = v["json_dumps"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 50, "vectors missing");
        for (n, case) in cases.iter().enumerate() {
            let value: Value =
                serde_json::from_str(case[0].as_str().unwrap_or("null")).unwrap_or(Value::Null);
            let mut got = String::new();
            py_json_dumps(&value, &mut got);
            assert_eq!(got, case[1].as_str().unwrap_or(""), "json_dumps case {n}");
        }
        // The Python module's own float/str/int shapes, pinned by hand.
        let mut out = String::new();
        py_json_dumps(
            &json!({"a": [0.1, 1.0, 1e16, 1e-5, -0.0, 2, -3], "b": "é \"\\\n"}),
            &mut out,
        );
        assert_eq!(
            out,
            "{\"a\": [0.1, 1.0, 1e+16, 1e-05, -0.0, 2, -3], \"b\": \"é \\\"\\\\\\n\"}"
        );
    }

    #[test]
    fn render_graph_html_matches_python_vectors() {
        let v = vectors();
        let cases = v["render"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 400, "vectors missing");
        for (n, case) in cases.iter().enumerate() {
            let graph = case[0].clone();
            let sidecar = case[1].as_bool().unwrap_or(false);
            let nonce = case[2].as_str();
            let got = render_graph_html(&graph, sidecar, nonce);
            let want_len = case[3].as_u64().unwrap_or(0) as usize;
            assert_eq!(got.chars().count(), want_len, "render case {n} length");
            let digest = Sha256::digest(got.as_bytes());
            let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(
                hex,
                case[4].as_str().unwrap_or(""),
                "render case {n} sha256"
            );
        }
    }

    #[test]
    fn template_bytes_match_the_python_constant() {
        // sha256 of vault_graph.HTML_TEMPLATE, printed by the extraction step.
        let digest = Sha256::digest(HTML_TEMPLATE.as_bytes());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "169db8c2949075098fa2b11657f7c186df7b0f34ed1c432e8fcf0d13a8564b1d"
        );
        assert_eq!(HTML_TEMPLATE.len(), 243269);
    }
}
