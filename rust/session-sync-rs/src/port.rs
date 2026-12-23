//! The Rust port of `scripts/hooks/session_sync.py`.
//!
//! The signatures mirror the source; after changing one, run `rust-anything refresh`
//! to regenerate the bindings. `rust-anything diff` checks behavior against what the
//! source recorded.
//!
//! The helper modules (`pypath`, `pystr`, `pytext`, `proc`, `merge`, `gitops`,
//! `sync`, `initvault`) live in the plain `kc-vault-shared` library because two
//! generated crates cannot link each other (both export `PyInit__native`).
//! `src/pyconv.rs`, the Python shim and `src/lib.rs`'s `error` carry the same
//! path-marker and subprocess-exception additions as `auto-sync-vault-rs`.

#![forbid(unsafe_code)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use kc_vault_shared::gitops::{
    get_active_branch, has_in_progress_git_operation, has_origin_remote, rebase_onto_origin,
};
use kc_vault_shared::merge::{merge_index_markdown, merge_log_markdown};
use kc_vault_shared::proc::{ProcResult, has_output, run_cmd as proc_run_cmd, stripped_lines};
use kc_vault_shared::pypath::{
    exists, is_file, path_join_str, path_marker, path_method, path_name_attr, py_expanduser,
    py_home_dir, py_resolve, py_type_name, value_string,
};
use kc_vault_shared::pystr::{
    expect_dict, py_float_of, py_float_repr, py_int_of, py_json_ascii_string, py_str, py_truthy,
};
use kc_vault_shared::pytext::py_strip;
use kc_vault_shared::sync::{
    VaultLock, acquire_vault_lock, check_and_mark_debounce, get_default_vault_path,
    get_plugin_data_dir, now_seconds, repo_root, run_vault_lint_fix, sha256_hex, stage_vault_files,
};

use serde_json::{Value, json};

const DEFAULT_PREINVOCATION_COOLDOWN_SECONDS: f64 = 180.0;

fn env_nonempty(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

fn run_git(args: &[&str], cwd: &Value, timeout: i64) -> Result<ProcResult, String> {
    proc_run_cmd(
        args.iter().map(|s| s.to_string()).collect(),
        cwd.clone(),
        timeout,
        None,
    )
}

fn tuple2(flag: bool, text: &str) -> Value {
    json!({ "$tuple": [flag, text] })
}

fn head_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn write_text(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| os_error(&e, path))
}

fn os_error(e: &std::io::Error, path: &Path) -> String {
    let errno = e.raw_os_error().unwrap_or(0);
    let (class, text) = match errno {
        2 => ("FileNotFoundError", "No such file or directory"),
        13 => ("PermissionError", "Permission denied"),
        20 => ("NotADirectoryError", "Not a directory"),
        21 => ("IsADirectoryError", "Is a directory"),
        _ => ("OSError", "I/O error"),
    };
    format!(
        "{class}: [Errno {errno}] {text}: '{}'",
        path.to_string_lossy()
    )
}

/// Port of `get_default_ce_patterns_path` (`scripts/hooks/session_sync.py:69`).
pub fn get_default_ce_patterns_path() -> Result<Value, String> {
    let env_path = env_nonempty("OKF_PATTERNS_PATH");
    if !env_path.is_empty() {
        let resolved = py_resolve(&py_expanduser(Path::new(&env_path)));
        return Ok(path_marker(&resolved));
    }
    Ok(path_marker(&py_resolve(&py_expanduser(Path::new(
        "~/shared-okf-patterns",
    )))))
}

/// Port of `get_default_compiler_repo_path` (`scripts/hooks/session_sync.py:76`).
pub fn get_default_compiler_repo_path() -> Result<Value, String> {
    let env_path = env_nonempty("KC_COMPILER_REPO_PATH");
    if !env_path.is_empty() {
        let resolved = py_resolve(&py_expanduser(Path::new(&env_path)));
        return Ok(path_marker(&resolved));
    }
    Ok(path_marker(&py_resolve(&py_expanduser(Path::new(
        "~/knowledge-compiler",
    )))))
}

/// `_resolve_stash_pop_unmerged(vault_path)`.
fn resolve_stash_pop_unmerged(vault_path: &Value) -> Result<bool, String> {
    let unmerged = run_git(
        &["git", "diff", "--name-only", "--diff-filter=U"],
        vault_path,
        5,
    )?;
    let files = stripped_lines(&unmerged.stdout);
    for rel_path in files {
        let norm = rel_path.replace('\\', "/");
        if norm != "log.md" && norm != "index.md" {
            return Ok(false);
        }
        let s2 = run_git(&["git", "show", &format!(":2:{rel_path}")], vault_path, 5)?;
        let s3 = run_git(&["git", "show", &format!(":3:{rel_path}")], vault_path, 5)?;
        if s2.returncode != 0 || s3.returncode != 0 {
            return Ok(false);
        }
        let merged = if norm == "log.md" {
            merge_log_markdown(&s2.stdout, &s3.stdout)
        } else {
            merge_index_markdown(&s2.stdout, &s3.stdout)
        };
        if merged.contains("<<<<<<<") {
            return Ok(false);
        }
        let target = path_join_str(vault_path, &rel_path)?;
        write_text(&target, &merged)?;
        let add = run_git(&["git", "add", "--", &rel_path], vault_path, 5)?;
        if add.returncode != 0 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `_sync_vault_on_session_start(vault_path)`.
fn sync_vault_on_session_start(vault_path: &Value) -> Result<(Value, Vec<String>), String> {
    let mut notices: Vec<String> = Vec::new();
    let vault_exists = exists(&path_method(vault_path, "exists")?);
    if !vault_exists {
        if env_nonempty("KC_AUTO_INIT_VAULT") == "1" {
            let vault = path_method(vault_path, "exists")?;
            let init_res =
                init_vault_rs::port::init_vault(path_marker(&vault), false, false, true, false)?;
            let success = init_res.get("success").map(py_truthy).unwrap_or(false);
            if success {
                return Ok((
                    json!({
                        "status": "initialized_local_only",
                        "path": value_string(vault_path),
                    }),
                    notices,
                ));
            }
        }
        return Ok((
            json!({ "status": "not_git_repo", "path": value_string(vault_path) }),
            notices,
        ));
    }
    let git_dir = path_join_str(vault_path, ".git")?;
    if !exists(&git_dir) {
        return Ok((
            json!({ "status": "not_git_repo", "path": value_string(vault_path) }),
            notices,
        ));
    }
    let vault = path_method(vault_path, "exists")?;
    match acquire_vault_lock(&vault) {
        VaultLock::Locked => Ok((
            json!({ "status": "locked_skipped", "path": value_string(vault_path) }),
            notices,
        )),
        VaultLock::Acquired(lock_file) => {
            let result = sync_vault_on_session_start_locked(vault_path, &mut notices);
            if let Some(file) = lock_file {
                let _ = file.unlock();
            }
            result.map(|res| (res, notices))
        }
    }
}

/// `_sync_vault_on_session_start_locked(vault_path, notices)`.
fn sync_vault_on_session_start_locked(
    vault_path: &Value,
    notices: &mut Vec<String>,
) -> Result<Value, String> {
    let active_op = has_in_progress_git_operation(vault_path)?;
    if let Some(op) = active_op {
        let status = if op == "rebase" {
            "skipped_rebase_in_progress".to_string()
        } else {
            format!("skipped_{op}_in_progress")
        };
        let name = path_name_attr(vault_path)?;
        notices.push(format!(
            "[Knowledge Compiler] Vault sync skipped for `{name}` because a manual Git operation (`{op}`) is currently in progress."
        ));
        return Ok(json!({ "status": status, "path": value_string(vault_path) }));
    }

    if !has_origin_remote(vault_path)? {
        return Ok(json!({ "status": "local_only", "path": value_string(vault_path) }));
    }

    let branch = get_active_branch(vault_path)?;
    let fetch_proc = run_git(&["git", "fetch", "origin", &branch], vault_path, 6)?;
    if fetch_proc.returncode != 0 {
        return Ok(json!({ "status": "offline", "path": value_string(vault_path) }));
    }

    let head_proc = run_git(&["git", "rev-parse", "HEAD"], vault_path, 5)?;
    let remote_proc = run_git(
        &["git", "rev-parse", &format!("origin/{branch}")],
        vault_path,
        5,
    )?;
    if head_proc.returncode != 0 || remote_proc.returncode != 0 {
        return Ok(json!({
            "status": "no_remote_branch",
            "path": value_string(vault_path),
        }));
    }

    let local_sha = py_strip(&head_proc.stdout).to_string();
    let remote_sha = py_strip(&remote_proc.stdout).to_string();
    if local_sha == remote_sha {
        return Ok(json!({
            "status": "up_to_date",
            "sha": head_chars(&local_sha, 7),
        }));
    }

    let remote_is_ancestor = run_git(
        &[
            "git",
            "merge-base",
            "--is-ancestor",
            &format!("origin/{branch}"),
            "HEAD",
        ],
        vault_path,
        5,
    )?
    .returncode
        == 0;
    if remote_is_ancestor {
        let push_proc = run_git(&["git", "push", "origin", &branch], vault_path, 8)?;
        return Ok(json!({
            "status": "pushed_pending",
            "pushed": push_proc.returncode == 0,
        }));
    }

    let dirty = has_output(&run_git(&["git", "status", "--porcelain"], vault_path, 5)?);
    let mut stashed = false;
    if dirty {
        let stash_proc = run_git(
            &[
                "git",
                "stash",
                "push",
                "-u",
                "-m",
                "kc-session-start-autostash",
            ],
            vault_path,
            8,
        )?;
        stashed =
            stash_proc.returncode == 0 && !stash_proc.stdout.contains("No local changes to save");
    }

    let local_is_ancestor = run_git(
        &[
            "git",
            "merge-base",
            "--is-ancestor",
            "HEAD",
            &format!("origin/{branch}"),
        ],
        vault_path,
        5,
    )?
    .returncode
        == 0;

    let mut sync_mode = "fast_forward".to_string();
    if local_is_ancestor {
        let ff_proc = run_git(
            &["git", "merge", "--ff-only", &format!("origin/{branch}")],
            vault_path,
            8,
        )?;
        if ff_proc.returncode != 0 {
            if stashed {
                let _ = run_git(&["git", "stash", "pop"], vault_path, 8)?;
            }
            return Ok(json!({ "status": "ff_failed" }));
        }
    } else {
        sync_mode = "rebased".to_string();
        let rb_res = rebase_onto_origin(vault_path, &branch)?;
        let ok = rb_res.get("ok").map(py_truthy).unwrap_or(false);
        if !ok {
            let raw_conflicted = match rb_res.get("conflicted_file") {
                Some(v) => py_str(v),
                None => "a vault note".to_string(),
            };
            let sanitized: String = raw_conflicted
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | ' ' | '-') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let conflicted = head_chars(&sanitized, 120);
            if stashed {
                let _ = run_git(&["git", "stash", "pop"], vault_path, 8)?;
            }
            notices.push(format!(
                "[Knowledge Compiler] Vault sync paused on `{conflicted}` because local and `origin/{branch}` edited the same prose lines (`git rebase --abort` ran cleanly so 0 conflict markers are on disk). Rebase and reconcile `{conflicted}` before editing vault notes."
            ));
            return Ok(json!({
                "status": "conflict_aborted",
                "conflicted_file": conflicted,
            }));
        }
    }

    if stashed {
        let pop_proc = run_git(&["git", "stash", "pop"], vault_path, 8)?;
        if pop_proc.returncode != 0 {
            if resolve_stash_pop_unmerged(vault_path)? {
                let _ = run_git(&["git", "stash", "drop", "-q"], vault_path, 5)?;
                let _ = run_git(&["git", "reset", "HEAD"], vault_path, 5)?;
            } else {
                let _ = run_git(&["git", "reset", "--hard", "HEAD"], vault_path, 5)?;
                let name = path_name_attr(vault_path)?;
                notices.push(format!(
                    "[Knowledge Compiler] Fast-forwarded `{name}` to `origin/{branch}` and preserved overlapping uncommitted local edits safely in `stash@{{0}}` (0 conflict markers on disk). Inspect `git stash show -p` to merge them."
                ));
            }
        }
    }

    run_vault_lint_fix(vault_path);

    if sync_mode == "rebased" && !dirty {
        let post_lint_dirty =
            has_output(&run_git(&["git", "status", "--porcelain"], vault_path, 5)?);
        if post_lint_dirty {
            stage_vault_files(vault_path)?;
            let cached = run_git(&["git", "diff", "--cached", "--quiet"], vault_path, 5)?;
            if cached.returncode != 0 {
                let _ = run_git(&["git", "commit", "--amend", "--no-edit"], vault_path, 5)?;
            }
        }
        let _ = run_git(&["git", "push", "origin", &branch], vault_path, 8)?;
    }

    Ok(json!({ "status": sync_mode, "path": value_string(vault_path) }))
}

/// `_fast_forward_clean_shared_repo(repo_path)`.
fn fast_forward_clean_shared_repo(repo_path: &Value) -> Result<Value, String> {
    let repo_flag = exists(&path_method(repo_path, "exists")?);
    if !repo_flag {
        return Ok(json!({ "status": "missing" }));
    }
    if !exists(&path_join_str(repo_path, ".git")?) {
        return Ok(json!({ "status": "missing" }));
    }
    let repo = path_method(repo_path, "exists")?;
    match acquire_vault_lock(&repo) {
        VaultLock::Locked => Ok(json!({ "status": "locked_skipped" })),
        VaultLock::Acquired(lock_file) => {
            let result = fast_forward_clean_wrapper(repo_path);
            if let Some(file) = lock_file {
                let _ = file.unlock();
            }
            result
        }
    }
}

fn fast_forward_clean_wrapper(repo_path: &Value) -> Result<Value, String> {
    let active_op = has_in_progress_git_operation(repo_path)?;
    if let Some(op) = active_op {
        let status = if op == "rebase" {
            "skipped_rebase_in_progress".to_string()
        } else {
            format!("skipped_{op}_in_progress")
        };
        return Ok(json!({ "status": status }));
    }
    if !has_origin_remote(repo_path)? {
        return Ok(json!({ "status": "no_origin" }));
    }
    fast_forward_clean_locked(repo_path)
}

/// `_fast_forward_clean_shared_repo_locked(repo_path)`.
fn fast_forward_clean_locked(repo_path: &Value) -> Result<Value, String> {
    let branch = get_active_branch(repo_path)?;
    if branch != "main" && branch != "master" {
        return Ok(json!({ "status": "feature_branch", "branch": branch }));
    }

    let dirty = has_output(&run_git(&["git", "status", "--porcelain"], repo_path, 5)?);
    if dirty {
        return Ok(json!({ "status": "dirty_skipped" }));
    }

    let before_sha =
        py_strip(&run_git(&["git", "rev-parse", "HEAD"], repo_path, 5)?.stdout).to_string();
    if run_git(&["git", "fetch", "origin", &branch], repo_path, 5)?.returncode != 0 {
        return Ok(json!({ "status": "offline" }));
    }

    let remote_sha = py_strip(
        &run_git(
            &["git", "rev-parse", &format!("origin/{branch}")],
            repo_path,
            5,
        )?
        .stdout,
    )
    .to_string();
    if remote_sha.is_empty() || before_sha == remote_sha {
        return Ok(json!({
            "status": "up_to_date",
            "updated": false,
            "sha": head_chars(&before_sha, 7),
        }));
    }

    let is_anc = run_git(
        &[
            "git",
            "merge-base",
            "--is-ancestor",
            "HEAD",
            &format!("origin/{branch}"),
        ],
        repo_path,
        5,
    )?
    .returncode
        == 0;
    if !is_anc {
        return Ok(json!({ "status": "ahead_or_diverged", "updated": false }));
    }

    let ff = run_git(
        &["git", "merge", "--ff-only", &format!("origin/{branch}")],
        repo_path,
        6,
    )?;
    if ff.returncode != 0 {
        return Ok(json!({ "status": "ff_failed", "updated": false }));
    }

    Ok(json!({
        "status": "fast_forwarded",
        "updated": true,
        "sha": head_chars(&remote_sha, 7),
    }))
}

/// `_ensure_global_scripts_link()`.
fn ensure_global_scripts_link() {
    if env_nonempty("KC_ENABLE_GLOBAL_SYMLINK") != "1" {
        return;
    }
    let attempt = (|| -> std::io::Result<()> {
        let active_scripts_dir = repo_root().join("scripts");
        let legacy_scripts_dir = py_home_dir()
            .join(".local")
            .join("share")
            .join("knowledge-compiler")
            .join("scripts");
        if !legacy_scripts_dir.exists() && active_scripts_dir.is_dir() {
            if let Some(parent) = legacy_scripts_dir.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::os::unix::fs::symlink(&active_scripts_dir, &legacy_scripts_dir)?;
        }
        Ok(())
    })();
    let _ = attempt;
}

fn session_path(arg: Option<&Value>, default: impl FnOnce() -> PathBuf) -> Result<PathBuf, String> {
    let base = match arg {
        Some(v) if py_truthy(v) => path_method(v, "expanduser")?,
        _ => default(),
    };
    Ok(py_resolve(&py_expanduser(&base)))
}

fn py_tempdir() -> PathBuf {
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

/// Port of `sync_session_start` (`scripts/hooks/session_sync.py:361`).
///
/// `vault_path` defaults to `None` in the source.
///
/// `ce_patterns_path` defaults to `None` in the source.
///
/// `compiler_repo_path` defaults to `None` in the source.
///
/// `debounce_seconds` defaults to `0.0` in the source.
///
/// `auto_reinstall_plugin` defaults to `False` in the source.
pub fn sync_session_start(
    vault_path: Option<Value>,
    ce_patterns_path: Option<Value>,
    compiler_repo_path: Option<Value>,
    debounce_seconds: f64,
    auto_reinstall_plugin: bool,
) -> Result<Value, String> {
    ensure_global_scripts_link();
    let v_path = session_path(vault_path.as_ref(), get_default_vault_path)?;
    let p_path = session_path(ce_patterns_path.as_ref(), || {
        py_resolve(&py_expanduser(Path::new("~/shared-okf-patterns")))
    })?;
    let c_path = session_path(compiler_repo_path.as_ref(), || {
        py_resolve(&py_expanduser(Path::new("~/knowledge-compiler")))
    })?;

    if check_and_mark_debounce("session_start", &v_path, debounce_seconds) {
        return Ok(json!({ "status": "debounced", "notices": [] }));
    }

    let vault_value = path_marker(&v_path);
    let (vault_res, notices) = sync_vault_on_session_start(&vault_value)?;
    let patterns_res = fast_forward_clean_shared_repo(&path_marker(&p_path))?;
    let compiler_res = fast_forward_clean_shared_repo(&path_marker(&c_path))?;

    let mut plugin_reinstalled = false;
    let compiler_updated = compiler_res.get("updated").map(py_truthy).unwrap_or(false);
    if compiler_updated && auto_reinstall_plugin && env_nonempty("KC_AUTO_REINSTALL_PLUGIN") == "1"
    {
        let installer = c_path.join("scripts").join("install_plugin.py");
        if is_file(&installer) {
            let exe = std::env::current_exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| "python3".to_string());
            let proc = proc_run_cmd(
                vec![exe, installer.to_string_lossy().to_string()],
                path_marker(&c_path),
                8,
                None,
            )?;
            plugin_reinstalled = proc.returncode == 0;
        }
    }

    Ok(json!({
        "status": "ok",
        "vault": vault_res,
        "shared_patterns": patterns_res,
        "compiler_repo": compiler_res,
        "plugin_reinstalled": plugin_reinstalled,
        "notices": notices,
    }))
}

/// Port of `format_session_start_output` (`scripts/hooks/session_sync.py:403`).
pub fn format_session_start_output(result: Value) -> Result<Value, String> {
    let map = expect_dict(&result, "get")?;
    let notices_value = map.get("notices").cloned().unwrap_or(Value::Null);
    if !py_truthy(&notices_value) {
        return Ok(json!({}));
    }
    let joined = match &notices_value {
        Value::String(s) => s
            .chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Array(items) => {
            let mut parts: Vec<String> = Vec::new();
            for (i, item) in items.iter().enumerate() {
                match item {
                    Value::String(s) => parts.push(s.clone()),
                    other => {
                        return Err(format!(
                            "TypeError: sequence item {i}: expected str instance, {} found",
                            py_type_name(other)
                        ));
                    }
                }
            }
            parts.join("\n")
        }
        Value::Object(o) => o.keys().cloned().collect::<Vec<_>>().join("\n"),
        _ => {
            return Err("TypeError: can only join an iterable".to_string());
        }
    };
    Ok(json!({
        "injectSteps": [
            { "systemMessage": { "systemMessage": joined } }
        ]
    }))
}

/// `_get_cooldown_seconds()`.
fn get_cooldown_seconds() -> f64 {
    let raw = py_strip(&env_nonempty("KC_SYNC_COOLDOWN_SECONDS")).to_string();
    if !raw.is_empty()
        && let Ok(value) = py_float_of(&Value::String(raw))
    {
        // `max(0.0, value)`: NaN and negatives give 0.0.
        return if value > 0.0 { value } else { 0.0 };
    }
    DEFAULT_PREINVOCATION_COOLDOWN_SECONDS
}

/// Port of `check_startup_sync_gate` (`scripts/hooks/session_sync.py:431`).
///
/// `session_dedup_seconds` defaults to `5.0` in the source.
///
/// `preinvocation_cooldown_seconds` defaults to `None` in the source.
///
/// `stamp_dir` defaults to `None` in the source.
pub fn check_startup_sync_gate(
    payload: Option<Value>,
    target_path: Value,
    session_dedup_seconds: f64,
    preinvocation_cooldown_seconds: Option<f64>,
    stamp_dir: Option<Value>,
) -> Result<Value, String> {
    let payload_value = match payload {
        Some(v) if py_truthy(&v) => v,
        _ => json!({}),
    };
    let is_pre_invocation = match &payload_value {
        Value::Object(map) => map.contains_key("invocationNum"),
        Value::Array(items) => items
            .iter()
            .any(|item| item.as_str() == Some("invocationNum")),
        Value::String(s) => s.contains("invocationNum"),
        other => {
            return Err(format!(
                "TypeError: argument of type '{}' is not iterable",
                py_type_name(other)
            ));
        }
    };

    if is_pre_invocation {
        let map = expect_dict(&payload_value, "get")?;
        let value = map.get("invocationNum").cloned().unwrap_or(json!(0));
        let value = if py_truthy(&value) { value } else { json!(0) };
        let inv_num: i128 = match py_int_of(&value) {
            Ok(n) => n,
            Err(err) if err.starts_with("OverflowError") => return Err(err),
            Err(_) => 0,
        };
        if inv_num > 0 {
            return Ok(tuple2(false, "intra_turn_loopback"));
        }
    }

    let cooldown = match preinvocation_cooldown_seconds {
        Some(v) => v,
        None => get_cooldown_seconds(),
    };
    let payload_map = expect_dict(&payload_value, "get")?;
    let conversation_value = payload_map
        .get("conversationId")
        .cloned()
        .unwrap_or(json!(""));
    let curr_conv = py_strip(&if py_truthy(&conversation_value) {
        py_str(&conversation_value)
    } else {
        String::new()
    })
    .to_string();
    let digest: String = sha256_hex(&format!("startup_sync:{}", value_string(&target_path)))
        .chars()
        .take(12)
        .collect();

    let stamp_name = format!("kc_startup_sync_{digest}.json");
    let stamp_file: PathBuf = match stamp_dir.as_ref().filter(|v| !v.is_null()) {
        Some(dir) => path_join_str(dir, &stamp_name)?,
        None => {
            let mut base = get_plugin_data_dir().join("stamps");
            let made = (|| -> std::io::Result<()> {
                std::fs::create_dir_all(&base)?;
                std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o700))?;
                Ok(())
            })();
            if made.is_err() {
                base = py_tempdir();
            }
            base.join(&stamp_name)
        }
    };
    let now = now_seconds();

    let outcome: Result<bool, String> = (|| {
        let mut cooldown_hit = false;
        if is_file(&stamp_file) {
            let text = std::fs::read_to_string(&stamp_file).map_err(|e| format!("OSError: {e}"))?;
            let prev_data: Value =
                serde_json::from_str(&text).map_err(|e| format!("JSONDecodeError: {e}"))?;
            let prev_map = expect_dict(&prev_data, "get")?;
            let ts_value = prev_map.get("ts").cloned().unwrap_or(json!(0.0));
            let prev_ts = py_float_of(&ts_value)?;
            let prev_conv_value = prev_map.get("conversationId").cloned().unwrap_or(json!(""));
            let prev_conv = py_strip(&if py_truthy(&prev_conv_value) {
                py_str(&prev_conv_value)
            } else {
                String::new()
            })
            .to_string();
            let switched_conversation =
                !curr_conv.is_empty() && !prev_conv.is_empty() && curr_conv != prev_conv;
            if !switched_conversation {
                let window = if is_pre_invocation {
                    cooldown
                } else {
                    session_dedup_seconds
                };
                let delta = now - prev_ts;
                if window > 0.0 && -0.05 <= delta && delta < window {
                    cooldown_hit = true;
                }
            }
        }
        if !cooldown_hit {
            let body = format!(
                "{{\"ts\": {}, \"conversationId\": {}}}",
                py_float_repr(now),
                py_json_ascii_string(&curr_conv)
            );
            std::fs::write(&stamp_file, body).map_err(|e| format!("OSError: {e}"))?;
        }
        Ok(cooldown_hit)
    })();
    if let Ok(true) = outcome {
        return Ok(tuple2(false, "cooldown"));
    }
    Ok(tuple2(true, "ready"))
}
