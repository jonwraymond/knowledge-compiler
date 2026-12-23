//! Python `str` semantics the port must carry by hand.

/// Python `str.isspace()`: Unicode `White_Space` plus U+001C..U+001F.
#[inline]
pub fn is_py_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// `s.strip()` with no arguments.
#[inline]
pub fn py_strip(s: &str) -> &str {
    s.trim_matches(is_py_space)
}

/// `s.rstrip()` with no arguments.
#[inline]
pub fn py_rstrip(s: &str) -> &str {
    s.trim_end_matches(is_py_space)
}

/// `s.lstrip()` with no arguments.
#[inline]
pub fn py_lstrip(s: &str) -> &str {
    s.trim_start_matches(is_py_space)
}

/// Python `str.splitlines()` (without the line endings).
///
/// Line boundaries are `\n`, `\r\n`, `\r`, `\x0b`, `\x0c`, `\x1c`, `\x1d`,
/// `\x1e`, `\x85`, U+2028 and U+2029. A trailing boundary does not produce an
/// empty final line, and an empty string has no lines.
pub fn py_splitlines(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        let ch = s[i..].chars().next().unwrap_or('\0');
        let n = ch.len_utf8();
        if matches!(
            ch,
            '\n' | '\x0b'
                | '\x0c'
                | '\r'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            let mut end = i + n;
            if ch == '\r' && end < b.len() && b[end] == b'\n' {
                end += 1;
            }
            out.push(s[start..i].to_string());
            start = end;
            i = end;
        } else {
            i += n;
        }
    }
    if start < b.len() {
        out.push(s[start..].to_string());
    }
    out
}
