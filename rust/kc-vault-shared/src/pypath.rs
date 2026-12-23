//! `pathlib` / `os.path` semantics the port must reproduce, plus the bridge's
//! representation of a Python `Path` argument.
//!
//! A `Path` argument arrives as `{"$path": "..."}` (the generated bindings turn
//! a `pathlib.Path` back into one of these); a recorded case passes a plain
//! string, because Python annotations are not enforced at call time. The
//! source calls methods (`exists()`, `/`) on its `Path` parameters directly,
//! so a string argument raises `AttributeError` / `TypeError` there and the
//! port must raise the same error instead of accepting the string as a path.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::pystr::py_str;

/// `Path(path).expanduser()` for a leading `~`.
pub fn py_expanduser(path: &Path) -> PathBuf {
    let s = pure_path_string(&path.to_string_lossy());
    let mut parts = s.splitn(2, '/');
    let first = parts.next().unwrap_or("");
    if first != "~" {
        return PathBuf::from(s);
    }
    let Some(home) = std::env::var_os("HOME") else {
        return PathBuf::from(s);
    };
    let rest = parts.next().unwrap_or("");
    let mut out = PathBuf::from(home);
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// The string form of `PurePosixPath(path)`: `..` is kept, empty and `.`
/// segments vanish, repeated separators collapse.
pub fn pure_path_string(path: &str) -> String {
    let slashes = path.bytes().take_while(|b| *b == b'/').count();
    let body: Vec<&str> = path
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    let joined = body.join("/");
    if slashes == 0 {
        if joined.is_empty() {
            ".".to_string()
        } else {
            joined
        }
    } else if slashes == 2 {
        format!("//{joined}")
    } else {
        format!("/{joined}")
    }
}

/// `os.path.normpath` (POSIX).
pub fn py_normpath(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut initial_slashes = if bytes.first() == Some(&b'/') { 1 } else { 0 };
    if initial_slashes == 1
        && bytes.len() >= 2
        && bytes[1] == b'/'
        && !(bytes.len() >= 3 && bytes[2] == b'/')
    {
        initial_slashes = 2;
    }
    let mut new_comps: Vec<&str> = Vec::new();
    for comp in path.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        if comp != ".."
            || (initial_slashes == 0 && new_comps.is_empty())
            || new_comps.last().is_some_and(|last| *last == "..")
        {
            new_comps.push(comp);
        } else {
            new_comps.pop();
        }
    }
    let joined = new_comps.join("/");
    if initial_slashes > 0 {
        format!("{}{}", "/".repeat(initial_slashes as usize), joined)
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

/// `os.path.abspath(path)`: `normpath(join(cwd, path))`.
pub fn py_abspath(path: &str) -> String {
    if path.starts_with('/') {
        py_normpath(path)
    } else {
        let cwd = std::env::current_dir()
            .map(|c| c.to_string_lossy().to_string())
            .unwrap_or_default();
        py_normpath(&format!("{cwd}/{path}"))
    }
}

fn components(path: &Path) -> VecDeque<String> {
    path.to_string_lossy()
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// CPython's `_joinrealpath` with `strict=False`.
fn join_realpath(
    base: PathBuf,
    rest: VecDeque<String>,
    seen: &mut HashSet<PathBuf>,
) -> Result<PathBuf, ()> {
    let mut path = base;
    let mut rest = rest;
    while let Some(name) = rest.pop_front() {
        if name == "." {
            continue;
        }
        if name == ".." {
            path.pop();
            continue;
        }
        let newpath = path.join(&name);
        let is_link = match std::fs::symlink_metadata(&newpath) {
            Ok(md) => md.file_type().is_symlink(),
            Err(_) => false,
        };
        if !is_link {
            path = newpath;
            continue;
        }
        if !seen.insert(newpath.clone()) {
            return Err(());
        }
        let target = match std::fs::read_link(&newpath) {
            Ok(t) => t,
            Err(_) => {
                path = newpath;
                continue;
            }
        };
        let (tbase, trest) = if target.is_absolute() {
            (PathBuf::from("/"), components(&target))
        } else {
            (path, components(&target))
        };
        path = join_realpath(tbase, trest, seen)?;
    }
    Ok(path)
}

/// `Path.resolve()` (`os.path.realpath`, not strict): make absolute, follow
/// symlinks, pop `..` against the resolved prefix, keep a missing tail.
pub fn py_resolve(path: &Path) -> PathBuf {
    let s = pure_path_string(&path.to_string_lossy());
    let (base, rest): (PathBuf, VecDeque<String>) = if s.starts_with('/') {
        (PathBuf::from("/"), components(Path::new(&s)))
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        (cwd, components(Path::new(&s)))
    };
    match join_realpath(base, rest, &mut HashSet::new()) {
        Ok(p) => p,
        Err(()) => PathBuf::from(py_abspath(&s)),
    }
}

/// `p.exists()`: false on any OS error.
pub fn exists(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}

/// `p.is_file()`: false on any OS error.
pub fn is_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|md| md.is_file())
        .unwrap_or(false)
}

/// A `pathlib.Path` result as the bridge's path marker.
pub fn path_marker(path: &Path) -> Value {
    json!({ "$path": path.to_string_lossy() })
}

/// The path inside a `{"$path": "..."}` marker.
pub fn marker_path(value: &Value) -> Option<PathBuf> {
    match value {
        Value::Object(o) if o.len() == 1 => match o.get("$path") {
            Some(Value::String(p)) => Some(PathBuf::from(pure_path_string(p))),
            _ => None,
        },
        _ => None,
    }
}

/// Python's type name for a bridge value (`PosixPath` for a path marker).
pub fn py_type_name(value: &Value) -> String {
    if marker_path(value).is_some() {
        return "PosixPath".to_string();
    }
    match value {
        Value::Null => "NoneType".to_string(),
        Value::Bool(_) => "bool".to_string(),
        Value::Number(n) => {
            if n.is_f64() {
                "float".to_string()
            } else {
                "int".to_string()
            }
        }
        Value::String(_) => "str".to_string(),
        Value::Array(_) => "list".to_string(),
        Value::Object(_) => "dict".to_string(),
    }
}

/// A path-shaped method call on a value the source declares as `Path`.
///
/// A real `Path` arrives as a marker; anything else is what Python would
/// actually see there, so `value.<method>()` raises `AttributeError`.
pub fn path_method(value: &Value, method: &str) -> Result<PathBuf, String> {
    match marker_path(value) {
        Some(p) => Ok(p),
        None => Err(format!(
            "AttributeError: '{}' object has no attribute '{}'",
            py_type_name(value),
            method
        )),
    }
}

fn path_join_one(left: &Path, right: &str) -> PathBuf {
    if right.starts_with('/') {
        return PathBuf::from(pure_path_string(right));
    }
    PathBuf::from(pure_path_string(&format!(
        "{}/{}",
        left.to_string_lossy(),
        right
    )))
}

/// `value / right` where `right` is a `Path` (the source's `repo_dir / git_dir`).
///
/// `Path.__rtruediv__` accepts a plain `str` on the left too (Python 3.13), so
/// a recorded string argument works here; other values raise `TypeError`.
pub fn path_join_path(value: &Value, right: &str) -> Result<PathBuf, String> {
    match value {
        Value::String(s) => Ok(path_join_one(Path::new(s), right)),
        other => match marker_path(other) {
            Some(p) => Ok(path_join_one(&p, right)),
            None => Err(format!(
                "TypeError: unsupported operand type(s) for /: '{}' and 'PosixPath'",
                py_type_name(other)
            )),
        },
    }
}

/// `value / right` where `right` is a plain string (`vault_path / ".git"`).
///
/// Both sides are strings when a recorded case passes a string: Python's
/// `str / str` raises `TypeError` instead of joining paths.
pub fn path_join_str(value: &Value, right: &str) -> Result<PathBuf, String> {
    match marker_path(value) {
        Some(p) => Ok(path_join_one(&p, right)),
        None => Err(format!(
            "TypeError: unsupported operand type(s) for /: '{}' and 'str'",
            py_type_name(value)
        )),
    }
}

/// `str(value)` in the source: a path marker is its path, a string is itself,
/// anything else is Python's `str()`.
pub fn value_string(value: &Value) -> String {
    match marker_path(value) {
        Some(p) => p.to_string_lossy().to_string(),
        None => py_str(value),
    }
}

/// `tempfile.gettempdir()`: the first usable of `TMPDIR`, `TEMP`, `TMP`, `/tmp`.
pub fn py_tempdir() -> PathBuf {
    for key in ["TMPDIR", "TEMP", "TMP"] {
        if let Ok(val) = std::env::var(key)
            && !val.is_empty()
            && Path::new(&val).is_dir()
        {
            return Path::new(&val).to_path_buf();
        }
    }
    PathBuf::from("/tmp")
}

/// `PurePosixPath(path).name`: empty and `.` segments are dropped, `..` kept.
pub fn py_path_name(path: &str) -> String {
    path.split('/')
        .rfind(|s| !s.is_empty() && *s != ".")
        .map(str::to_string)
        .unwrap_or_default()
}

/// `value.name` where the source expects a `Path`.
pub fn path_name_attr(value: &Value) -> Result<String, String> {
    match marker_path(value) {
        Some(p) => Ok(py_path_name(&p.to_string_lossy())),
        None => Err(format!(
            "AttributeError: '{}' object has no attribute 'name'",
            py_type_name(value)
        )),
    }
}

/// `Path.home()`: `$HOME`, else the password entry for the current uid.
pub fn py_home_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home);
    }
    let uid = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                line.strip_prefix("Uid:")
                    .and_then(|rest| rest.split_whitespace().next())
                    .and_then(|s| s.parse::<u32>().ok())
            })
        });
    if let Ok(passwd) = std::fs::read_to_string("/etc/passwd") {
        for line in passwd.lines() {
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() > 5 && fields[2].parse::<u32>().ok() == uid && !fields[5].is_empty() {
                return PathBuf::from(fields[5]);
            }
        }
    }
    PathBuf::from("/")
}

/// `Path(value)` where the source builds a Path from a `str` or `Path`.
pub fn path_from_any(value: &Value) -> Result<PathBuf, String> {
    if let Some(p) = marker_path(value) {
        return Ok(p);
    }
    match value {
        Value::String(s) => Ok(PathBuf::from(pure_path_string(s))),
        other => Err(format!(
            "TypeError: argument should be a str or an os.PathLike object where __fspath__ returns a str, not '{}'",
            py_type_name(other)
        )),
    }
}

/// `PurePosixPath(path).parts`: absolute paths lead with `/`, `.` vanishes.
pub fn py_parts(path: &str) -> Vec<String> {
    let normalized = pure_path_string(path);
    let mut parts: Vec<String> = Vec::new();
    if normalized.starts_with('/') {
        parts.push("/".to_string());
    }
    for comp in normalized.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        parts.push(comp.to_string());
    }
    parts
}
