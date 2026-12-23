//! Origin / Host header validators from `scripts/vault_graph.py` (lines 8344-8476).
//!
//! Includes the slice of CPython 3.13's `urllib.parse.urlsplit` these functions
//! rely on (`.scheme`, `.hostname`, `.port`, including the 3.13 bracketed-host
//! validation and the NFKC netloc check), and the `int()` parsing of
//! `ANTIGRAVITY_SIDECAR_WEB_PORT`. Environment lookups are passed in as a
//! closure so the parity tests can vary them per case without touching the
//! process environment.

use once_cell::sync::Lazy;
use regex::Regex;

use super::pytext::py_strip;

const ALLOWED_DOMAIN_SUFFIXES: &[&str] = &[];
const ALLOWED_URI_SCHEMES: &[&str] = &["vscode-webview://", "vscode-file://"];
const LOCAL_VM_DOMAIN_SUFFIXES: &[&str] = &[".linux.test"];

static SAFE_HOSTNAME_LABEL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\A[a-z0-9-]+(?:\.[a-z0-9-]+)*\z").unwrap());
static SAFE_URI_SCHEME_TAIL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\A[A-Za-z0-9._:/-]+\z").unwrap());
// Python's `$` also matches just before a trailing newline.
static VALID_CONVERSATION_ID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\A[A-Za-z0-9][A-Za-z0-9_-]{0,127}(?:\n)?\z").unwrap());
// Python's `\s` on `str` also matches U+001C..U+001F.
static TOKEN_QUERY_REDACT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)([?&]token=)[^&\s\x1C-\x1F"']+"#).unwrap());
static IPV_FUTURE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\A[vV][a-fA-F0-9]+\..+\z").unwrap());

/// Code points whose NFKC mapping contains one of `/ ? # @ :` (Unicode 15.1,
/// the table CPython 3.13 normalizes against). `_checknetloc` rejects these.
const NFKC_DELIMITER_CHARS: &[u32] = &[
    0x2047, 0x2048, 0x2049, 0x2100, 0x2101, 0x2105, 0x2106, 0x2A74, 0xFE13, 0xFE16, 0xFE55, 0xFE56,
    0xFE5F, 0xFE6B, 0xFF03, 0xFF0F, 0xFF1A, 0xFF1F, 0xFF20,
];

/// Inclusive runs of ten Unicode decimal digits (`Nd`) where `cp - start` is
/// the digit value, so `int()` accepts them the way CPython does.
const DECIMAL_DIGIT_RUNS: &[(u32, u32)] = &[
    (0x0030, 0x0039),
    (0x0660, 0x0669),
    (0x06F0, 0x06F9),
    (0x07C0, 0x07C9),
    (0x0966, 0x096F),
    (0x09E6, 0x09EF),
    (0x0A66, 0x0A6F),
    (0x0AE6, 0x0AEF),
    (0x0B66, 0x0B6F),
    (0x0BE6, 0x0BEF),
    (0x0C66, 0x0C6F),
    (0x0CE6, 0x0CEF),
    (0x0D66, 0x0D6F),
    (0x0DE6, 0x0DEF),
    (0x0E50, 0x0E59),
    (0x0ED0, 0x0ED9),
    (0x0F20, 0x0F29),
    (0x1040, 0x1049),
    (0x1090, 0x1099),
    (0x17E0, 0x17E9),
    (0x1810, 0x1819),
    (0x1946, 0x194F),
    (0x19D0, 0x19D9),
    (0x1A80, 0x1A89),
    (0x1A90, 0x1A99),
    (0x1B50, 0x1B59),
    (0x1BB0, 0x1BB9),
    (0x1C40, 0x1C49),
    (0x1C50, 0x1C59),
    (0xA620, 0xA629),
    (0xA8D0, 0xA8D9),
    (0xA900, 0xA909),
    (0xA9D0, 0xA9D9),
    (0xA9F0, 0xA9F9),
    (0xAA50, 0xAA59),
    (0xABF0, 0xABF9),
    (0xFF10, 0xFF19),
    (0x104A0, 0x104A9),
    (0x10D30, 0x10D39),
    (0x11066, 0x1106F),
    (0x110F0, 0x110F9),
    (0x11136, 0x1113F),
    (0x111D0, 0x111D9),
    (0x112F0, 0x112F9),
    (0x11450, 0x11459),
    (0x114D0, 0x114D9),
    (0x11650, 0x11659),
    (0x116C0, 0x116C9),
    (0x11730, 0x11739),
    (0x118E0, 0x118E9),
    (0x11950, 0x11959),
    (0x11C50, 0x11C59),
    (0x11D50, 0x11D59),
    (0x11DA0, 0x11DA9),
    (0x11F50, 0x11F59),
    (0x16A60, 0x16A69),
    (0x16AC0, 0x16AC9),
    (0x16B50, 0x16B59),
    (0x1D7CE, 0x1D7D7),
    (0x1D7D8, 0x1D7E1),
    (0x1D7E2, 0x1D7EB),
    (0x1D7EC, 0x1D7F5),
    (0x1D7F6, 0x1D7FF),
    (0x1E140, 0x1E149),
    (0x1E2F0, 0x1E2F9),
    (0x1E4F0, 0x1E4F9),
    (0x1E950, 0x1E959),
    (0x1FBF0, 0x1FBF9),
];

pub type GetEnv<'a> = &'a dyn Fn(&str) -> Option<String>;

fn real_env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

// ---------------------------------------------------------------------------
// CPython 3.13 urllib.parse.urlsplit, the parts these validators use
// ---------------------------------------------------------------------------

fn value_error(message: impl std::fmt::Display) -> String {
    format!("ValueError: {message}")
}

/// `_checknetloc`: reject non-ASCII netlocs whose NFKC normalization
/// introduces one of `/ ? # @ :`.
fn check_netloc(netloc: &str) -> Result<(), String> {
    if netloc.is_ascii() {
        return Ok(());
    }
    let squeezed: String = netloc
        .chars()
        .filter(|c| !matches!(c, '@' | ':' | '#' | '?'))
        .collect();
    if squeezed
        .chars()
        .any(|c| NFKC_DELIMITER_CHARS.contains(&(c as u32)))
    {
        return Err(value_error(format!(
            "netloc '{netloc}' contains invalid characters under NFKC normalization"
        )));
    }
    Ok(())
}

/// `ipaddress.IPv4Address` text parsing as CPython 3.13 does it (four decimal
/// octets, no leading zeros, each 0..=255). Only success or failure matters.
fn parse_ipv4(text: &str) -> Result<u32, String> {
    if text.is_empty() {
        return Err("Address cannot be empty".to_string());
    }
    let octets: Vec<&str> = text.split('.').collect();
    if octets.len() != 4 {
        return Err(format!("Expected 4 octets in {}", py_repr(text)));
    }
    let mut value: u32 = 0;
    for octet in octets {
        if octet.is_empty() {
            return Err("Empty octet not permitted".to_string());
        }
        if !octet.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!(
                "Only decimal digits permitted in {}",
                py_repr(octet)
            ));
        }
        if octet.len() > 3 {
            return Err(format!("At most 3 digits permitted in {}", py_repr(octet)));
        }
        if octet.len() > 1 && octet.starts_with('0') {
            return Err(format!(
                "Leading zeros are not permitted in {}",
                py_repr(octet)
            ));
        }
        let parsed: u32 = octet.parse().map_err(|_| "octet".to_string())?;
        if parsed > 255 {
            return Err(format!("Octet {parsed} (> 255) not permitted"));
        }
        value = (value << 8) | parsed;
    }
    Ok(value)
}

/// `ipaddress.IPv6Address._parse_hextet`.
fn parse_hextet(hextet: &str) -> Result<u16, String> {
    if hextet.is_empty() || !hextet.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("Only hex digits permitted in {}", py_repr(hextet)));
    }
    if hextet.len() > 4 {
        return Err(format!(
            "At most 4 characters permitted in {}",
            py_repr(hextet)
        ));
    }
    u16::from_str_radix(hextet, 16).map_err(|e| e.to_string())
}

/// `ipaddress.IPv6Address._ip_int_from_string`, plus the optional `%zone`
/// suffix `IPv6Address.__init__` splits off first.
fn parse_ipv6(text: &str) -> Result<u128, String> {
    let addr = match text.split_once('%') {
        Some((addr, _zone)) => addr,
        None => text,
    };
    if addr.is_empty() {
        return Err("Address cannot be empty".to_string());
    }
    if addr.chars().count() > 45 {
        return Err(format!(
            "At most 45 characters expected in {}",
            py_repr(addr)
        ));
    }
    const HEXTET_COUNT: usize = 8;
    // Owned: the IPv4 tail is rewritten into two hextet strings below.
    let mut parts: Vec<String> = addr
        .splitn(HEXTET_COUNT + 2, ':')
        .map(str::to_string)
        .collect();
    if parts.len() < 3 {
        return Err(format!("At least 3 parts expected in {}", py_repr(addr)));
    }
    if parts.last().is_some_and(|last| last.contains('.')) {
        let tail = parts.pop().unwrap_or_default();
        let ipv4_int = parse_ipv4(&tail).map_err(|exc| format!("{exc} in {}", py_repr(addr)))?;
        parts.push(format!("{:x}", (ipv4_int >> 16) & 0xFFFF));
        parts.push(format!("{:x}", ipv4_int & 0xFFFF));
    }
    if parts.len() > HEXTET_COUNT + 1 {
        return Err(format!(
            "At most {} colons permitted in {}",
            HEXTET_COUNT,
            py_repr(addr)
        ));
    }

    let mut skip_index: Option<usize> = None;
    for (i, part) in parts
        .iter()
        .enumerate()
        .take(parts.len().saturating_sub(1))
        .skip(1)
    {
        if part.is_empty() {
            if skip_index.is_some() {
                return Err(format!("At most one '::' permitted in {}", py_repr(addr)));
            }
            skip_index = Some(i);
        }
    }

    let (parts_hi, parts_lo, parts_skipped): (usize, usize, usize);
    if let Some(skip) = skip_index {
        let mut hi = skip;
        let mut lo = parts.len() - skip - 1;
        if parts[0].is_empty() {
            hi -= 1;
            if hi > 0 {
                return Err(format!(
                    "Leading ':' only permitted as part of '::' in {}",
                    py_repr(addr)
                ));
            }
        }
        if parts.last().is_some_and(|last| last.is_empty()) {
            lo -= 1;
            if lo > 0 {
                return Err(format!(
                    "Trailing ':' only permitted as part of '::' in {}",
                    py_repr(addr)
                ));
            }
        }
        let skipped = HEXTET_COUNT as i64 - (hi + lo) as i64;
        if skipped < 1 {
            return Err(format!(
                "Expected at most {} other parts with '::' in {}",
                HEXTET_COUNT - 1,
                py_repr(addr)
            ));
        }
        parts_hi = hi;
        parts_lo = lo;
        parts_skipped = skipped as usize;
    } else {
        if parts.len() != HEXTET_COUNT {
            return Err(format!(
                "Exactly {} parts expected without '::' in {}",
                HEXTET_COUNT,
                py_repr(addr)
            ));
        }
        if parts[0].is_empty() {
            return Err(format!(
                "Leading ':' only permitted as part of '::' in {}",
                py_repr(addr)
            ));
        }
        if parts.last().is_some_and(|last| last.is_empty()) {
            return Err(format!(
                "Trailing ':' only permitted as part of '::' in {}",
                py_repr(addr)
            ));
        }
        parts_hi = parts.len();
        parts_lo = 0;
        parts_skipped = 0;
    }

    let mut ip: u128 = 0;
    for part in &parts[..parts_hi] {
        ip = (ip << 16) | u128::from(parse_hextet(part)?);
    }
    ip <<= 16 * parts_skipped;
    for part in &parts[parts.len() - parts_lo..] {
        ip = (ip << 16) | u128::from(parse_hextet(part)?);
    }
    Ok(ip)
}

/// `ipaddress.ip_address`: IPv4 or IPv6, nothing else.
fn check_bracketed_host(hostname: &str) -> Result<(), String> {
    if hostname.starts_with('v') || hostname.starts_with('V') {
        if IPV_FUTURE_RE.is_match(hostname) {
            return Ok(());
        }
        return Err(value_error("IPvFuture address is invalid"));
    }
    if parse_ipv4(hostname).is_ok() {
        return Err(value_error("An IPv4 address cannot be in brackets"));
    }
    parse_ipv6(hostname).map(|_| ()).map_err(value_error)
}

/// `_check_bracketed_netloc` (new in CPython 3.13).
fn check_bracketed_netloc(netloc: &str) -> Result<(), String> {
    let hostinfo = netloc.rsplit_once('@').map_or(netloc, |(_, after)| after);
    match hostinfo.split_once('[') {
        Some((before, bracketed)) => {
            if !before.is_empty() {
                return Err(value_error("Invalid IPv6 URL"));
            }
            let (hostname, after) = bracketed.split_once(']').unwrap_or((bracketed, ""));
            if !after.is_empty() && !after.starts_with(':') {
                return Err(value_error("Invalid IPv6 URL"));
            }
            check_bracketed_host(hostname)
        }
        None => check_bracketed_host(hostinfo.split(':').next().unwrap_or("")),
    }
}

/// `urllib.parse.urlsplit(url).netloc` with the scheme; `Err` carries the
/// `ValueError`s `urlsplit` raises.
fn urlsplit_netloc(url: &str) -> Result<(String, String), String> {
    let mut scheme = String::new();
    let url: String = url
        .trim_start_matches(|c: char| (c as u32) <= 0x20)
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let mut rest: &str = &url;
    if let Some(colon) = url.find(':') {
        let first_is_alpha = url.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        let scheme_ok = url[..colon]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
        if colon > 0 && first_is_alpha && scheme_ok {
            scheme = url[..colon].to_lowercase();
            rest = &url[colon + 1..];
        }
    }
    let netloc: &str = if let Some(after) = rest.strip_prefix("//") {
        let delim = after
            .char_indices()
            .find(|(_, c)| matches!(c, '/' | '?' | '#'))
            .map_or(after.len(), |(i, _)| i);
        let netloc = &after[..delim];
        if netloc.contains('[') != netloc.contains(']') {
            return Err(value_error("Invalid IPv6 URL"));
        }
        if netloc.contains('[') && netloc.contains(']') {
            check_bracketed_netloc(netloc)?;
        }
        netloc
    } else {
        ""
    };
    check_netloc(netloc)?;
    Ok((scheme, netloc.to_string()))
}

/// `SplitResult._hostinfo`: `(hostname, port_text)` from the netloc.
fn hostinfo(netloc: &str) -> (String, Option<String>) {
    let hostinfo = netloc.rsplit_once('@').map_or(netloc, |(_, after)| after);
    let (hostname, port) = match hostinfo.split_once('[') {
        Some((_, bracketed)) => {
            let (hostname, after) = bracketed.split_once(']').unwrap_or((bracketed, ""));
            let port = after.split_once(':').map_or("", |(_, p)| p);
            (hostname, port)
        }
        None => hostinfo.split_once(':').unwrap_or((hostinfo, "")),
    };
    (
        hostname.to_string(),
        if port.is_empty() {
            None
        } else {
            Some(port.to_string())
        },
    )
}

/// `SplitResult.hostname`.
fn hostname_property(hostname: &str) -> Option<String> {
    if hostname.is_empty() {
        return None;
    }
    // A scoped IPv6 address keeps its zone suffix un-lowercased.
    Some(match hostname.split_once('%') {
        Some((addr, zone)) => format!("{}%{}", addr.to_lowercase(), zone),
        None => hostname.to_lowercase(),
    })
}

/// `SplitResult.port`; the two `ValueError` messages are surfaced to callers.
fn port_property(port_text: Option<&str>) -> Result<Option<i64>, String> {
    let Some(port) = port_text else {
        return Ok(None);
    };
    // `port.isdigit() and port.isascii()`: only ASCII digits parse.
    let parsed: Option<i128> = if port.bytes().all(|b| b.is_ascii_digit()) {
        Some(
            port.bytes()
                .fold(0i128, |acc, b| acc * 10 + i128::from(b - b'0')),
        )
    } else {
        None
    };
    let Some(parsed) = parsed else {
        return Err(value_error(format!(
            "Port could not be cast to integer value as {}",
            py_repr(port)
        )));
    };
    if !(0..=65535).contains(&parsed) {
        return Err(value_error("Port out of range 0-65535"));
    }
    Ok(Some(parsed as i64))
}

// ---------------------------------------------------------------------------
// Python scalar helpers
// ---------------------------------------------------------------------------

fn decimal_digit_value(c: char) -> Option<u8> {
    if c.is_ascii_digit() {
        return Some(c as u8 - b'0');
    }
    let cp = c as u32;
    DECIMAL_DIGIT_RUNS
        .iter()
        .find(|(start, end)| (*start..=*end).contains(&cp))
        .map(|(start, _)| (cp - start) as u8)
}

fn is_py_printable(c: char) -> bool {
    if (c as u32) < 0x20 || c == '\x7f' {
        return false;
    }
    if (c as u32) < 0x7f {
        return true;
    }
    // Separators other than space, format controls, private use, unassigned
    // and surrogates are the non-printables that matter for repr() here.
    !matches!(c as u32,
        0x80..=0xA0
            | 0x0378..=0x0379 | 0x0380..=0x0383 | 0x038B | 0x038D | 0x03A2
            | 0x2000..=0x200F | 0x2028..=0x202F | 0x205F..=0x206F
            | 0x1680 | 0x3000
            | 0xD800..=0xF8FF | 0xFDD0..=0xFDEF | 0xFEFF
            | 0xFFF9..=0xFFFB | 0xE0000..=0xE0FFF | 0x110BD | 0x110CD)
        && !(0xFFFE..=0xFFFF).contains(&(c as u32))
        && ((c as u32) & 0xFFFE) != 0xFFFE
}

/// `repr()` of a `str` (quote choice and escapes as CPython prints them).
pub fn py_repr(s: &str) -> String {
    let has_single = s.contains('\'');
    let has_double = s.contains('"');
    let quote = if has_single && !has_double { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if is_py_printable(c) => out.push(c),
            c if (c as u32) < 0x100 => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if (c as u32) < 0x10000 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push_str(&format!("\\U{:08x}", c as u32)),
        }
    }
    out.push(quote);
    out
}

/// `int(text)` with CPython's grammar: surrounding whitespace, optional
/// sign, ASCII or `Nd` digits, single underscores between digits.
///
/// `int()` strips exactly Unicode `White_Space` (Rust's `char::is_whitespace`);
/// unlike `str.strip()` it does not strip U+001C..U+001F.
pub fn py_int(text: &str) -> Option<i128> {
    let stripped = text.trim();
    let chars: Vec<char> = stripped.chars().collect();
    let mut index = 0usize;
    let mut negative = false;
    if index < chars.len() && matches!(chars[index], '+' | '-') {
        negative = chars[index] == '-';
        index += 1;
    }
    let mut digits: Vec<u8> = Vec::new();
    let mut previous_underscore = true;
    while index < chars.len() {
        let c = chars[index];
        if let Some(d) = decimal_digit_value(c) {
            digits.push(d);
            previous_underscore = false;
        } else if c == '_' {
            if previous_underscore {
                return None;
            }
            previous_underscore = true;
        } else {
            return None;
        }
        index += 1;
    }
    if digits.is_empty() || previous_underscore {
        return None;
    }
    let mut value: i128 = 0;
    for d in digits {
        value = value.checked_mul(10)?.checked_add(i128::from(d))?;
    }
    Some(if negative { -value } else { value })
}

fn py_int_env(getenv: GetEnv<'_>, key: &str, default: &str) -> Result<i128, String> {
    let raw = getenv(key).unwrap_or_else(|| default.to_string());
    py_int(&raw).ok_or_else(|| {
        value_error(format!(
            "invalid literal for int() with base 10: {}",
            py_repr(&raw)
        ))
    })
}

// ---------------------------------------------------------------------------
// Host names
// ---------------------------------------------------------------------------

fn hostname_of_this_machine() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim_end_matches('\n').to_string())
        .unwrap_or_default()
}

/// Emulation of `socket.getfqdn()` without FFI: the first name listed for
/// this host in `/etc/hosts`, else the hostname itself (what `getaddrinfo`
/// with `AI_CANONNAME` returns for an `/etc/hosts`-only resolver).
fn fqdn_of_this_machine() -> String {
    let hostname = hostname_of_this_machine();
    if let Ok(hosts) = std::fs::read_to_string("/etc/hosts") {
        for line in hosts.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let mut fields = line.split_whitespace();
            let Some(first_name) = fields.nth(1) else {
                continue;
            };
            if line
                .split_whitespace()
                .skip(1)
                .any(|name| name.eq_ignore_ascii_case(&hostname))
            {
                return first_name.to_string();
            }
        }
    }
    hostname
}

/// Port of `_get_local_hostnames` (line 8347). `getfqdn` is emulated through
/// `/etc/hosts`, which can differ from `getaddrinfo` on resolvers that use
/// DNS or mDNS.
fn get_local_hostnames() -> Vec<String> {
    let mut names: Vec<String> = ["127.0.0.1", "localhost", "::1"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for candidate in [hostname_of_this_machine(), fqdn_of_this_machine()] {
        let cand = py_strip(&candidate)
            .to_lowercase()
            .trim_end_matches('.')
            .to_string();
        if !cand.is_empty() && SAFE_HOSTNAME_LABEL_RE.is_match(&cand) {
            names.push(cand);
        }
    }
    names
}

/// Port of `_is_local_hostname` (line 8363).
fn is_local_hostname(hostname: &str) -> bool {
    let normalized = py_strip(hostname).to_lowercase();
    let normalized = normalized.trim_end_matches('.');
    if normalized.is_empty() {
        return false;
    }
    if get_local_hostnames().iter().any(|name| name == normalized) {
        return true;
    }
    LOCAL_VM_DOMAIN_SUFFIXES
        .iter()
        .any(|suffix| normalized == &suffix[1..] || normalized.ends_with(suffix))
}

fn matches_allowed_domain(hostname: &str) -> bool {
    ALLOWED_DOMAIN_SUFFIXES
        .iter()
        .any(|suffix| hostname == &suffix[1..] || hostname.ends_with(suffix))
}

// ---------------------------------------------------------------------------
// Exported ports
// ---------------------------------------------------------------------------

/// Port of `resolve_allowed_origin` (line 8379) with the environment passed in.
pub fn resolve_allowed_origin_with(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
    getenv: GetEnv<'_>,
) -> Result<Option<String>, String> {
    let Some(origin) = origin else {
        return Ok(None);
    };
    if origin.is_empty() || origin.contains('\r') || origin.contains('\n') {
        return Ok(None);
    }
    for prefix in ALLOWED_URI_SCHEMES {
        if let Some(tail) = origin.strip_prefix(prefix) {
            if tail.is_empty() || SAFE_URI_SCHEME_TAIL_RE.is_match(tail) {
                return Ok(Some(format!("{prefix}{tail}")));
            }
            return Ok(None);
        }
    }
    let Ok((scheme, netloc)) = urlsplit_netloc(&origin) else {
        return Ok(None);
    };
    let scheme = scheme.to_lowercase();
    let Some(hostname) = hostname_property(&hostinfo(&netloc).0) else {
        return Ok(None);
    };
    if !(scheme == "http" || scheme == "https") {
        return Ok(None);
    }
    if hostname != "::1" && !SAFE_HOSTNAME_LABEL_RE.is_match(&hostname) {
        return Ok(None);
    }
    let port_num: Option<i128> = port_property(hostinfo(&netloc).1.as_deref())?.map(i128::from);
    let expected_port: i128 = match allowed_port {
        Some(p) => i128::from(p),
        None => py_int_env(getenv, "ANTIGRAVITY_SIDECAR_WEB_PORT", "8765")?,
    };
    if is_local_hostname(&hostname) {
        if !allow_any_local_port && port_num != Some(expected_port) {
            return Ok(None);
        }
    } else if !matches_allowed_domain(&hostname) {
        return Ok(None);
    }
    let host_part = if hostname.contains(':') {
        format!("[{hostname}]")
    } else {
        hostname.clone()
    };
    Ok(Some(match port_num {
        Some(p) => format!("{scheme}://{host_part}:{p}"),
        None => format!("{scheme}://{host_part}"),
    }))
}

/// Port of `resolve_allowed_origin` (line 8379): validate an Origin header and
/// return a canonical, CR/LF-free origin string. `allowed_port` defaults to
/// `None` in the source.
pub fn resolve_allowed_origin(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> Result<Option<String>, String> {
    resolve_allowed_origin_with(origin, allowed_port, allow_any_local_port, &real_env)
}

/// Port of `is_allowed_origin` (line 8424) with the environment passed in.
pub fn is_allowed_origin_with(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
    getenv: GetEnv<'_>,
) -> Result<bool, String> {
    Ok(resolve_allowed_origin_with(origin, allowed_port, allow_any_local_port, getenv)?.is_some())
}

/// Port of `is_allowed_origin` (line 8424): validate whether the requesting
/// Origin header is authorized.
pub fn is_allowed_origin(
    origin: Option<String>,
    allowed_port: Option<i64>,
    allow_any_local_port: bool,
) -> Result<bool, String> {
    is_allowed_origin_with(origin, allowed_port, allow_any_local_port, &real_env)
}

/// Port of `is_valid_conversation_id` (line 8445): validate that a
/// conversationId cannot be interpreted as a CLI flag.
pub fn is_valid_conversation_id(conv_id: Option<String>) -> Result<bool, String> {
    match conv_id {
        None => Ok(false),
        Some(id) => Ok(!id.is_empty() && VALID_CONVERSATION_ID_RE.is_match(&id)),
    }
}

/// Port of `redact_token_in_log` (line 8452): redact `?token=...` query
/// parameters from server log lines.
pub fn redact_token_in_log(text: String) -> Result<String, String> {
    Ok(TOKEN_QUERY_REDACT_RE
        .replace_all(&text, "$1[REDACTED]")
        .into_owned())
}

/// Port of `is_valid_host_header` (line 8457) with the environment passed in.
pub fn is_valid_host_header_with(
    host_header: Option<String>,
    allowed_port: Option<i64>,
    _getenv: GetEnv<'_>,
) -> Result<bool, String> {
    let Some(host_header) = host_header else {
        return Ok(false);
    };
    if host_header.is_empty() {
        return Ok(false);
    }
    let raw = py_strip(&host_header).to_lowercase();
    let Ok((_scheme, netloc)) = urlsplit_netloc(&format!("http://{raw}")) else {
        return Ok(false);
    };
    let (host_text, port_text) = hostinfo(&netloc);
    let Some(hostname) = hostname_property(&host_text) else {
        return Ok(false);
    };
    if is_local_hostname(&hostname) {
        let port = port_property(port_text.as_deref())?;
        if let (Some(port), Some(allowed)) = (port, allowed_port)
            && port != allowed
        {
            return Ok(false);
        }
        return Ok(true);
    }
    Ok(matches_allowed_domain(&hostname))
}

/// Port of `is_valid_host_header` (line 8457): validate the HTTP Host header
/// to prevent DNS rebinding attacks. `allowed_port` defaults to `None`.
pub fn is_valid_host_header(
    host_header: Option<String>,
    allowed_port: Option<i64>,
) -> Result<bool, String> {
    is_valid_host_header_with(host_header, allowed_port, &real_env)
}

/// Oracle-driven parity tests against `tests/vectors_origin.json`
/// (`{"fn", "args": {...}, "env": {...}|null, "expected": {"status": "ok",
/// "value"} | {"status": "err", "message"}}`), generated from the live Python.
#[cfg(test)]
mod oracle_tests {
    use super::*;

    const VECTORS: &str = include_str!("../../tests/vectors_origin.json");

    fn run_case(case: &serde_json::Value) -> Result<serde_json::Value, String> {
        // The generator stores the port as a bare string: "env": "9999" is
        // ANTIGRAVITY_SIDECAR_WEB_PORT=9999; null means unset.
        let env = case.get("env").cloned().unwrap_or(serde_json::Value::Null);
        let getenv = |key: &str| -> Option<String> {
            if key == "ANTIGRAVITY_SIDECAR_WEB_PORT"
                && let Some(port) = env.as_str()
            {
                return Some(port.to_string());
            }
            env.as_object()
                .and_then(|m| m.get(key))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        let args = &case["args"];
        let s = |k: &str| args[k].as_str().map(str::to_string);
        let i = |k: &str| args[k].as_i64();
        let b = |k: &str| args[k].as_bool().unwrap_or(false);
        match case["fn"].as_str().unwrap_or("") {
            "resolve_allowed_origin" => resolve_allowed_origin_with(
                s("origin"),
                i("allowed_port"),
                b("allow_any_local_port"),
                &getenv,
            )
            .map(|v| {
                v.map(serde_json::Value::String)
                    .unwrap_or(serde_json::Value::Null)
            }),
            "is_allowed_origin" => is_allowed_origin_with(
                s("origin"),
                i("allowed_port"),
                b("allow_any_local_port"),
                &getenv,
            )
            .map(serde_json::Value::Bool),
            "is_valid_conversation_id" => {
                is_valid_conversation_id(s("conv_id")).map(serde_json::Value::Bool)
            }
            "redact_token_in_log" => {
                redact_token_in_log(s("text").unwrap_or_default()).map(serde_json::Value::String)
            }
            "is_valid_host_header" => {
                is_valid_host_header_with(s("host_header"), i("allowed_port"), &getenv)
                    .map(serde_json::Value::Bool)
            }
            other => Err(format!("unknown fn {other}")),
        }
    }

    #[test]
    fn origin_host_conversation_redact_match_python() {
        let vectors: serde_json::Value =
            serde_json::from_str(VECTORS).unwrap_or(serde_json::Value::Null);
        let cases = vectors["vectors"].as_array().cloned().unwrap_or_default();
        assert!(cases.len() > 6000, "vectors missing");
        let mut per_fn: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
        let mut first_failures: Vec<String> = Vec::new();
        for case in &cases {
            let got = match run_case(case) {
                Ok(v) => serde_json::json!({"status": "ok", "value": v}),
                Err(message) => serde_json::json!({"status": "err", "message": message}),
            };
            let want = &case["expected"];
            let entry = per_fn
                .entry(case["fn"].as_str().unwrap_or("").to_string())
                .or_insert((0, 0));
            entry.1 += 1;
            let matches = got["status"] == want["status"]
                && match (want["status"].as_str(), got["status"].as_str()) {
                    (Some("ok"), Some("ok")) => got["value"] == want["value"],
                    (Some("err"), Some("err")) => {
                        // The driver compares exception types; the messages are held to the same bar here.
                        got["message"]
                            .as_str()
                            .is_some_and(|g| g == want["message"].as_str().unwrap_or(""))
                    }
                    _ => false,
                };
            if matches {
                entry.0 += 1;
            } else if first_failures.len() < 12 {
                first_failures.push(format!(
                    "{} args={} env={} expected={} got={}",
                    case["fn"], case["args"], case["env"], want, got
                ));
            }
        }
        for (function, (passed, total)) in &per_fn {
            eprintln!("{function}: {passed}/{total}");
        }
        assert!(
            first_failures.is_empty(),
            "{} mismatching vectors, first ones:\n{}",
            cases.len() - per_fn.values().map(|(p, _)| p).sum::<usize>(),
            first_failures.join("\n")
        );
    }
}
