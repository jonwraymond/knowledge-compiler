//! RFC 3339 / `datetime.fromisoformat` semantics for the OKF helpers.

use super::util::{chars, is_num_marker};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UtcDt {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub micro: u32,
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Days from 1970-01-01 (Howard Hinnant's civil calendar algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

impl UtcDt {
    fn from_days(days: i64, hour: u32, minute: u32, second: u32, micro: u32) -> Option<Self> {
        let (year, month, day) = civil_from_days(days);
        if !(1..=9999).contains(&year) {
            return None;
        }
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        if hour > 23 || minute > 59 || second > 59 || micro > 999_999 {
            return None;
        }
        Some(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            micro,
        })
    }

    pub fn isoformat(&self) -> String {
        let mut out = format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        );
        if self.micro != 0 {
            out.push_str(&format!(".{:06}", self.micro));
        }
        out.push_str("+00:00");
        out
    }

    pub fn marker(&self) -> Value {
        json!({"$datetime": self.isoformat()})
    }

    pub fn now_utc() -> Self {
        let duration = match std::env::var("RUST_ANYTHING_NOW_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
        {
            Some(ms) => std::time::Duration::from_millis(ms),
            None => std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default(),
        };
        let total_secs = duration.as_secs() as i64;
        let micro = duration.subsec_micros();
        let days = total_secs.div_euclid(86400);
        let rem = total_secs.rem_euclid(86400);
        let hour = (rem / 3600) as u32;
        let minute = ((rem % 3600) / 60) as u32;
        let second = (rem % 60) as u32;
        UtcDt::from_days(days, hour, minute, second, micro).unwrap_or(UtcDt {
            year: 1970,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            micro: 0,
        })
    }
}

fn parse_digits(cs: &[char], start: usize, len: usize) -> Option<i64> {
    if start + len > cs.len() {
        return None;
    }
    let mut v: i64 = 0;
    for &c in &cs[start..start + len] {
        if !c.is_ascii_digit() {
            return None;
        }
        v = v * 10 + (c as u8 - b'0') as i64;
    }
    Some(v)
}

fn valid_date(y: i64, m: u32, d: u32) -> bool {
    (1..=9999).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m)
}

/// `_ISO_DATE_ONLY_RE` full match, with exact capture groups.
pub fn iso_date_only(s: &str) -> Option<(i64, u32, u32)> {
    let cs = chars(s);
    if cs.len() != 10 || cs[4] != '-' || cs[7] != '-' {
        return None;
    }
    let y = parse_digits(&cs, 0, 4)?;
    let m = parse_digits(&cs, 5, 2)? as u32;
    let d = parse_digits(&cs, 8, 2)? as u32;
    if !valid_date(y, m, d) {
        return None;
    }
    Some((y, m, d))
}

/// `_ISO_DATETIME_WITH_OFFSET_RE` full match.
pub fn iso_datetime_with_offset(s: &str) -> bool {
    let cs = chars(s);
    if cs.len() < 20 {
        return false;
    }
    if parse_digits(&cs, 0, 4).is_none() || cs[4] != '-' || cs[7] != '-' {
        return false;
    }
    if parse_digits(&cs, 5, 2).is_none() || parse_digits(&cs, 8, 2).is_none() {
        return false;
    }
    if cs[10] != 'T' && cs[10] != 't' {
        return false;
    }
    if parse_digits(&cs, 11, 2).is_none() || cs[13] != ':' || parse_digits(&cs, 14, 2).is_none() {
        return false;
    }
    if cs[16] != ':' || parse_digits(&cs, 17, 2).is_none() {
        return false;
    }
    let mut i = 19;
    if i < cs.len() && cs[i] == '.' {
        i += 1;
        let start = i;
        while i < cs.len() && cs[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    if i >= cs.len() {
        return false;
    }
    if cs[i] == 'Z' || cs[i] == 'z' {
        return i + 1 == cs.len();
    }
    if cs[i] != '+' && cs[i] != '-' {
        return false;
    }
    i += 1;
    if parse_digits(&cs, i, 2).is_none() || i + 2 >= cs.len() || cs[i + 2] != ':' {
        return false;
    }
    if parse_digits(&cs, i + 3, 2).is_none() {
        return false;
    }
    i + 5 == cs.len()
}

fn parse_time_piece(s: &str) -> Option<(u32, u32, u32, u32)> {
    let cs = chars(s);
    let mut i = 0;
    let hour = parse_digits(&cs, i, 2)? as u32;
    i += 2;
    if i == cs.len() {
        if hour <= 23 {
            return Some((hour, 0, 0, 0));
        }
        return None;
    }
    let colon_first = cs[i] == ':';
    if colon_first {
        i += 1;
    }
    if i + 2 > cs.len() {
        return None;
    }
    let minute = parse_digits(&cs, i, 2)? as u32;
    i += 2;
    let mut micro = 0u32;
    if i == cs.len() {
        if minute <= 59 && hour <= 23 {
            return Some((hour, minute, 0, 0));
        }
        return None;
    }
    if colon_first && cs[i] == ':' {
        i += 1;
    } else if colon_first {
        return None;
    }
    if i + 2 > cs.len() {
        return None;
    }
    let second = parse_digits(&cs, i, 2)? as u32;
    i += 2;
    if i < cs.len() && (cs[i] == '.' || cs[i] == ',') {
        i += 1;
        let start = i;
        while i < cs.len() && cs[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return None;
        }
        let mut digits = String::new();
        for &c in cs[start..i].iter().take(6) {
            digits.push(c);
        }
        while digits.len() < 6 {
            digits.push('0');
        }
        micro = digits.parse::<u32>().ok()?;
    }
    if i != cs.len() {
        return None;
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some((hour, minute, second, micro))
}

fn parse_offset_piece(s: &str) -> Option<(bool, i64)> {
    let cs = chars(s);
    if cs.is_empty() {
        return None;
    }
    if cs.len() == 1 && (cs[0] == 'Z' || cs[0] == 'z') {
        return Some((false, 0));
    }
    if cs[0] != '+' && cs[0] != '-' {
        return None;
    }
    let neg = cs[0] == '-';
    let mut i = 1;
    let hour = parse_digits(&cs, i, 2)?;
    i += 2;
    let mut minute = 0i64;
    let mut second = 0i64;
    let mut micro = 0i64;
    if i < cs.len() && cs[i] == ':' {
        i += 1;
        if i + 2 > cs.len() {
            return None;
        }
        minute = parse_digits(&cs, i, 2)?;
        i += 2;
        if i < cs.len() && cs[i] == ':' {
            i += 1;
            if i + 2 > cs.len() {
                return None;
            }
            second = parse_digits(&cs, i, 2)?;
            i += 2;
            if i < cs.len() && (cs[i] == '.' || cs[i] == ',') {
                i += 1;
                let start = i;
                while i < cs.len() && cs[i].is_ascii_digit() {
                    i += 1;
                }
                if i == start {
                    return None;
                }
                let mut digits = String::new();
                for &c in cs[start..i].iter().take(6) {
                    digits.push(c);
                }
                while digits.len() < 6 {
                    digits.push('0');
                }
                micro = digits.parse::<i64>().ok()?;
            }
        } else if i < cs.len() {
            return None;
        }
    } else {
        // Basic offset `+HHMM` / `+HHMMSS`
        if i + 2 <= cs.len() {
            minute = parse_digits(&cs, i, 2)?;
            i += 2;
            if i + 2 <= cs.len() {
                second = parse_digits(&cs, i, 2)?;
                i += 2;
            }
        }
    }
    if i != cs.len() {
        return None;
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let total = ((hour * 3600 + minute * 60 + second) * 1_000_000) + micro;
    if total >= 86_400 * 1_000_000 {
        return None;
    }
    Some((neg, total))
}

/// Parse an ISO date/time string like Python `datetime.fromisoformat`.
pub fn parse_iso_string(s: &str, require_offset: bool) -> Option<UtcDt> {
    let cs = chars(s);
    if cs.len() < 8 {
        return None;
    }
    let (year, month, day, sep_pos) = if cs.len() >= 10 && cs[4] == '-' && cs[7] == '-' {
        let y = parse_digits(&cs, 0, 4)?;
        let m = parse_digits(&cs, 5, 2)? as u32;
        let d = parse_digits(&cs, 8, 2)? as u32;
        (y, m, d, 10)
    } else if parse_digits(&cs, 0, 8).is_some() {
        let y = parse_digits(&cs, 0, 4)?;
        let m = parse_digits(&cs, 4, 2)? as u32;
        let d = parse_digits(&cs, 6, 2)? as u32;
        (y, m, d, 8)
    } else {
        return None;
    };
    if !valid_date(year, month, day) {
        return None;
    }
    if sep_pos == cs.len() {
        if require_offset {
            return None;
        }
        return UtcDt::from_days(days_from_civil(year, month, day), 0, 0, 0, 0);
    }
    let sep = cs[sep_pos];
    if sep.is_ascii_digit() {
        return None;
    }
    let rest: String = cs[sep_pos + 1..].iter().collect();
    let rest_chars = chars(&rest);
    if rest_chars.is_empty() {
        return None;
    }
    // Split time and offset at the first + or - after the time starts, or trailing Z/z.
    let mut tz_pos: Option<usize> = None;
    let mut k = 0;
    while k < rest_chars.len() {
        let c = rest_chars[k];
        if c == '+' || c == '-' {
            tz_pos = Some(k);
            break;
        }
        if (c == 'Z' || c == 'z') && k + 1 == rest_chars.len() {
            tz_pos = Some(k);
            break;
        }
        k += 1;
    }
    let (time_str, tz_str) = match tz_pos {
        Some(p) => (
            rest_chars[..p].iter().collect::<String>(),
            Some(rest_chars[p..].iter().collect::<String>()),
        ),
        None => (rest.clone(), None),
    };
    if time_str.is_empty() {
        return None;
    }
    let (hour, minute, second, micro) = parse_time_piece(&time_str)?;
    if require_offset && tz_str.is_none() {
        return None;
    }
    let (neg, offset_us) = match tz_str {
        Some(ref z) => parse_offset_piece(z)?,
        None => (false, 0),
    };
    let days = days_from_civil(year, month, day);
    let local_secs = days * 86400 + hour as i64 * 3600 + minute as i64 * 60 + second as i64;
    let local_us = local_secs * 1_000_000 + micro as i64;
    let signed_offset = if neg { -offset_us } else { offset_us };
    let utc_us = local_us - signed_offset;
    let utc_days = utc_us.div_euclid(86_400_000_000);
    let rem_us = utc_us.rem_euclid(86_400_000_000);
    let hour = (rem_us / 3_600_000_000) as u32;
    let minute = ((rem_us % 3_600_000_000) / 60_000_000) as u32;
    let second = ((rem_us % 60_000_000) / 1_000_000) as u32;
    let micro = (rem_us % 1_000_000) as u32;
    UtcDt::from_days(utc_days, hour, minute, second, micro)
}

pub fn has_control_char(s: &str) -> bool {
    s.chars().any(|c| {
        (c as u32) < 32 || c == '\u{7f}' || matches!(c, '\u{85}' | '\u{2028}' | '\u{2029}')
    })
}

/// Parse a bridge value (`datetime`/`date` markers or a string).
pub fn parse_dt_value(val: &Value, require_offset: bool) -> Option<UtcDt> {
    if is_num_marker(val) {
        return None;
    }
    match val {
        Value::Object(o) if o.len() == 1 => {
            if let Some(Value::String(s)) = o.get("$py_datetime") {
                return parse_iso_string(s, require_offset);
            }
            if let Some(Value::String(s)) = o.get("$py_date") {
                let (y, m, d) = iso_date_only(s)?;
                return UtcDt::from_days(days_from_civil(y, m, d), 0, 0, 0, 0);
            }
            None
        }
        Value::String(s) => {
            if has_control_char(s) {
                return None;
            }
            let trimmed = kc_vault_shared::pytext::py_strip(s);
            if trimmed.is_empty() {
                return None;
            }
            if let Some((y, m, d)) = iso_date_only(trimmed) {
                return UtcDt::from_days(days_from_civil(y, m, d), 0, 0, 0, 0);
            }
            if require_offset && !iso_datetime_with_offset(trimmed) {
                return None;
            }
            parse_iso_string(trimmed, require_offset)
        }
        _ => None,
    }
}

/// Parse `now` for `is_stale`: a datetime marker or a Python attribute error.
pub fn parse_now_arg(now: &Option<Value>) -> Result<UtcDt, String> {
    match now {
        None => Ok(UtcDt::now_utc()),
        Some(Value::Object(o)) if o.len() == 1 => {
            if let Some(Value::String(s)) = o.get("$py_datetime") {
                if let Some(dt) = parse_iso_string(s, false) {
                    return Ok(dt);
                }
                return Ok(UtcDt::now_utc());
            }
            if o.contains_key("$py_date") {
                return Err(
                    "AttributeError: 'datetime.date' object has no attribute 'tzinfo'".to_string(),
                );
            }
            Err(format!(
                "AttributeError: '{}' object has no attribute 'tzinfo'",
                super::util::value_type_name(&Value::Object(o.clone()))
            ))
        }
        Some(v) => Err(format!(
            "AttributeError: '{}' object has no attribute 'tzinfo'",
            super::util::value_type_name(v)
        )),
    }
}
