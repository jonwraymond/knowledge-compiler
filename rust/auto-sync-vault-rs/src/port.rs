//! The Rust port of `scripts/hooks/auto_sync_vault.py`.
//!
//! The signatures mirror the source; after changing one, run `rust-anything refresh`
//! to regenerate the bindings. `rust-anything diff` checks behavior against what the
//! source recorded.
//!
//! Three generated files carry additions this port needs: `src/pyconv.rs` passes a
//! `pathlib.Path` argument as a `{"$path": ...}` marker, builds `Path` results,
//! and rebuilds `subprocess.CompletedProcess`; the Python shim encodes/decodes the
//! same markers; `src/lib.rs`'s `error` maps `FileNotFoundError`,
//! `PermissionError`, `NotADirectoryError`, `IsADirectoryError`, `OSError` and
//! `subprocess.TimeoutExpired`. Re-apply those after `rust-anything refresh`.

#![forbid(unsafe_code)]

mod sync;

// Shared with session-sync-rs (plain crate, no PyO3): two rust-anything
// crates cannot link each other because both export `PyInit__native`.
use kc_vault_shared::{gitops, merge, proc, pypath};

use serde_json::Value;

/// Port of `get_plugin_data_dir` (`scripts/hooks/auto_sync_vault.py:64`).
pub fn get_plugin_data_dir() -> Result<Value, String> {
    Ok(pypath::path_marker(&sync::get_plugin_data_dir()))
}

/// Port of `get_default_vault_path` (`scripts/hooks/auto_sync_vault.py:146`).
pub fn get_default_vault_path() -> Result<Value, String> {
    Ok(pypath::path_marker(&sync::get_default_vault_path()))
}

/// Port of `detect_harness` (`scripts/hooks/auto_sync_vault.py:161`).
///
/// `payload` defaults to `None` in the source.
pub fn detect_harness(payload: Option<Value>) -> Result<String, String> {
    sync::detect_harness(payload)
}

/// Port of `find_lint_script` (`scripts/hooks/auto_sync_vault.py:190`).
pub fn find_lint_script() -> Result<Option<Value>, String> {
    sync::find_lint_script()
}

/// Port of `run_cmd` (`scripts/hooks/auto_sync_vault.py:205`).
///
/// `timeout` defaults to `15` in the source.
///
/// `extra_env` defaults to `None` in the source.
pub fn run_cmd(
    args: Vec<String>,
    cwd: Value,
    timeout: i64,
    extra_env: Option<Value>,
) -> Result<Value, String> {
    let result = proc::run_cmd(args.clone(), cwd, timeout, extra_env)?;
    Ok(result.to_value(&args))
}

/// Port of `has_origin_remote` (`scripts/hooks/auto_sync_vault.py:228`).
pub fn has_origin_remote(repo_dir: Value) -> Result<bool, String> {
    gitops::has_origin_remote(&repo_dir)
}

/// Port of `get_active_branch` (`scripts/hooks/auto_sync_vault.py:234`).
pub fn get_active_branch(repo_dir: Value) -> Result<String, String> {
    gitops::get_active_branch(&repo_dir)
}

/// Port of `is_rebase_in_progress` (`scripts/hooks/auto_sync_vault.py:253`).
pub fn is_rebase_in_progress(repo_dir: Value) -> Result<bool, String> {
    gitops::is_rebase_in_progress(&repo_dir)
}

/// Port of `has_in_progress_git_operation` (`scripts/hooks/auto_sync_vault.py:260`).
pub fn has_in_progress_git_operation(repo_dir: Value) -> Result<Option<String>, String> {
    gitops::has_in_progress_git_operation(&repo_dir)
}

/// Port of `merge_log_markdown` (`scripts/hooks/auto_sync_vault.py:317`).
pub fn merge_log_markdown(remote_text: String, local_text: String) -> Result<String, String> {
    Ok(merge::merge_log_markdown(&remote_text, &local_text))
}

/// Port of `merge_index_markdown` (`scripts/hooks/auto_sync_vault.py:402`).
pub fn merge_index_markdown(remote_text: String, local_text: String) -> Result<String, String> {
    Ok(merge::merge_index_markdown(&remote_text, &local_text))
}

/// Port of `merge_living_note_three_way` (`scripts/hooks/auto_sync_vault.py:479`).
pub fn merge_living_note_three_way(
    base_text: String,
    remote_text: String,
    local_text: String,
    repo_dir: Value,
) -> Result<Option<String>, String> {
    merge::merge_living_note_three_way(&base_text, &remote_text, &local_text, &repo_dir)
}

/// Port of `resolve_unmerged_index_files` (`scripts/hooks/auto_sync_vault.py:516`).
pub fn resolve_unmerged_index_files(vault_path: Value) -> Result<Value, String> {
    gitops::resolve_unmerged_index_files(&vault_path)
}

/// Port of `rebase_onto_origin` (`scripts/hooks/auto_sync_vault.py:565`).
///
/// `branch` defaults to `"main"` in the source.
pub fn rebase_onto_origin(vault_path: Value, branch: String) -> Result<Value, String> {
    gitops::rebase_onto_origin(&vault_path, &branch)
}

/// Port of `sync_vault` (`scripts/hooks/auto_sync_vault.py:672`).
///
/// `conversation_id` defaults to `""` in the source.
///
/// `harness` defaults to `"Antigravity"` in the source.
///
/// `debounce_seconds` defaults to `0.0` in the source.
pub fn sync_vault(
    vault_path: Value,
    conversation_id: String,
    harness: String,
    debounce_seconds: f64,
) -> Result<Value, String> {
    sync::sync_vault(&vault_path, &conversation_id, &harness, debounce_seconds)
}
