//! Vault sync orchestration: data dirs, harness detection, locks, debounce,
//! staging and `sync_vault`.

use std::fs::{File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use kc_vault_shared::gitops::{
    get_active_branch, has_in_progress_git_operation, has_origin_remote, rebase_onto_origin,
};
use kc_vault_shared::proc::{has_output, run_cmd};
use kc_vault_shared::pypath::{
    exists, is_file, path_join_str, path_marker, path_method, py_expanduser, py_resolve,
    py_type_name, value_string,
};
use kc_vault_shared::pystr::{py_str, py_truthy};
use kc_vault_shared::pytext::py_strip;

const OKF_STAGE_PATHS: [&str; 8] = [
    "wiki",
    "bases",
    "tables",
    "index.md",
    "log.md",
    "purpose.md",
    "GEMINI.md",
    ".gitallowed",
];

const HARNESS: &str = "Antigravity";

fn env_value(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

/// `get_plugin_data_dir()`: the per-user writable runtime data directory.
pub fn get_plugin_data_dir() -> PathBuf {
    for env_key in [
        "PLUGIN_DATA",
        "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
        "KC_DATA_DIR",
    ] {
        let val = py_strip(&env_value(env_key)).to_string();
        if !val.is_empty() {
            return py_resolve(&py_expanduser(Path::new(&val)));
        }
    }
    let xdg_state = py_strip(&env_value("XDG_STATE_HOME")).to_string();
    if !xdg_state.is_empty() {
        let base = py_expanduser(Path::new(&xdg_state));
        return py_resolve(&base.join("knowledge-compiler"));
    }
    py_resolve(&py_expanduser(Path::new(
        "~/.local/share/knowledge-compiler",
    )))
}

/// `get_default_vault_path()`.
pub fn get_default_vault_path() -> PathBuf {
    let env_path = {
        let kc = env_value("KC_VAULT_PATH");
        if kc.is_empty() {
            env_value("OBSIDIAN_VAULT_PATH")
        } else {
            kc
        }
    };
    if !env_path.is_empty() {
        return py_resolve(&py_expanduser(Path::new(&env_path)));
    }
    for cand in ["~/knowledge-vault", "~/ObsidianVault"] {
        let path = py_expanduser(Path::new(cand));
        if exists(&path) {
            return py_resolve(&path);
        }
    }
    py_resolve(&py_expanduser(Path::new("~/ObsidianVault")))
}

/// `detect_harness(payload=None)`.
pub fn detect_harness(payload: Option<Value>) -> Result<String, String> {
    let payload = match payload {
        Some(v) if py_truthy(&v) => v,
        _ => json!({}),
    };
    match payload {
        Value::Object(map) => {
            // Every branch of the source returns HARNESS; the payload is still
            // read so a non-dict payload raises like `payload.get(...)` does.
            let transcript = match map.get("transcriptPath") {
                Some(v) => py_str(v),
                None => String::new(),
            };
            let _ = transcript;
            Ok(HARNESS.to_string())
        }
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(&other)
        )),
    }
}

/// The repository root this crate was built from (`scripts/`'s parent).
fn repo_root() -> PathBuf {
    match std::env::var_os("RUST_ANYTHING_REPO") {
        Some(repo) => py_resolve(Path::new(&repo)),
        None => py_resolve(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))),
    }
}

/// `find_lint_script()`: locate `vault_lint.py` across plugin, repo and home.
pub fn find_lint_script() -> Result<Option<Value>, String> {
    let root = repo_root();
    let home = py_expanduser(Path::new("~"));
    let candidates = [
        root.join("scripts").join("vault_lint.py"),
        root.join("scripts").join("vault_lint.py"),
        root.join("scripts").join("hooks").join("vault_lint.py"),
        home.join(".local/share/knowledge-compiler/scripts/vault_lint.py"),
        home.join("knowledge-compiler/scripts/vault_lint.py"),
    ];
    for candidate in candidates {
        if is_file(&candidate) {
            return Ok(Some(path_marker(&candidate)));
        }
    }
    Ok(None)
}

fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn current_uid() -> Option<u32> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().next().and_then(|s| s.parse().ok());
        }
    }
    None
}

fn now_seconds() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// `_check_and_mark_debounce(tag, target_path, debounce_seconds)`.
fn check_and_mark_debounce(tag: &str, target_path: &Path, debounce_seconds: f64) -> bool {
    if debounce_seconds <= 0.0 {
        return false;
    }
    let digest = sha256_hex(&format!("{}:{}", tag, target_path.to_string_lossy()));
    let digest = &digest[..12];
    let mut stamp_dir = get_plugin_data_dir().join("stamps");
    let made = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&stamp_dir)
        .map_err(|e| e.raw_os_error())
        .or_else(|_| if stamp_dir.is_dir() { Ok(()) } else { Err(()) })
        .is_ok();
    if made {
        let _ = std::fs::set_permissions(&stamp_dir, std::fs::Permissions::from_mode(0o700));
    } else {
        stamp_dir = kc_vault_shared::pypath::py_tempdir();
    }
    let stamp_file = stamp_dir.join(format!("kc_hook_{tag}_{digest}.stamp"));
    let now = now_seconds();
    if stamp_file.is_file()
        && let Ok(text) = std::fs::read_to_string(&stamp_file)
        && let Ok(last) = py_strip(&text).parse::<f64>()
    {
        let delta = now - last;
        if 0.0 <= delta && delta < debounce_seconds {
            return true;
        }
    }
    let _ = std::fs::write(&stamp_file, format!("{now:.3}"));
    false
}

/// Holds the vault lock file open until dropped (closing releases `flock`).
enum VaultLock {
    Acquired(Option<File>),
    Locked,
}

/// `acquire_vault_lock(vault_path)`: the source's `yield True` (acquired) or
/// `yield False` (another hook holds the lock or the lock path is a symlink).
fn acquire_vault_lock(vault_path: &Path) -> VaultLock {
    let resolved = py_resolve(&py_expanduser(vault_path));
    let sha16: String = sha256_hex(&resolved.to_string_lossy())
        .chars()
        .take(16)
        .collect();
    let uid_part = current_uid()
        .map(|u| u.to_string())
        .unwrap_or_else(|| "user".to_string());
    let lock_dirs = [
        get_plugin_data_dir().join("locks"),
        kc_vault_shared::pypath::py_tempdir().join(format!("kc-locks-{uid_part}")),
    ];
    let mut file: Option<File> = None;
    for lock_dir in lock_dirs {
        let _ = std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&lock_dir);
        let _ = std::fs::set_permissions(&lock_dir, std::fs::Permissions::from_mode(0o700));
        let lock_path = lock_dir.join(format!("vault-{sha16}.lock"));
        if std::fs::symlink_metadata(&lock_path)
            .map(|md| md.file_type().is_symlink())
            .unwrap_or(false)
        {
            return VaultLock::Locked;
        }
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&lock_path)
        {
            Ok(f) => {
                file = Some(f);
                break;
            }
            Err(_) => continue,
        }
    }
    let Some(lock_file) = file else {
        // No lock directory was usable: the source still proceeds.
        return VaultLock::Acquired(None);
    };
    match lock_file.try_lock() {
        Ok(()) => VaultLock::Acquired(Some(lock_file)),
        Err(std::fs::TryLockError::WouldBlock) => VaultLock::Locked,
        Err(std::fs::TryLockError::Error(_)) => VaultLock::Acquired(Some(lock_file)),
    }
}

/// `_run_vault_lint_fix(vault_path)`.
fn run_vault_lint_fix(vault_path: &Value) {
    let Ok(Some(script)) = find_lint_script() else {
        return;
    };
    let Some(script_path) = kc_vault_shared::pypath::marker_path(&script) else {
        return;
    };
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "python3".to_string());
    let _ = run_cmd(
        vec![
            exe,
            script_path.to_string_lossy().to_string(),
            value_string(vault_path),
            "--fix".to_string(),
        ],
        vault_path.clone(),
        10,
        None,
    );
}

/// `_stage_vault_files(vault_path)`.
fn stage_vault_files(vault_path: &Value) -> Result<(), String> {
    run_cmd(
        vec!["git".to_string(), "add".to_string(), "-u".to_string()],
        vault_path.clone(),
        15,
        None,
    )?;
    let mut existing: Vec<String> = Vec::new();
    for rel in OKF_STAGE_PATHS {
        let candidate = path_join_str(vault_path, rel)?;
        if exists(&candidate) {
            existing.push(rel.to_string());
        }
    }
    if !existing.is_empty() {
        let mut args = vec!["git".to_string(), "add".to_string(), "--".to_string()];
        args.extend(existing);
        run_cmd(args, vault_path.clone(), 15, None)?;
    }
    Ok(())
}

/// `sync_vault(vault_path, conversation_id="", harness="Antigravity", debounce_seconds=0.0)`.
pub fn sync_vault(
    vault_path: &Value,
    conversation_id: &str,
    harness: &str,
    debounce_seconds: f64,
) -> Result<Value, String> {
    let vault_exists = exists(&path_method(vault_path, "exists")?);
    if !vault_exists {
        return Ok(json!({
            "status": "skipped",
            "reason": format!("Not a git repository: {}", value_string(vault_path)),
        }));
    }
    let git_dir = path_join_str(vault_path, ".git")?;
    if !exists(&git_dir) {
        return Ok(json!({
            "status": "skipped",
            "reason": format!("Not a git repository: {}", value_string(vault_path)),
        }));
    }
    let vault = path_method(vault_path, "exists")?;

    if check_and_mark_debounce("stop", &vault, debounce_seconds) {
        return Ok(json!({
            "status": "debounced",
            "vault_path": value_string(vault_path),
            "harness": harness,
        }));
    }

    let guard = acquire_vault_lock(&vault);
    let VaultLock::Acquired(locked_file) = guard else {
        return Ok(json!({
            "status": "locked_skipped",
            "vault_path": value_string(vault_path),
            "harness": harness,
            "committed": false,
            "pushed": false,
        }));
    };
    let result = sync_vault_locked(vault_path, conversation_id, harness);
    if let Some(file) = locked_file {
        let _ = file.unlock();
    }
    result
}

fn sync_vault_locked(
    vault_path: &Value,
    conversation_id: &str,
    harness: &str,
) -> Result<Value, String> {
    let vault = path_method(vault_path, "exists")?;
    let _ = vault;
    let active_op = has_in_progress_git_operation(vault_path)?;
    if let Some(op) = active_op {
        let status = if op == "rebase" {
            "skipped_rebase_in_progress".to_string()
        } else {
            format!("skipped_{op}_in_progress")
        };
        return Ok(json!({
            "status": status,
            "vault_path": value_string(vault_path),
            "harness": harness,
            "committed": false,
            "pushed": false,
        }));
    }

    let branch = get_active_branch(vault_path)?;
    let remote_configured = has_origin_remote(vault_path)?;

    let status_proc = run_cmd(
        vec![
            "git".to_string(),
            "status".to_string(),
            "--porcelain".to_string(),
        ],
        vault_path.clone(),
        15,
        None,
    )?;
    let is_dirty = has_output(&status_proc);

    let mut has_unpushed = false;
    if remote_configured {
        let cherry_proc = run_cmd(
            vec!["git".to_string(), "cherry".to_string(), "-v".to_string()],
            vault_path.clone(),
            15,
            None,
        )?;
        if cherry_proc.returncode == 0 {
            has_unpushed = has_output(&cherry_proc);
        } else {
            let rev_proc = run_cmd(
                vec![
                    "git".to_string(),
                    "rev-list".to_string(),
                    "--count".to_string(),
                    format!("origin/{branch}..HEAD"),
                ],
                vault_path.clone(),
                15,
                None,
            )?;
            if rev_proc.returncode == 0 {
                let count_text = py_strip(&rev_proc.stdout);
                let count_text = if count_text.is_empty() {
                    "0"
                } else {
                    count_text
                };
                let count: i64 = count_text.parse().map_err(|_| {
                    format!(
                        "ValueError: invalid literal for int() with base 10: '{}'",
                        count_text
                    )
                })?;
                has_unpushed = count > 0;
            }
        }
    }

    if !is_dirty && !has_unpushed {
        return Ok(json!({
            "status": "clean",
            "vault_path": value_string(vault_path),
            "harness": harness,
        }));
    }

    let mut committed = false;
    if is_dirty {
        run_vault_lint_fix(vault_path);
        stage_vault_files(vault_path)?;
        let diff_proc = run_cmd(
            vec![
                "git".to_string(),
                "diff".to_string(),
                "--cached".to_string(),
                "--quiet".to_string(),
            ],
            vault_path.clone(),
            15,
            None,
        )?;
        if diff_proc.returncode != 0 {
            let short_id = if conversation_id.is_empty() {
                "session".to_string()
            } else {
                conversation_id.chars().take(8).collect()
            };
            let commit_msg = format!(
                "docs(auto-sync): compile updates from {harness} session [{short_id}] [skip ci]"
            );
            let commit_proc = run_cmd(
                vec![
                    "git".to_string(),
                    "commit".to_string(),
                    "-m".to_string(),
                    commit_msg,
                ],
                vault_path.clone(),
                15,
                None,
            )?;
            committed = commit_proc.returncode == 0;
        }
    }

    if !remote_configured || env_value("KC_AUTO_PUSH") == "0" {
        return Ok(json!({
            "status": "synced",
            "local_only": !remote_configured,
            "vault_path": value_string(vault_path),
            "harness": harness,
            "committed": committed,
            "pushed": false,
        }));
    }

    let mut pushed = false;
    let mut rebased = false;
    let mut conflict_aborted = false;
    let attempt: Result<(), String> = (|| {
        let push_proc = run_cmd(
            vec![
                "git".to_string(),
                "push".to_string(),
                "origin".to_string(),
                branch.clone(),
            ],
            vault_path.clone(),
            10,
            None,
        )?;
        pushed = push_proc.returncode == 0;
        if !pushed {
            let fetch_proc = run_cmd(
                vec![
                    "git".to_string(),
                    "fetch".to_string(),
                    "origin".to_string(),
                    branch.clone(),
                ],
                vault_path.clone(),
                8,
                None,
            )?;
            if fetch_proc.returncode == 0 {
                let rb_res = rebase_onto_origin(vault_path, &branch)?;
                let ok = rb_res.get("ok").and_then(Value::as_bool).unwrap_or(false);
                if ok {
                    rebased = true;
                    run_vault_lint_fix(vault_path);
                    let post_status = run_cmd(
                        vec![
                            "git".to_string(),
                            "status".to_string(),
                            "--porcelain".to_string(),
                        ],
                        vault_path.clone(),
                        15,
                        None,
                    )?;
                    if has_output(&post_status) {
                        stage_vault_files(vault_path)?;
                        let cached = run_cmd(
                            vec![
                                "git".to_string(),
                                "diff".to_string(),
                                "--cached".to_string(),
                                "--quiet".to_string(),
                            ],
                            vault_path.clone(),
                            15,
                            None,
                        )?;
                        if cached.returncode != 0 {
                            run_cmd(
                                vec![
                                    "git".to_string(),
                                    "commit".to_string(),
                                    "--amend".to_string(),
                                    "--no-edit".to_string(),
                                ],
                                vault_path.clone(),
                                15,
                                None,
                            )?;
                        }
                    }
                    let retry_push = run_cmd(
                        vec![
                            "git".to_string(),
                            "push".to_string(),
                            "origin".to_string(),
                            branch.clone(),
                        ],
                        vault_path.clone(),
                        10,
                        None,
                    )?;
                    pushed = retry_push.returncode == 0;
                } else {
                    conflict_aborted = true;
                }
            }
        }
        Ok(())
    })();
    if attempt.is_err() {
        pushed = false;
    }
    let _ = vault;
    Ok(json!({
        "status": "synced",
        "vault_path": value_string(vault_path),
        "harness": harness,
        "committed": committed,
        "pushed": pushed,
        "rebased": rebased,
        "conflict_aborted": conflict_aborted,
    }))
}
