//! Python-compatible helpers shared by the extractor port.

#![forbid(unsafe_code)]

use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

pub fn os_error(errno: i32, path: &str) -> String {
    let (class, text) = match errno {
        2 => ("FileNotFoundError", "No such file or directory"),
        13 => ("PermissionError", "Permission denied"),
        17 => ("FileExistsError", "File exists"),
        20 => ("NotADirectoryError", "Not a directory"),
        21 => ("IsADirectoryError", "Is a directory"),
        28 => ("OSError", "No space left on device"),
        30 => ("OSError", "Read-only file system"),
        40 => ("OSError", "Too many levels of symbolic links"),
        9 => ("OSError", "Bad file descriptor"),
        _ => ("OSError", "I/O error"),
    };
    format!("{class}: [Errno {errno}] {text}: '{path}'")
}

pub fn io_error(error: &std::io::Error, path: &str) -> String {
    os_error(error.raw_os_error().unwrap_or(0), path)
}

/// `str(path)` for a `pathlib.Path`.
pub fn path_str(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// `Path.as_posix()`.
pub fn as_posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// `path.relative_to(base).as_posix()`, or `Err` when it is not relative.
pub fn relative_to_posix(path: &Path, base: &Path) -> Result<String, String> {
    let mut base_iter = base.components();
    let mut path_iter = path.components();
    loop {
        match base_iter.next() {
            None => break,
            Some(part) => match path_iter.next() {
                Some(other) if part == other => {}
                _ => {
                    return Err(format!(
                        "ValueError: '{}' is not in the subpath of '{}' OR one path is relative and the other is absolute",
                        as_posix(path),
                        as_posix(base)
                    ));
                }
            },
        }
    }
    let rest: Vec<String> = path_iter
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect();
    Ok(rest.join("/"))
}

/// Python's `Path.is_relative_to`.
pub fn is_relative_to(path: &Path, base: &Path) -> bool {
    relative_to_posix(path, base).is_ok()
}

/// Python's `Path.with_suffix(suffix)` for the `.ingest_cache.json` name.
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let stem = match name.rfind('.') {
        Some(index) if index > 0 => &name[..index],
        _ => name.as_str(),
    };
    let new_name = format!("{stem}{suffix}");
    match path.parent() {
        Some(parent) => parent.join(new_name),
        None => PathBuf::from(new_name),
    }
}

/// Normalize a `/`-separated path (joining a relative relationship target).
pub fn normalize_posix(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let absolute = path.starts_with('/');
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if let Some(last) = parts.last() {
                    if *last != ".." {
                        parts.pop();
                    } else if !absolute {
                        parts.push("..");
                    }
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

/// Resolve a package relationship target against the source part's directory.
pub fn resolve_part(source_part: &str, target: &str) -> String {
    if target.starts_with('/') {
        return normalize_posix(target).trim_start_matches('/').to_string();
    }
    let dir = match source_part.rsplit_once('/') {
        Some((dir, _)) => dir,
        None => "",
    };
    normalize_posix(&format!("{dir}/{target}"))
        .trim_start_matches("./")
        .to_string()
}

/// `Path.open(encoding="utf-8", errors="ignore")` read with universal newlines.
pub fn read_text_ignore(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| io_error(&e, &path_str(path)))?;
    let text = decode_utf8_ignore(&bytes);
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Decode UTF-8 dropping invalid sequences (`errors="ignore"`).
pub fn decode_utf8_ignore(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let byte = bytes[i];
        let (width, min, valid) = if byte < 0x80 {
            (1usize, 0u32, true)
        } else if byte >> 5 == 0b110 {
            (2, 0x80, true)
        } else if byte >> 4 == 0b1110 {
            (3, 0x800, true)
        } else if byte >> 3 == 0b11110 {
            (4, 0x10000, true)
        } else {
            (1, 0, false)
        };
        if !valid || i + width > bytes.len() {
            i += 1;
            continue;
        }
        let mut code = if width == 1 {
            byte as u32
        } else {
            (byte & (0xFF >> (width + 1))) as u32
        };
        let mut ok = true;
        for j in 1..width {
            let next = bytes[i + j];
            if next >> 6 != 0b10 {
                ok = false;
                break;
            }
            code = (code << 6) | (next & 0x3F) as u32;
        }
        if !ok || code < min || code > 0x10FFFF || (0xD800..=0xDFFF).contains(&code) {
            i += 1;
            continue;
        }
        if let Some(ch) = char::from_u32(code) {
            out.push(ch);
        }
        i += width;
    }
    out
}

pub fn write_text(path: &Path, content: &str) -> Result<(), String> {
    let mut file = std::fs::File::create(path).map_err(|e| io_error(&e, &path_str(path)))?;
    file.write_all(content.as_bytes())
        .map_err(|e| io_error(&e, &path_str(path)))?;
    Ok(())
}

/// `datetime.now(timezone.utc).isoformat()`.
pub fn iso_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let micros = now.subsec_micros();
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    if micros == 0 {
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}+00:00")
    } else {
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{micros:06}+00:00")
    }
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

/// Python `str()` for the JSON-like values that reach cache fields.
pub fn py_type_name(value: &Value) -> String {
    kc_vault_shared::pypath::py_type_name(value)
}

/// Remove redundant components for path comparisons without touching the disk.
pub fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
