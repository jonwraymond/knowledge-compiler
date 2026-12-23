//! Small wrappers around `fancy_regex` that mirror the Python `re` calls the
//! source makes (character offsets, `group(0)`, `findall`).

use fancy_regex::{Captures, Input, Regex};

pub fn rx(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("re.error: {e}"))
}

/// True when `pattern` matches anywhere in `text`.
pub fn search_ok(re: &Regex, text: &str) -> bool {
    matches!(re.find(text), Ok(Some(_)))
}

/// Captures group `i` as a string (empty when the group did not participate).
pub fn group<S: Input + ?Sized>(caps: &Captures<'_, S>, i: usize) -> String
where
    for<'a> S::Match<'a>: Into<&'a str>,
{
    caps.get(i)
        .map(|m| m.into().to_string())
        .unwrap_or_default()
}

/// Captures group `i` only when it participated.
pub fn group_opt<S: Input + ?Sized>(caps: &Captures<'_, S>, i: usize) -> Option<String>
where
    for<'a> S::Match<'a>: Into<&'a str>,
{
    caps.get(i).map(|m| m.into().to_string())
}

/// All non-overlapping matches with character offsets: `(start, end, text)`.
pub fn find_all_chars(re: &Regex, text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    for found in re.find_iter(text) {
        let Ok(m) = found else { break };
        let start = text[..m.start()].chars().count();
        let end = text[..m.end()].chars().count();
        out.push((start, end, m.as_str().to_string()));
    }
    out
}

/// All non-overlapping full matches as text (`re.findall` with no groups).
pub fn find_all_text(re: &Regex, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for found in re.find_iter(text) {
        let Ok(m) = found else { break };
        out.push(m.as_str().to_string());
    }
    out
}

/// The first capture group of every match (`re.findall` with one group).
pub fn find_all_group1(re: &Regex, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for found in re.captures_iter(text) {
        let Ok(caps) = found else { break };
        out.push(group(&caps, 1));
    }
    out
}
