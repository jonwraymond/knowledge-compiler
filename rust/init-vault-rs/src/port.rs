//! The Rust port of `scripts/init_vault.py`.
//!
//! `init_vault(target_path, force=False, as_json=False, quiet=False,
//! init_git=False)` scaffolds the OKF v0.3 vault: eight directories, eleven
//! starter files, and an optional `git init -b main`. The starter templates
//! are byte-for-byte the ones in `scripts/init_vault.py`, emitted into
//! `src/init_templates.rs` by `gen_init_templates.py`.
//!
//! The returned dict carries the resolved target path, the relative POSIX
//! paths of every directory and file this call created, any error text
//! (exceptions inside the `try` are appended to `errors` and set
//! `success` false, exactly as the source does), and `success`.
//!
//! `quiet`, `as_json` and printing stay with the caller: the source prints
//! inside `init_vault`, while `main` (which stays in Python) is what selects
//! the output mode in the app front door. `init_git` runs the same
//! `git init -b main` subprocess with a missing/non-directory target ignored.
//!
//! The crate is the canonical home of the `init_vault` helper. The plain
//! `kc-vault-shared` library no longer carries `initvault` or
//! `init_templates`; `session-sync-rs` calls `init_vault_rs::init_vault`.

#![forbid(unsafe_code)]

use std::path::Path;

use kc_vault_shared::pypath::{path_from_any, py_resolve};
use serde_json::{Value, json};

use crate::init_templates::{DIRECTORIES, templates, today_iso};

/// `OSError` text for an errno the way `os.strerror` spells it.
fn os_error(errno: i32, path: &Path) -> String {
    let phrase = match errno {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        5 => "Input/output error",
        13 => "Permission denied",
        17 => "File exists",
        20 => "Not a directory",
        21 => "Is a directory",
        22 => "Invalid argument",
        28 => "No space left on device",
        30 => "Read-only file system",
        36 => "File name too long",
        40 => "Too many levels of symbolic links",
        _ => "Unknown error",
    };
    format!("[Errno {errno}] {phrase}: '{}'", path.to_string_lossy())
}

/// `date.today().isoformat()` for the vault templates.
///
/// `today_iso` in `init_templates` is the same helper the templates were
/// generated with; the git-ignored cases use the local clock.
fn today() -> String {
    today_iso()
}

/// `Path.mkdir(parents=True, exist_ok=True)`.
///
/// CPython tries `os.mkdir(self)` first: a missing ancestor is `ENOENT`, so
/// it makes the parent and retries; any other OS error (`ENOTDIR` for a file
/// in the way, `EEXIST` for a non-directory already at `self`) is raised on
/// the path `self`, the message the source's `errors` list carries.
fn mkdir_parents(dir: &Path) -> Result<(), String> {
    match std::fs::create_dir(dir) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(2) => {
            if dir.parent() != Some(dir) {
                mkdir_parents(dir.parent().unwrap_or(dir))?;
            }
            mkdir_exist_ok(dir)
        }
        Err(e) => mkdir_exist_ok_err(dir, &e),
    }
}

/// `self.mkdir(mode, exist_ok=True)` after the parent exists.
fn mkdir_exist_ok(dir: &Path) -> Result<(), String> {
    match std::fs::create_dir(dir) {
        Ok(()) => Ok(()),
        Err(e) => mkdir_exist_ok_err(dir, &e),
    }
}

/// `exist_ok=True`: an OSError is ignored only when the path is a directory.
fn mkdir_exist_ok_err(dir: &Path, e: &std::io::Error) -> Result<(), String> {
    if std::fs::metadata(dir).map(|m| m.is_dir()).unwrap_or(false) {
        return Ok(());
    }
    Err(os_error(e.raw_os_error().unwrap_or(13), dir))
}

/// Port of `init_vault` (`scripts/init_vault.py:502`).
///
/// `target_path` accepts a `str` or a `pathlib.Path` (the bridge's `$path`
/// marker); anything else raises the same `TypeError` `Path(...)` raises.
/// The source also prints its human/JSON summary when `quiet` is false, so
/// the port returns the dict and leaves the printing to the caller in the
/// app front door (documented in `kc_verify_init_vault.py`).
///
/// `force` defaults to `False` in the source.
///
/// `as_json` defaults to `False` in the source.
///
/// `quiet` defaults to `False` in the source.
///
/// `init_git` defaults to `False` in the source.
pub fn init_vault(
    target_path: Value,
    force: bool,
    as_json: bool,
    quiet: bool,
    init_git: bool,
) -> Result<Value, String> {
    let _ = (as_json, quiet);
    let target = path_from_any(&target_path)?;
    let resolved = py_resolve(&target);
    let mut directories_created: Vec<String> = Vec::new();
    let mut files_created: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut success = true;

    let mut run = || -> Result<(), String> {
        for rel in DIRECTORIES {
            let dir = resolved.join(rel);
            if std::fs::metadata(&dir).is_err() {
                mkdir_parents(&dir)?;
                directories_created.push(rel.to_string());
            }
        }
        let today_str = today();
        for (rel, content) in templates(&today_str) {
            let file_path = resolved.join(rel);
            if force || std::fs::metadata(&file_path).is_err() {
                if let Some(parent) = file_path.parent() {
                    mkdir_parents(parent)?;
                }
                if let Err(e) = std::fs::write(&file_path, content.as_bytes()) {
                    return Err(os_error(e.raw_os_error().unwrap_or(13), &file_path));
                }
                files_created.push(rel.to_string());
            }
        }
        if init_git && std::fs::metadata(resolved.join(".git")).is_err() {
            let _ = std::process::Command::new("git")
                .args(["init", "-b", "main"])
                .current_dir(&resolved)
                .output();
        }
        Ok(())
    };
    if let Err(err) = run() {
        errors.push(err);
        success = false;
    }

    Ok(json!({
        "target_path": resolved.to_string_lossy(),
        "directories_created": directories_created,
        "files_created": files_created,
        "errors": errors,
        "success": success,
    }))
}
