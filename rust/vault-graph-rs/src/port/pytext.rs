//! Python string semantics the port must carry by hand.
//!
//! Python indexes and slices `str` by code point, treats U+001C..U+001F as
//! whitespace, and splits lines on more than `\n`. Rust's `str` is byte
//! indexed, `char::is_whitespace` follows Unicode `White_Space` (which lacks
//! those four C0 separators) and `str::lines` only knows `\n`. Every helper
//! here is named after the Python operation it reproduces.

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

/// `s.lstrip(" \t")` for the given character set.
#[inline]
pub fn lstrip_chars<'a>(s: &'a str, set: &[char]) -> &'a str {
    s.trim_start_matches(|c| set.contains(&c))
}

/// `s.rstrip("\r\n")` for the given character set.
#[inline]
pub fn rstrip_chars<'a>(s: &'a str, set: &[char]) -> &'a str {
    s.trim_end_matches(|c| set.contains(&c))
}

/// `len(s)` for a `str`: the number of code points.
#[inline]
pub fn py_len(s: &str) -> usize {
    s.chars().count()
}

/// Byte offset of the `n`-th code point (clamped to the end).
pub fn byte_at_char(s: &str, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    for (seen, (i, _)) in s.char_indices().enumerate() {
        if seen == n {
            return i;
        }
    }
    s.len()
}

/// `s[start:end]` by code point; either bound may be open.
pub fn py_get_slice(s: &str, start: Option<usize>, end: Option<usize>) -> &str {
    let b0 = byte_at_char(s, start.unwrap_or(0));
    let b1 = match end {
        Some(e) => byte_at_char(s, e.max(start.unwrap_or(0))),
        None => s.len(),
    };
    &s[b0.min(b1)..b1]
}

/// `s[:n]` for a Python `int` `n` (negative counts from the end).
pub fn py_slice_to(s: &str, n: i64) -> &str {
    let len = py_len(s);
    let take = if n >= 0 {
        (n as usize).min(len)
    } else {
        len.saturating_sub(n.unsigned_abs() as usize)
    };
    &s[..byte_at_char(s, take)]
}

/// `s.find(needle)` as a code-point offset, or -1.
pub fn find_char(s: &str, needle: &str) -> isize {
    find_char_from(s, needle, 0)
}

/// `s.find(needle, from_char)` as a code-point offset, or -1.
pub fn find_char_from(s: &str, needle: &str, from_char: usize) -> isize {
    let from = byte_at_char(s, from_char);
    match s[from..].find(needle) {
        Some(b) => (py_len(&s[..from + b])) as isize,
        None => -1,
    }
}

/// `s.rfind(needle)` as a code-point offset, or -1.
pub fn rfind_char(s: &str, needle: &str) -> isize {
    match s.rfind(needle) {
        Some(b) => py_len(&s[..b]) as isize,
        None => -1,
    }
}

/// `s[start_char:]` as an owned string (`start_char` may be past the end).
pub fn py_tail(s: &str, start_char: usize) -> &str {
    &s[byte_at_char(s, start_char)..]
}

/// Python `str.splitlines(keepends=True)`.
///
/// Line boundaries are `\n`, `\r\n`, `\r`, `\x0b`, `\x0c`, `\x1c`, `\x1d`,
/// `\x1e`, `\x85`, U+2028 and U+2029. A trailing boundary does not produce an
/// empty final line, and an empty string has no lines.
pub fn splitlines_keepends(s: &str) -> Vec<&str> {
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
            out.push(&s[start..end]);
            start = end;
            i = end;
        } else {
            i += n;
        }
    }
    if start < b.len() {
        out.push(&s[start..]);
    }
    out
}

/// Map from byte offset to code-point offset (`s.len() + 1` entries).
pub fn byte_to_char(s: &str) -> Vec<usize> {
    let mut map = vec![0usize; s.len() + 1];
    for (ci, (bi, ch)) in s.char_indices().enumerate() {
        for k in 0..ch.len_utf8() {
            map[bi + k] = ci;
        }
    }
    map[s.len()] = s.chars().count();
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitlines_matches_python_boundaries() {
        assert_eq!(splitlines_keepends(""), Vec::<&str>::new());
        assert_eq!(splitlines_keepends("a"), vec!["a"]);
        assert_eq!(splitlines_keepends("a\n"), vec!["a\n"]);
        assert_eq!(
            splitlines_keepends("a\r\nb\rc\n"),
            vec!["a\r\n", "b\r", "c\n"]
        );
        assert_eq!(
            splitlines_keepends("a\u{85}b\u{2028}c\u{2029}"),
            vec!["a\u{85}", "b\u{2028}", "c\u{2029}"]
        );
        assert_eq!(
            splitlines_keepends("a\x0bb\x0cc\x1c"),
            vec!["a\x0b", "b\x0c", "c\x1c"]
        );
        assert_eq!(splitlines_keepends("a\n\nb"), vec!["a\n", "\n", "b"]);
    }

    #[test]
    fn slices_and_finds_are_code_point_based() {
        let s = "é日本x";
        assert_eq!(py_len(s), 4);
        assert_eq!(py_slice_to(s, 2), "é日");
        assert_eq!(py_slice_to(s, -1), "é日本");
        assert_eq!(py_slice_to(s, -9), "");
        assert_eq!(py_slice_to(s, 99), s);
        assert_eq!(py_get_slice(s, Some(1), Some(3)), "日本");
        assert_eq!(py_tail(s, 3), "x");
        assert_eq!(find_char(s, "本"), 2);
        assert_eq!(find_char_from(s, "x", 4), -1);
        assert_eq!(rfind_char("aéaé", "a"), 2);
        assert_eq!(py_strip(" \u{a0}x\x1f\u{3000}"), "x");
        assert_eq!(rstrip_chars("ab\r\n\r\n", &['\r', '\n']), "ab");
        assert_eq!(lstrip_chars(" \t>a", &[' ', '\t']), ">a");
        let m = byte_to_char("éa");
        assert_eq!((m[0], m[1], m[2], m[3]), (0, 0, 1, 2));
    }
}
