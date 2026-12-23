//! `pathlib` / `os.path` semantics the port must reproduce.
//!
//! `PurePosixPath.name`, `Path.expanduser()`, `os.path.normpath`,
//! `os.path.abspath` and the non-strict `Path.resolve()` (`os.path.realpath`)
//! all differ from `std::path` in ways a path guard depends on: `..` is
//! popped against the *resolved* prefix (after symlinks), a missing path
//! resolves lexically, and `Path("a/.")` has an empty name.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

/// `PurePosixPath(path).name`: empty and `.` segments are dropped, `..` kept.
pub fn py_path_name(path: &str) -> String {
    path.split('/')
        .rfind(|s| !s.is_empty() && *s != ".")
        .map(str::to_string)
        .unwrap_or_default()
}

/// The string form of `PurePosixPath(path)` (segment normalization only:
/// `..` is kept, repeated separators collapse, `.` segments vanish).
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

/// `Path(path).expanduser()` for a leading `~` or `~user`.
///
/// `~` and `~/...` use `$HOME`. A `~user` for another user is left unchanged
/// (Python consults the password database; this port does not). With `HOME`
/// unset the path is returned unchanged.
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

/// `Path.home()` (`$HOME`; Python falls back to the password database, which
/// this port does not model).
pub fn py_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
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
            // Symlink loop: realpath raises even when not strict.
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
        Err(()) => {
            // Loop: resolve as far as possible lexically.
            let abs = py_abspath(&s);
            PathBuf::from(abs)
        }
    }
}

/// Python's name for the JSON type of `value` (for `Path(x)` TypeErrors).
pub fn py_type_name(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "NoneType",
        serde_json::Value::Bool(_) => "bool",
        serde_json::Value::Number(n) => {
            if n.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        serde_json::Value::String(_) => "str",
        serde_json::Value::Array(_) => "list",
        serde_json::Value::Object(_) => "dict",
    }
}

/// The path inside a `{"$path": "..."}` marker (a Python `pathlib.Path` that
/// crossed the bridge), if `value` is one.
pub fn marker_path(value: &serde_json::Value) -> Option<&str> {
    if let serde_json::Value::Object(obj) = value
        && obj.len() == 1
        && let Some(serde_json::Value::String(s)) = obj.get("$path")
    {
        return Some(s.as_str());
    }
    None
}

/// `Path(value)` for a JSON argument: a string or a `$path` marker becomes a
/// path, anything else raises the `TypeError` CPython 3.13 raises.
pub fn path_from_value(value: &serde_json::Value) -> Result<PathBuf, String> {
    if let Some(s) = marker_path(value) {
        return Ok(PathBuf::from(pure_path_string(s)));
    }
    match value {
        serde_json::Value::String(s) => Ok(PathBuf::from(pure_path_string(s))),
        other => Err(format!(
            "TypeError: argument should be a str or an os.PathLike object where __fspath__ returns a str, not '{}'",
            py_type_name(other)
        )),
    }
}

/// `p.is_symlink()`: false when the path cannot be stat'ed.
pub fn is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|md| md.file_type().is_symlink())
        .unwrap_or(false)
}

/// `p.exists()`: false on any OS error.
pub fn exists(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}

/// `p in path.parents`: `path` is `p` or lies underneath it (both normalized).
pub fn is_within(path: &Path, ancestor: &Path) -> bool {
    let p = py_normpath(&path.to_string_lossy());
    let a = py_normpath(&ancestor.to_string_lossy());
    if a == "/" {
        return p.starts_with('/');
    }
    p == a || p.starts_with(&format!("{a}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_names_follow_pureposixpath() {
        assert_eq!(py_path_name("a/b.html"), "b.html");
        assert_eq!(py_path_name("a/b/"), "b");
        assert_eq!(py_path_name("a/."), "a");
        assert_eq!(py_path_name("/"), "");
        assert_eq!(py_path_name(""), "");
        assert_eq!(py_path_name(".."), "..");
        assert_eq!(py_path_name("a/.."), "..");
        assert_eq!(pure_path_string("a//b/./c"), "a/b/c");
        assert_eq!(pure_path_string("a/../b"), "a/../b");
        assert_eq!(pure_path_string("./"), ".");
    }

    #[test]
    fn normpath_and_abspath_match_posixpath() {
        assert_eq!(py_normpath("a//b/./c/../d"), "a/b/d");
        assert_eq!(py_normpath("../../a"), "../../a");
        assert_eq!(py_normpath("/a/../../b"), "/b");
        assert_eq!(py_normpath("a/.."), ".");
        assert_eq!(py_normpath(""), ".");
        assert_eq!(py_normpath("//a"), "//a");
        assert_eq!(py_normpath("///a"), "/a");
        assert_eq!(py_normpath("a/../.."), "..");
    }

    #[test]
    fn resolve_pops_dotdot_after_symlinks_and_keeps_missing_tails() {
        let base = std::env::temp_dir().join(format!("vg-pypath-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("real/sub")).unwrap();
        symlink(&base.join("real"), &base.join("link")).unwrap();
        // The temp root itself may be a symlink (macOS /tmp): resolve it first.
        let base = py_resolve(&base);
        // `..` is popped against the link TARGET: link/../x is base/x, not base/x-of-link's-parent.
        assert_eq!(py_resolve(&base.join("link/../x")), base.join("x"));
        assert_eq!(py_resolve(&base.join("link/..")), base.clone());
        // A missing tail is kept; `..` through a missing component pops lexically.
        assert_eq!(
            py_resolve(&base.join("missing/child")),
            base.join("missing/child")
        );
        assert_eq!(
            py_resolve(&base.join("missing/../there")),
            base.join("there")
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    fn symlink(original: &Path, link: &Path) -> std::io::Result<()> {
        std::os::unix::fs::symlink(original, link)
    }
}
