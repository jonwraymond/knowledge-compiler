//! Filesystem-backed ports from `scripts/vault_graph.py`.
//!
//! - `get_or_create_owner_token` (line 8499) with `_is_secure_token_file`
//!   (8484), and `sync_patterns.get_plugin_data_dir` (`scripts/sync_patterns.py:46`)
//! - `resolve_default_export_html_path` (8210) and `validate_export_output_path`
//!   (8261), with `vault_lint.find_vault_root` (`scripts/vault_lint.py:207`)
//! - `resolve_sample_vault_root` / `resolve_sample_vault_bundle` (689-711)
//!
//! `find_vault_root` and `plugin_data_dir` are duplicated from modules that
//! have no Rust port yet; move them into a shared library when those units
//! are ported. Paths cross the bridge as `{"$path": "..."}` markers, which the
//! generated Python shim turns back into `pathlib.Path` objects.

use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::pypath::{
    exists, is_symlink, is_within, marker_path, path_from_value, pure_path_string, py_abspath,
    py_expanduser, py_home, py_normpath, py_path_name, py_resolve,
};
use super::pytext::py_strip;

#[cfg(target_os = "linux")]
const O_NOFOLLOW: i32 = 0o400000;
#[cfg(target_os = "macos")]
const O_NOFOLLOW: i32 = 0x0000_0100;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const O_NOFOLLOW: i32 = 0;

const DEFAULT_EXPORT_NAME: &str = "Obsidian_Vault_WebGL_Graph.html";

/// A `pathlib.Path` result as the bridge's path marker.
pub fn path_marker(path: &Path) -> Value {
    json!({ "$path": path.to_string_lossy() })
}

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

fn env_truthy(key: &str) -> bool {
    std::env::var_os(key).is_some_and(|v| !v.is_empty())
}

/// CPython's `str(OSError)` for an error raised on `path`.
fn py_oserror(e: &io::Error, path: &Path) -> String {
    let what = e.to_string();
    let message = match what.find(" (os error") {
        Some(i) => what[..i].to_string(),
        None => what,
    };
    match e.raw_os_error() {
        Some(n) => format!("[Errno {n}] {message}: '{}'", path.to_string_lossy()),
        None => message,
    }
}

/// `os.mkdir(path, mode)` for one level, after creating the parents with the
/// default mode the way `Path.mkdir(parents=True, mode=...)` does.
fn mkdir_parents(path: &Path, mode: Option<u32>) -> io::Result<()> {
    if path.is_dir() {
        return Ok(());
    }
    if let Some(parent) = path.parent()
        && parent != path
    {
        mkdir_parents(parent, None)?;
    }
    let mut builder = std::fs::DirBuilder::new();
    if let Some(m) = mode {
        builder.mode(m);
    }
    match builder.create(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => Ok(()),
        Err(e) => Err(e),
    }
}

fn chmod(path: &Path, mode: u32) -> io::Result<()> {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

/// `os.getuid()`. Without FFI: on Linux the `/proc/self` directory belongs to
/// the process; elsewhere this returns `None` and the owner checks are
/// skipped (Python only skips them where `os.getuid` is absent).
pub fn current_uid() -> Option<u32> {
    #[cfg(target_os = "linux")]
    {
        std::fs::metadata("/proc/self").ok().map(|md| md.uid())
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// `os.urandom(n)` through `/dev/urandom`.
pub(crate) fn random_bytes(n: usize) -> Result<Vec<u8>, String> {
    let mut file = std::fs::File::open("/dev/urandom").map_err(|e| format!("OSError: {e}"))?;
    let mut buf = vec![0u8; n];
    file.read_exact(&mut buf)
        .map_err(|e| format!("OSError: {e}"))?;
    Ok(buf)
}

/// `secrets.token_urlsafe(nbytes)`: URL-safe base64 without padding.
pub(crate) fn token_urlsafe(nbytes: usize) -> Result<String, String> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bytes = random_bytes(nbytes)?;
    let mut out = String::with_capacity((nbytes * 4).div_ceil(3));
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[n as usize & 63] as char);
        }
    }
    Ok(out)
}

/// `tempfile.gettempdir()`: the first usable directory among `$TMPDIR`,
/// `$TEMP`, `$TMP`, `/tmp`, `/var/tmp`, `/usr/tmp` (writability is assumed).
pub fn gettempdir() -> PathBuf {
    for key in ["TMPDIR", "TEMP", "TMP"] {
        if let Some(v) = std::env::var_os(key)
            && Path::new(&v).is_dir()
        {
            return PathBuf::from(v);
        }
    }
    for dir in ["/tmp", "/var/tmp", "/usr/tmp"] {
        if Path::new(dir).is_dir() {
            return PathBuf::from(dir);
        }
    }
    PathBuf::from("/tmp")
}

/// `tempfile.mkdtemp(prefix=...)`: a new 0700 directory with an 8-character
/// random suffix, retried while the name is taken.
fn mkdtemp(prefix: &str) -> io::Result<PathBuf> {
    const ALPHABET: &[u8; 37] = b"abcdefghijklmnopqrstuvwxyz0123456789_";
    let dir = gettempdir();
    for _ in 0..100 {
        let suffix: String = random_bytes(8)
            .unwrap_or_default()
            .iter()
            .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
            .collect();
        let candidate = dir.join(format!("{prefix}{suffix}"));
        match std::fs::DirBuilder::new().mode(0o700).create(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("No usable temporary directory name found"))
}

/// Port of `sync_patterns.get_plugin_data_dir` (`scripts/sync_patterns.py:46`):
/// the per-user writable runtime data directory.
pub fn plugin_data_dir() -> PathBuf {
    for key in [
        "PLUGIN_DATA",
        "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
        "KC_DATA_DIR",
    ] {
        let val = py_strip(&env(key)).to_string();
        if !val.is_empty() {
            let p = py_resolve(&py_expanduser(Path::new(&val)));
            let _ = mkdir_parents(&p, None);
            return p;
        }
    }
    let default_dir = py_resolve(&py_expanduser(Path::new(
        "~/.local/share/knowledge-compiler",
    )));
    if mkdir_parents(&default_dir, None).is_ok() {
        let _ = chmod(&default_dir, 0o700);
    }
    default_dir
}

/// Port of `_is_secure_token_file` (line 8484): a regular file owned by the
/// current UID with no group/other permission bits.
fn is_secure_token_file(tok_path: &Path) -> bool {
    let Ok(md) = std::fs::symlink_metadata(tok_path) else {
        return false;
    };
    if !md.file_type().is_file() {
        return false;
    }
    if current_uid().is_some_and(|uid| md.uid() != uid) {
        return false;
    }
    md.mode() & 0o077 == 0
}

/// Create `path` with `token + "\n"` (0600, O_EXCL|O_NOFOLLOW). The error
/// carries the path the failing OS call named, as CPython's OSError does.
fn write_token_file(path: &Path, token: &str) -> Result<(), (io::Error, PathBuf)> {
    let Some(parent) = path.parent() else {
        return Err((io::Error::other("no parent directory"), path.to_path_buf()));
    };
    mkdir_parents(parent, None).map_err(|e| (e, parent.to_path_buf()))?;
    let mut opts = OpenOptions::new();
    opts.write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(O_NOFOLLOW);
    let mut file = match opts.open(path) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            std::fs::remove_file(path).map_err(|e| (e, path.to_path_buf()))?;
            opts.open(path).map_err(|e| (e, path.to_path_buf()))?
        }
        other => other.map_err(|e| (e, path.to_path_buf()))?,
    };
    file.write_all(format!("{token}\n").as_bytes())
        .and_then(|()| file.flush())
        .map_err(|e| (e, path.to_path_buf()))
}

/// `int(os.environ.get(key, default))` with Python's error.
fn int_env(key: &str, default: i64) -> Result<i64, String> {
    let raw = std::env::var(key).unwrap_or_else(|_| default.to_string());
    match raw.parse::<i64>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!(
            "ValueError: invalid literal for int() with base 10: {raw:?}"
        )),
    }
}

/// Port of `get_or_create_owner_token` (line 8499): return the persistent
/// 256-bit owner token (`chmod 600`) for remote/UberProxy access.
pub fn get_or_create_owner_token(port: Option<i64>) -> Result<String, String> {
    let env_tok = py_strip(&env("VAULT_GRAPH_OWNER_TOKEN")).to_string();
    if !env_tok.is_empty() {
        if env_tok.chars().count() < 32 {
            return Err(
                "ValueError: VAULT_GRAPH_OWNER_TOKEN must be at least 32 characters long."
                    .to_string(),
            );
        }
        return Ok(env_tok);
    }

    // Recomputed on every call, as the source does (`get_plugin_data_dir()`),
    // so an environment change between calls is honored. `OWNER_TOKEN_PATH` is
    // never reassigned in the source, so the custom-path override is never
    // active and the legacy fallback path equals the primary one.
    let primary_path = plugin_data_dir().join(".vault_graph_token");
    let legacy_candidates: Vec<PathBuf> =
        if !env_truthy("PLUGIN_DATA") && !env_truthy("XDG_DATA_HOME") {
            vec![primary_path.clone()]
        } else {
            Vec::new()
        };

    for tok_path in std::iter::once(primary_path.clone()).chain(legacy_candidates) {
        if !is_secure_token_file(&tok_path) {
            continue;
        }
        let text = match std::fs::read_to_string(&tok_path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                return Err(
                    "UnicodeDecodeError: 'utf-8' codec can't decode byte in the token file"
                        .to_string(),
                );
            }
            Err(_) => continue,
        };
        let existing = py_strip(&text).to_string();
        if existing.chars().count() >= 32 {
            // `tok_path != primary_path` never holds (same path), so the
            // legacy migration branch cannot run.
            return Ok(existing);
        }
    }

    let tok = token_urlsafe(32)?;
    // The notice goes to the process stderr (fd 2); CPython writes it through
    // `sys.stderr`, which Python-level redirection could capture instead.
    if let Err((e, failed_path)) = write_token_file(&primary_path, &tok) {
        let active_port = match port {
            Some(p) if p != 0 => p,
            _ => int_env("ANTIGRAVITY_SIDECAR_WEB_PORT", 8765)?,
        };
        let mut stderr = io::stderr().lock();
        let _ = writeln!(
            stderr,
            "[vault-graph] Token file persistence unavailable ({}); using ephemeral owner token. Unlock URL: http://127.0.0.1:{active_port}/?token={tok}",
            py_oserror(&e, &failed_path)
        );
        let _ = stderr.flush();
    }
    Ok(tok)
}

/// Inner `_prepare_exports_dir` of `resolve_default_export_html_path`.
fn prepare_exports_dir(base_dir: &Path) -> io::Result<PathBuf> {
    let base_resolved = py_resolve(base_dir);
    let kc_dir = base_resolved.join("knowledge-compiler");
    let exports_dir = kc_dir.join("exports");
    if is_symlink(&kc_dir) || is_symlink(&exports_dir) {
        return Err(io::Error::other(format!(
            "Refusing symlink export directory: {}",
            exports_dir.display()
        )));
    }
    mkdir_parents(&exports_dir, Some(0o700))?;
    if is_symlink(&kc_dir) || is_symlink(&exports_dir) || !exports_dir.is_dir() {
        return Err(io::Error::other(format!(
            "Invalid export directory: {}",
            exports_dir.display()
        )));
    }
    chmod(&kc_dir, 0o700)?;
    chmod(&exports_dir, 0o700)?;
    Ok(exports_dir)
}

/// The `tempfile` fallback branch of `resolve_default_export_html_path`.
fn fallback_exports_dir() -> io::Result<PathBuf> {
    let uid_part = current_uid()
        .map(|u| u.to_string())
        .unwrap_or_else(|| "user".to_string());
    let tmp_root = py_resolve(&gettempdir());
    let fallback_base = tmp_root.join(format!("knowledge-compiler-{uid_part}"));
    let fallback_exports = fallback_base.join("exports");
    let primary = || -> io::Result<PathBuf> {
        if is_symlink(&fallback_base) || is_symlink(&fallback_exports) {
            return Err(io::Error::other(
                "Refusing symlinked fallback export directory",
            ));
        }
        mkdir_parents(&fallback_exports, Some(0o700))?;
        let st = std::fs::symlink_metadata(&fallback_exports)?;
        if !st.is_dir() || current_uid().is_some_and(|uid| st.uid() != uid) {
            return Err(io::Error::other(
                "Fallback export directory not owned by current user",
            ));
        }
        chmod(&fallback_base, 0o700)?;
        chmod(&fallback_exports, 0o700)?;
        Ok(fallback_exports.clone())
    };
    match primary() {
        Ok(dir) => Ok(dir),
        Err(_) => {
            let ephemeral_dir = mkdtemp("knowledge-compiler-exports-")?;
            chmod(&ephemeral_dir, 0o700)?;
            Ok(ephemeral_dir)
        }
    }
}

/// Port of `resolve_default_export_html_path` (line 8210): resolve the
/// owner-only default HTML export path
/// (`$XDG_CACHE_HOME/knowledge-compiler/exports/<filename>`).
pub fn resolve_default_export_html_path(filename: String) -> Result<Value, String> {
    let safe_name = match py_path_name(&filename) {
        n if n.is_empty() => DEFAULT_EXPORT_NAME.to_string(),
        n => n,
    };
    let xdg_raw = py_strip(&env("XDG_CACHE_HOME")).to_string();
    let xdg_candidate = if xdg_raw.is_empty() {
        None
    } else {
        Some(py_expanduser(Path::new(&xdg_raw)))
    };
    let cache_base = match &xdg_candidate {
        Some(c) if c.is_absolute() => c.clone(),
        _ => py_home()
            .ok_or_else(|| "RuntimeError: Could not determine home directory.".to_string())?
            .join(".cache"),
    };
    let exports_dir = match prepare_exports_dir(&cache_base) {
        Ok(dir) => dir,
        Err(_) => fallback_exports_dir()
            .map_err(|e| format!("OSError: {}", py_oserror(&e, &cache_base)))?,
    };
    Ok(path_marker(&exports_dir.join(safe_name)))
}

/// Port of `vault_lint.find_vault_root` (`scripts/vault_lint.py:207`): locate
/// the vault root by walking up to a directory holding `GEMINI.md` or `wiki/`.
pub fn find_vault_root(start_path: &Path) -> PathBuf {
    let mut curr = py_resolve(start_path);
    loop {
        if exists(&curr.join("GEMINI.md")) || exists(&curr.join("wiki")) {
            return curr;
        }
        match curr.parent() {
            Some(parent) if parent != curr => curr = parent.to_path_buf(),
            _ => break,
        }
    }
    let resolved_start = py_resolve(start_path);
    let cwd = std::env::current_dir().ok().map(|c| py_resolve(&c));
    if env_truthy("OBSIDIAN_VAULT_PATH") {
        let ep = py_resolve(&py_expanduser(Path::new(&env("OBSIDIAN_VAULT_PATH"))));
        if exists(&ep.join("wiki")) && cwd.as_deref() == Some(resolved_start.as_path()) {
            return ep;
        }
    }
    if let Some(home) = py_home() {
        let default_vault = py_resolve(&home.join("ObsidianVault"));
        if exists(&default_vault.join("wiki")) && cwd.as_deref() == Some(resolved_start.as_path()) {
            return default_vault;
        }
    }
    resolved_start
}

/// The repository root that `SCRIPT_DIR.parent` names in the Python module
/// (`Path(__file__).resolve().parent.parent`). `RUST_ANYTHING_REPO` overrides
/// it; otherwise it is the checkout the crate was built in.
pub fn script_dir_parent() -> PathBuf {
    match std::env::var_os("RUST_ANYTHING_REPO") {
        Some(repo) => py_resolve(Path::new(&repo)),
        None => py_resolve(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))),
    }
}

/// Port of `resolve_sample_vault_root` (line 689): the bundled clean-room OKF
/// v0.3 starter vault directory, when present.
pub fn resolve_sample_vault_root() -> Result<Option<Value>, String> {
    let candidate = script_dir_parent().join("examples").join("starter-vault");
    if is_symlink(&candidate) || !candidate.is_dir() {
        return Ok(None);
    }
    let resolved = py_resolve(&candidate);
    if resolved.join("index.md").is_file() {
        return Ok(Some(path_marker(&resolved)));
    }
    Ok(None)
}

/// Port of `resolve_sample_vault_bundle` (line 703): the bundled pre-compiled
/// JSON snapshot of the sample vault, when present.
pub fn resolve_sample_vault_bundle() -> Result<Option<Value>, String> {
    let candidate = script_dir_parent()
        .join("assets")
        .join("starter_vault.json");
    if is_symlink(&candidate) || !candidate.is_file() {
        return Ok(None);
    }
    Ok(Some(path_marker(&py_resolve(&candidate))))
}

/// Port of `validate_export_output_path` (line 8261): the strict Vault
/// Containment Guard and symlink rejection on HTML export targets.
pub fn validate_export_output_path(vault_root: Value, output_path: Value) -> Result<Value, String> {
    let raw_vault = py_expanduser(&path_from_value(&vault_root)?);
    let raw_out_arg = match marker_path(&output_path) {
        Some(s) => s.to_string(),
        None => match &output_path {
            Value::String(s) => s.clone(),
            _ => String::new(),
        },
    };
    let raw_out = py_expanduser(&path_from_value(&output_path)?);
    // Any OS call on a path with an embedded NUL raises in Python; the first
    // one is `lstat` (inside `resolve()` for the vault, `is_symlink()` for the
    // output), which CPython 3.13 names in the message (3.12 omits the prefix).
    if raw_vault.to_string_lossy().contains('\0') || raw_out.to_string_lossy().contains('\0') {
        return Err("ValueError: lstat: embedded null character in path".to_string());
    }

    let resolved_vault = py_resolve(&find_vault_root(&raw_vault));
    let raw_vault_resolved = py_resolve(&raw_vault);
    let mut candidates: Vec<PathBuf> = Vec::new();
    for cand in [&resolved_vault, &raw_vault_resolved] {
        if !candidates
            .iter()
            .any(|c| py_normpath(&c.to_string_lossy()) == py_normpath(&cand.to_string_lossy()))
        {
            candidates.push(cand.clone());
        }
    }

    if is_symlink(&raw_out) {
        return Err(format!(
            "ValueError: Refusing to export HTML to symlink target: {raw_out_arg}"
        ));
    }
    let abs_out_str = py_abspath(&pure_path_string(&raw_out.to_string_lossy()));
    let abs_out = PathBuf::from(&abs_out_str);
    for v_cand in &candidates {
        if is_within(&abs_out, v_cand) {
            return Err(format!(
                "ValueError: Vault Containment Guard violation: refusing to write '{}' inside vault tree '{}'.",
                py_path_name(&abs_out_str),
                v_cand.display()
            ));
        }
    }

    let resolved_out = py_resolve(&raw_out);
    if is_symlink(&resolved_out) {
        return Err(format!(
            "ValueError: Refusing to export HTML to symlink target: {raw_out_arg}"
        ));
    }
    if exists(&resolved_out) && resolved_out.is_dir() {
        return Err(format!(
            "ValueError: Export output path is a directory, expected file path: {}",
            resolved_out.display()
        ));
    }
    for v_cand in &candidates {
        if is_within(&resolved_out, v_cand) {
            return Err(format!(
                "ValueError: Vault Containment Guard violation: refusing to write '{}' inside vault tree '{}'.",
                py_path_name(&pure_path_string(&resolved_out.to_string_lossy())),
                v_cand.display()
            ));
        }
    }
    Ok(path_marker(&resolved_out))
}
