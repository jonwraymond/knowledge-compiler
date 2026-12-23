//! Git helpers from `scripts/hooks/auto_sync_vault.py`.

use std::path::PathBuf;

use serde_json::{Value, json};

use super::merge::{merge_index_markdown, merge_living_note_three_way, merge_log_markdown};
use super::proc::{ProcResult, has_output, run_cmd, stripped_lines};
use super::pypath::{path_join_path, path_join_str, py_resolve};
use super::pytext::py_strip;

fn run_git(args: &[&str], cwd: &Value, timeout: i64) -> Result<ProcResult, String> {
    run_cmd(
        args.iter().map(|s| s.to_string()).collect(),
        cwd.clone(),
        timeout,
        None,
    )
}

/// `has_origin_remote(repo_dir)`: `git remote get-url origin` succeeded and printed.
pub fn has_origin_remote(repo_dir: &Value) -> Result<bool, String> {
    let proc = run_git(&["git", "remote", "get-url", "origin"], repo_dir, 5)?;
    Ok(proc.returncode == 0 && has_output(&proc))
}

/// `get_active_branch(repo_dir)`: the symbolic branch, or `"main"` when detached.
pub fn get_active_branch(repo_dir: &Value) -> Result<String, String> {
    let proc = run_git(&["git", "symbolic-ref", "--short", "HEAD"], repo_dir, 5)?;
    let branch = py_strip(&proc.stdout).to_string();
    Ok(if proc.returncode == 0 && !branch.is_empty() {
        branch
    } else {
        "main".to_string()
    })
}

/// `_resolve_git_dir(repo_dir)`.
fn resolve_git_dir(repo_dir: &Value) -> Result<Option<PathBuf>, String> {
    let proc = run_git(&["git", "rev-parse", "--git-dir"], repo_dir, 5)?;
    if proc.returncode != 0 {
        return Ok(None);
    }
    let git_dir = PathBuf::from(py_strip(&proc.stdout));
    if git_dir.is_absolute() {
        return Ok(Some(py_resolve(&git_dir)));
    }
    let joined = path_join_path(repo_dir, &git_dir.to_string_lossy())?;
    Ok(Some(py_resolve(&joined)))
}

/// `is_rebase_in_progress(repo_dir)`.
pub fn is_rebase_in_progress(repo_dir: &Value) -> Result<bool, String> {
    let Some(git_dir) = resolve_git_dir(repo_dir)? else {
        return Ok(false);
    };
    Ok(git_dir.join("rebase-merge").exists() || git_dir.join("rebase-apply").exists())
}

/// `has_in_progress_git_operation(repo_dir)`: the active Git state, if any.
pub fn has_in_progress_git_operation(repo_dir: &Value) -> Result<Option<String>, String> {
    let Some(git_dir) = resolve_git_dir(repo_dir)? else {
        return Ok(None);
    };
    if git_dir.join("rebase-merge").exists() || git_dir.join("rebase-apply").exists() {
        return Ok(Some("rebase".to_string()));
    }
    let has_ref_or_file = |ref_name: &str| -> Result<bool, String> {
        if git_dir.join(ref_name).exists() {
            return Ok(true);
        }
        let proc = run_git(
            &["git", "rev-parse", "-q", "--verify", ref_name],
            repo_dir,
            5,
        )?;
        Ok(proc.returncode == 0 && has_output(&proc))
    };
    if has_ref_or_file("MERGE_HEAD")? {
        return Ok(Some("merge".to_string()));
    }
    if has_ref_or_file("CHERRY_PICK_HEAD")? {
        return Ok(Some("cherry_pick".to_string()));
    }
    if has_ref_or_file("REVERT_HEAD")? {
        return Ok(Some("revert".to_string()));
    }
    if git_dir.join("sequencer").exists() {
        return Ok(Some("sequencer".to_string()));
    }
    if git_dir.join("BISECT_LOG").exists() {
        return Ok(Some("bisect".to_string()));
    }
    let unmerged = run_git(
        &["git", "diff", "--name-only", "--diff-filter=U"],
        repo_dir,
        5,
    )?;
    if unmerged.returncode == 0 && has_output(&unmerged) {
        return Ok(Some("unmerged_conflicts".to_string()));
    }
    Ok(None)
}

/// `(bool, str)` as the bridge's `$tuple` marker.
fn tuple2(flag: bool, text: &str) -> Value {
    json!({ "$tuple": [flag, text] })
}

/// `resolve_unmerged_index_files(vault_path)`.
pub fn resolve_unmerged_index_files(vault_path: &Value) -> Result<Value, String> {
    let unmerged = run_git(
        &["git", "diff", "--name-only", "--diff-filter=U"],
        vault_path,
        5,
    )?;
    let unmerged_files = stripped_lines(&unmerged.stdout);
    for rel_path in unmerged_files {
        if !rel_path.ends_with(".md") {
            return Ok(tuple2(false, &rel_path));
        }
        let show = |stage: &str| -> Result<ProcResult, String> {
            let spec = format!(":{stage}:{rel_path}");
            run_git(&["git", "show", &spec], vault_path, 5)
        };
        let s1 = show("1")?;
        let s2 = show("2")?;
        let s3 = show("3")?;
        if s2.returncode != 0 || s3.returncode != 0 {
            return Ok(tuple2(false, &rel_path));
        }
        let base_txt = if s1.returncode == 0 {
            s1.stdout.clone()
        } else {
            String::new()
        };
        let remote_txt = s2.stdout.clone();
        let local_txt = s3.stdout.clone();

        let norm_rel = rel_path.replace('\\', "/");
        let merged: Option<String> = if norm_rel == "log.md" {
            Some(merge_log_markdown(&remote_txt, &local_txt))
        } else if norm_rel == "index.md" {
            Some(merge_index_markdown(&remote_txt, &local_txt))
        } else {
            merge_living_note_three_way(&base_txt, &remote_txt, &local_txt, vault_path)?
        };
        let Some(merged) = merged else {
            return Ok(tuple2(false, &rel_path));
        };
        if merged.contains("<<<<<<<") {
            return Ok(tuple2(false, &rel_path));
        }

        // `(vault_path / rel_path).write_text(merged, encoding="utf-8")`
        let target = path_join_str(vault_path, &rel_path)?;
        std::fs::write(&target, &merged).map_err(|e| {
            format!(
                "OSError: [Errno {}] {}: '{}'",
                e.raw_os_error().unwrap_or(0),
                e,
                target.display()
            )
        })?;
        let add_proc = run_git(&["git", "add", "--", &rel_path], vault_path, 5)?;
        if add_proc.returncode != 0 {
            return Ok(tuple2(false, &rel_path));
        }
    }
    Ok(tuple2(true, ""))
}

/// `rebase_onto_origin(vault_path, branch="main")`.
pub fn rebase_onto_origin(vault_path: &Value, branch: &str) -> Result<Value, String> {
    let mut editor_env = serde_json::Map::new();
    editor_env.insert("GIT_EDITOR".to_string(), json!("true"));
    let rebase_proc = run_cmd(
        vec![
            "git".to_string(),
            "rebase".to_string(),
            format!("origin/{branch}"),
        ],
        vault_path.clone(),
        15,
        Some(Value::Object(editor_env)),
    )?;
    if rebase_proc.returncode == 0 && !is_rebase_in_progress(vault_path)? {
        return Ok(json!({ "ok": true, "status": "rebased" }));
    }
    if !is_rebase_in_progress(vault_path)? {
        return Ok(json!({ "ok": false, "status": "rebase_failed", "conflicted_file": "" }));
    }
    for _ in 0..25 {
        if !is_rebase_in_progress(vault_path)? {
            break;
        }
        let resolved_value = resolve_unmerged_index_files(vault_path)?;
        let pair = resolved_value
            .get("$tuple")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let resolved = pair.first().and_then(Value::as_bool).unwrap_or(false);
        let failed_file = pair
            .get(1)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if !resolved {
            run_git(&["git", "rebase", "--abort"], vault_path, 10)?;
            return Ok(json!({
                "ok": false,
                "status": "conflict_aborted",
                "conflicted_file": failed_file,
            }));
        }
        let cont_proc = run_cmd(
            vec![
                "git".to_string(),
                "rebase".to_string(),
                "--continue".to_string(),
            ],
            vault_path.clone(),
            15,
            Some({
                let mut map = serde_json::Map::new();
                map.insert("GIT_EDITOR".to_string(), json!("true"));
                Value::Object(map)
            }),
        )?;
        if cont_proc.returncode == 0 && !is_rebase_in_progress(vault_path)? {
            return Ok(json!({ "ok": true, "status": "rebased_with_okf_merge" }));
        }
    }
    if is_rebase_in_progress(vault_path)? {
        run_git(&["git", "rebase", "--abort"], vault_path, 10)?;
        return Ok(json!({
            "ok": false,
            "status": "conflict_aborted",
            "conflicted_file": "unknown",
        }));
    }
    Ok(json!({ "ok": false, "status": "rebase_failed", "conflicted_file": "" }))
}
