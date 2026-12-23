//! Share/pull/init operations for `sync_patterns.py`.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fancy_regex::Captures;
use serde_json::{Map, Value, json};

use kc_vault_shared::pypath::{py_expanduser, py_resolve};

use super::pyre::{group, rx};
use super::pyutil::{
    create_dir_all, exists, expanded_resolved, glob_md_sorted, is_dir, is_file, os_err, path_stem,
    path_str, py_name, py_repr_str, read_text_ignore, read_text_strict, relative_to,
    require_path_attr, require_path_div, value_path, value_str, write_text,
};
use super::{
    check_content_security, find_vault_root, is_path_blocked, sanitize_markdown, set_value,
    verify_pattern_egress_security,
};

pub struct ProcOut {
    pub returncode: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ProcOut {
    /// `(proc.stderr or proc.stdout or "").strip()`.
    pub fn err_or_out(&self) -> String {
        if !self.stderr.is_empty() {
            self.stderr.trim().to_string()
        } else if !self.stdout.is_empty() {
            self.stdout.trim().to_string()
        } else {
            String::new()
        }
    }
}

/// `subprocess.run(args, capture_output=True, text=True, env=..., timeout=..., check=False)`.
pub fn run_cmd(
    args: &[String],
    cwd: Option<&Path>,
    env: Option<&HashMap<String, String>>,
    timeout: Option<Duration>,
) -> Result<ProcOut, String> {
    let Some(program) = args.first() else {
        return Err("ValueError: empty command".to_string());
    };
    let mut cmd = Command::new(program);
    cmd.args(&args[1..]);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    if let Some(envs) = env {
        cmd.env_clear();
        cmd.envs(envs.iter());
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!(
                "FileNotFoundError: [Errno 2] No such file or directory: '{}'",
                program
            )
        } else {
            format!("OSError: {e}")
        }
    })?;
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(pipe) = out_pipe.as_mut() {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(pipe) = err_pipe.as_mut() {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let status = match timeout {
        None => child.wait().map_err(|e| format!("OSError: {e}"))?,
        Some(limit) => {
            let start = Instant::now();
            loop {
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) => {
                        if start.elapsed() >= limit {
                            let _ = child.kill();
                            let _ = child.wait();
                            let secs = limit.as_secs();
                            return Err(format!(
                                "TimeoutExpired: Command '{}' timed out after {} seconds",
                                py_list_repr(args),
                                secs
                            ));
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => return Err(format!("OSError: {e}")),
                }
            }
        }
    };
    let stdout_bytes = out_thread.join().unwrap_or_default();
    let stderr_bytes = err_thread.join().unwrap_or_default();
    Ok(ProcOut {
        returncode: status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
    })
}

fn py_list_repr(args: &[String]) -> String {
    let items: Vec<String> = args.iter().map(|a| py_repr_str(a)).collect();
    format!("[{}]", items.join(", "))
}

fn env_map(extra: &[(&str, &str)]) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    for (k, v) in extra {
        env.insert((*k).to_string(), (*v).to_string());
    }
    env
}

fn git_args(repo: &Path, rest: &[&str]) -> Vec<String> {
    let mut args = vec!["git".to_string(), "-C".to_string(), path_str(repo)];
    args.extend(rest.iter().map(|s| (*s).to_string()));
    args
}

fn extract_field<'a>(value: &'a Value, key: &str) -> &'a Value {
    value
        .as_object()
        .and_then(|o| o.get(key))
        .unwrap_or(&Value::Null)
}

/// `_collect_shared_targets`.
fn collect_shared_targets(repo_root: Option<&Value>) -> Result<Option<HashSet<String>>, String> {
    let Some(root_value) = repo_root else {
        return Ok(None);
    };
    if !super::pyutil::truthy(root_value) {
        return Ok(None);
    }
    let root = require_path_attr(root_value, "is_dir")?;
    if !is_dir(&root) {
        return Ok(None);
    }
    let mut valid: HashSet<String> = HashSet::new();
    let wiki = root.join("wiki");
    if exists(&wiki) {
        for md in super::pyutil::rglob_md(&wiki) {
            let rel = relative_to(&md, &root)?;
            valid.insert(rel.clone());
            valid.insert(rel.strip_suffix(".md").unwrap_or(&rel).to_string());
            let name = py_name(&md);
            valid.insert(name.clone());
            valid.insert(super::pyutil::py_stem(&name));
        }
    }
    for root_doc in ["index.md", "GEMINI.md", "README.md", "log.md"] {
        if is_file(&root.join(root_doc)) {
            valid.insert(root_doc.to_string());
            valid.insert(root_doc.trim_end_matches(".md").to_string());
        }
    }
    Ok(Some(valid))
}

fn path_from_value(value: &Value) -> Result<PathBuf, String> {
    value_path(value)
}

fn fresh_temp_dir(prefix: &str) -> PathBuf {
    let base = kc_vault_shared::pypath::py_tempdir();
    let mut n = 0u64;
    loop {
        n += 1;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let candidate = base.join(format!("{prefix}{}_{}_{}", std::process::id(), nanos, n));
        if create_dir_all(&candidate).is_ok() {
            return candidate;
        }
        if n > 1000 {
            return candidate;
        }
    }
}

/// `share_pattern`.
pub fn share_pattern(
    pattern_file: Value,
    target_repo_path: Value,
    vault_root: Option<Value>,
    dry_run: bool,
) -> Result<Value, String> {
    let mut vault: Option<PathBuf> = match &vault_root {
        Some(v) => Some(py_resolve(&require_path_attr(v, "resolve")?)),
        None => None,
    };
    if vault.is_none() {
        let pattern_probe = require_path_attr(&pattern_file, "is_absolute")?;
        let found = if pattern_probe.is_absolute() {
            let parent = pattern_probe
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            find_vault_root(Some(json!({"$path": parent})))?
        } else {
            find_vault_root(None)?
        };
        vault = Some(path_from_value(&found)?);
    }
    let vault = py_resolve(vault.as_deref().unwrap_or(Path::new("/")));
    let mut pattern = require_path_attr(&pattern_file, "is_absolute")?;
    if !pattern.is_absolute() {
        let joined = vault.join(&pattern);
        if exists(&joined) {
            pattern = py_resolve(&joined);
        } else {
            pattern = py_resolve(&pattern);
        }
    } else {
        pattern = py_resolve(&pattern);
    }

    let rel_path = match relative_to(&pattern, &vault) {
        Ok(rel) => rel,
        Err(_) => {
            return Err(format!(
                "SecurityException: File '{}' is outside the vault root '{}'.",
                path_str(&pattern),
                path_str(&vault)
            ));
        }
    };

    let blocked_v = is_path_blocked(rel_path.clone())?;
    let blocked_tuple = blocked_v
        .get("$tuple")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let blocked = blocked_tuple
        .first()
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reason = blocked_tuple
        .get(1)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if blocked {
        return Err(format!(
            "SecurityException: Cannot share file '{rel_path}': {reason}"
        ));
    }
    if !(rel_path.starts_with("wiki/concepts/") || rel_path.starts_with("wiki/patterns/")) {
        return Err(format!(
            "SecurityException: Only notes from 'wiki/concepts/' or 'wiki/patterns/' may be shared. Attempted: '{rel_path}'"
        ));
    }

    let content = read_text_strict(&pattern)?;
    let violations = check_content_security(content.clone())?;
    if !violations.is_empty() {
        return Err(format!(
            "SecurityException: Cannot share '{rel_path}': {}",
            violations.join("; ")
        ));
    }

    let mut shared_targets = collect_shared_targets(Some(&target_repo_path))?;
    if let Some(set) = shared_targets.as_mut() {
        set.insert(path_stem(&pattern));
        set.insert(rel_path.clone());
        set.insert(
            rel_path
                .strip_suffix(".md")
                .unwrap_or(&rel_path)
                .to_string(),
        );
    }
    let valid_value = shared_targets
        .as_ref()
        .map(|set| set_value(set.iter().cloned()));
    let sanitized = sanitize_markdown(
        content,
        Some(json!({"$path": vault.to_string_lossy()})),
        None,
        valid_value,
    )?;
    let sanitized_tuple = sanitized
        .get("$tuple")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| "ValueError: sanitize_markdown returned no tuple".to_string())?;
    let sanitized_content = sanitized_tuple
        .first()
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let scrub_notes = sanitized_tuple
        .get(1)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let dest_file = require_path_div(&target_repo_path, &rel_path)?;
    let target_path = require_path_attr(&target_repo_path, "is_dir")?;
    let dest_rel_str = relative_to(&dest_file, &target_path)?.replace('\\', "/");

    let mut egress_violations = verify_pattern_egress_security(
        sanitized_content.clone(),
        Some(json!({"$path": vault.to_string_lossy()})),
        rel_path.clone(),
    )?;
    let dest_violations = verify_pattern_egress_security(
        String::new(),
        Some(json!({"$path": vault.to_string_lossy()})),
        dest_rel_str,
    )?;
    for dv in dest_violations {
        if !egress_violations.contains(&dv) {
            egress_violations.push(dv);
        }
    }
    if !egress_violations.is_empty() {
        let diag = format!("\n  - {}", egress_violations.join("\n  - "));
        return Err(format!(
            "SecurityException: Mandatory egress security check failed for '{rel_path}':{diag}"
        ));
    }

    if !dry_run {
        if let Some(parent) = dest_file.parent() {
            create_dir_all(parent)?;
        }
        write_text(&dest_file, &sanitized_content)?;
        update_target_index(
            json!({"$path": target_path.to_string_lossy()}),
            rel_path.clone(),
            path_stem(&pattern),
        )?;
        append_target_log(
            json!({"$path": target_path.to_string_lossy()}),
            path_stem(&pattern),
            rel_path.clone(),
        )?;
    }
    let mut out = Map::new();
    out.insert("success".to_string(), json!(true));
    out.insert("source".to_string(), json!(rel_path));
    out.insert(
        "destination".to_string(),
        json!(relative_to(&dest_file, &target_path)?.replace('\\', "/")),
    );
    out.insert("scrub_notes".to_string(), Value::Array(scrub_notes));
    out.insert("dry_run".to_string(), json!(dry_run));
    Ok(Value::Object(out))
}

fn validate_clone_repo_url(repo_url: &str) -> Result<String, String> {
    let cleaned = repo_url.trim().to_string();
    if cleaned.is_empty() {
        return Err("ValueError: Shared patterns repository URL cannot be empty.".to_string());
    }
    if cleaned.starts_with('-') {
        return Err(format!(
            "ValueError: Invalid repository URL (leading dash rejected): {}",
            py_repr_str(&cleaned)
        ));
    }
    if ["https://", "ssh://", "git@", "file://"]
        .iter()
        .any(|p| cleaned.starts_with(p))
    {
        return Ok(cleaned);
    }
    let candidate = py_expanduser(Path::new(&cleaned));
    if exists(&candidate) && is_dir(&candidate) {
        return Ok(path_str(&py_resolve(&candidate)));
    }
    Err(format!(
        "ValueError: Unsupported shared patterns repository URL scheme: {}. Use https://, ssh://, git@, file://, or an existing local git directory.",
        py_repr_str(&cleaned)
    ))
}

/// `open_pattern_pr`.
pub fn open_pattern_pr(
    pattern_file: Value,
    target_repo_path: Value,
    vault_root: Option<Value>,
    branch_name: Option<String>,
    base_branch: String,
    pr_title: Option<String>,
    dry_run: bool,
) -> Result<Value, String> {
    let target = py_resolve(&path_from_value(&target_repo_path)?);
    if !is_dir(&target) {
        return Err(format!(
            "ValueError: Target repository directory not found: {}",
            path_str(&target)
        ));
    }
    let git_check = run_cmd(
        &git_args(&target, &["rev-parse", "--git-dir"]),
        None,
        None,
        None,
    )?;
    if git_check.returncode != 0 {
        return Err(format!(
            "ValueError: Target directory is not a Git repository: {}",
            path_str(&target)
        ));
    }

    let pattern = path_from_value(&pattern_file)?;
    let stem = path_stem(&pattern);
    let slug_re = rx(r"[^a-z0-9]+")?;
    let slug_raw = slug_re
        .replace_all(&stem.to_lowercase(), |_: &Captures<'_, str>| "-")
        .into_owned();
    let slug = slug_raw.trim_matches('-').to_string();
    let slug = if slug.is_empty() {
        "pattern".to_string()
    } else {
        slug
    };
    let raw_branch = match &branch_name {
        Some(b) if !b.is_empty() => b.clone(),
        _ => format!("docs/share-{slug}"),
    };
    let branch = raw_branch.trim().to_string();
    let branch_bad = branch.is_empty()
        || branch.starts_with('-')
        || branch.contains("..")
        || branch.chars().any(|c| c.is_whitespace());
    if branch_bad {
        return Err(format!(
            "ValueError: Invalid Git branch name: {}",
            py_repr_str(&branch)
        ));
    }
    let raw_base = if base_branch.is_empty() {
        "main".to_string()
    } else {
        base_branch.clone()
    };
    let base = raw_base.trim().to_string();
    let base_bad = base.is_empty()
        || base.starts_with('-')
        || base.contains("..")
        || base.chars().any(|c| c.is_whitespace());
    if base_bad {
        return Err(format!(
            "ValueError: Invalid base branch name: {}",
            py_repr_str(&base)
        ));
    }

    if dry_run {
        let dry_res = share_pattern(
            pattern_file.clone(),
            json!({"$path": target.to_string_lossy()}),
            vault_root.clone(),
            true,
        )?;
        let mut out = Map::new();
        out.insert("success".to_string(), json!(true));
        out.insert("dry_run".to_string(), json!(true));
        out.insert("branch".to_string(), json!(branch));
        out.insert("base".to_string(), json!(base));
        out.insert(
            "source".to_string(),
            extract_field(&dry_res, "source").clone(),
        );
        out.insert(
            "destination".to_string(),
            extract_field(&dry_res, "destination").clone(),
        );
        out.insert(
            "scrub_notes".to_string(),
            extract_field(&dry_res, "scrub_notes").clone(),
        );
        out.insert("pr_url".to_string(), Value::Null);
        return Ok(Value::Object(out));
    }

    let mut start_ref = "HEAD".to_string();
    for candidate_ref in [format!("origin/{base}"), base.clone()] {
        let chk = run_cmd(
            &git_args(&target, &["rev-parse", "--verify", &candidate_ref]),
            None,
            None,
            None,
        )?;
        if chk.returncode == 0 {
            start_ref = candidate_ref;
            break;
        }
    }

    let wt_parent = fresh_temp_dir("kc_share_pr_");
    let wt_dir = wt_parent.join("wt");
    let result = (|| -> Result<Value, String> {
        let wt_add = run_cmd(
            &git_args(
                &target,
                &[
                    "worktree",
                    "add",
                    "-B",
                    &branch,
                    &path_str(&wt_dir),
                    &start_ref,
                ],
            ),
            None,
            None,
            None,
        )?;
        if wt_add.returncode != 0 {
            return Err(format!(
                "ValueError: Failed to create isolated git worktree: {}",
                wt_add.err_or_out()
            ));
        }

        let res = share_pattern(
            pattern_file.clone(),
            json!({"$path": wt_dir.to_string_lossy()}),
            vault_root.clone(),
            false,
        )?;

        let validator_script = wt_dir.join("scripts").join("validate_patterns.py");
        if is_file(&validator_script) {
            let python = std::env::var("PYTHON").unwrap_or_else(|_| "python3".to_string());
            let val_proc = run_cmd(
                &[python, path_str(&validator_script)],
                Some(&wt_dir),
                None,
                None,
            )?;
            if val_proc.returncode != 0 {
                return Err(format!(
                    "SecurityException: Target repository validation failed:\n{}",
                    val_proc.err_or_out()
                ));
            }
        }

        let dest = extract_field(&res, "destination")
            .as_str()
            .unwrap_or("")
            .to_string();
        let stage_candidates = [dest.clone(), "index.md".to_string(), "log.md".to_string()];
        let to_stage: Vec<String> = stage_candidates
            .into_iter()
            .filter(|p| exists(&wt_dir.join(p)))
            .collect();
        let mut add_args = git_args(&wt_dir, &["add", "--"]);
        add_args.extend(to_stage.iter().cloned());
        let add_proc = run_cmd(&add_args, None, None, None)?;
        if add_proc.returncode != 0 {
            return Err(format!(
                "ValueError: Git operation failed: {}",
                add_proc.err_or_out()
            ));
        }

        let diff_chk = run_cmd(
            &git_args(&wt_dir, &["diff", "--cached", "--quiet"]),
            None,
            None,
            None,
        )?;
        let raw_title = match &pr_title {
            Some(t) if !t.is_empty() => t.clone(),
            _ => format!("docs(patterns): share {stem} pattern"),
        };
        let title = raw_title.trim().to_string();
        if diff_chk.returncode != 0 {
            let commit_proc = run_cmd(
                &git_args(&wt_dir, &["commit", "-m", &title]),
                None,
                None,
                None,
            )?;
            if commit_proc.returncode != 0 {
                return Err(format!(
                    "ValueError: git commit failed: {}",
                    commit_proc.err_or_out()
                ));
            }
        }

        let push_proc = run_cmd(
            &git_args(&wt_dir, &["push", "-u", "origin", &branch]),
            None,
            None,
            None,
        )?;
        if push_proc.returncode != 0 {
            return Err(format!(
                "ValueError: git push failed for branch '{branch}': {}",
                push_proc.err_or_out()
            ));
        }

        let pr_body = format!(
            "Shares sanitized pattern `{dest}` with full OKF v0.2 compliance and zero private identifiers."
        );
        let gh_proc = run_cmd(
            &[
                "gh".to_string(),
                "pr".to_string(),
                "create".to_string(),
                "--base".to_string(),
                base.clone(),
                "--head".to_string(),
                branch.clone(),
                "--title".to_string(),
                title.clone(),
                "--body".to_string(),
                pr_body,
            ],
            Some(&wt_dir),
            None,
            None,
        )?;
        if gh_proc.returncode != 0 {
            return Err(format!(
                "ValueError: gh pr create failed: {}",
                gh_proc.err_or_out()
            ));
        }

        let mut pr_url = String::new();
        for line in gh_proc.stdout.lines().rev() {
            let cand = line.trim();
            if cand.starts_with("https://") || cand.starts_with("http://") {
                pr_url = cand.to_string();
                break;
            }
        }
        if pr_url.is_empty() {
            pr_url = gh_proc.stdout.trim().to_string();
        }

        let mut out = Map::new();
        out.insert("success".to_string(), json!(true));
        out.insert("dry_run".to_string(), json!(false));
        out.insert("branch".to_string(), json!(branch));
        out.insert("base".to_string(), json!(base));
        out.insert("source".to_string(), extract_field(&res, "source").clone());
        out.insert(
            "destination".to_string(),
            extract_field(&res, "destination").clone(),
        );
        out.insert(
            "scrub_notes".to_string(),
            extract_field(&res, "scrub_notes").clone(),
        );
        out.insert("pr_url".to_string(), json!(pr_url));
        Ok(Value::Object(out))
    })();

    let _ = run_cmd(
        &git_args(
            &target,
            &["worktree", "remove", "--force", &path_str(&wt_dir)],
        ),
        None,
        None,
        None,
    );
    let _ = run_cmd(&git_args(&target, &["worktree", "prune"]), None, None, None);
    let _ = std::fs::remove_dir_all(&wt_parent);
    result
}

/// `resolve_patterns_repo_dir`.
pub fn resolve_patterns_repo_dir(
    explicit_dir: Option<Value>,
    vault_root: Option<Value>,
) -> Result<Option<Value>, String> {
    if let Some(explicit) = &explicit_dir {
        let text = value_str(explicit);
        if !text.trim().is_empty() {
            let cand = expanded_resolved(&path_from_value(explicit)?);
            return Ok(if exists(&cand) {
                Some(json!({"$path": cand.to_string_lossy()}))
            } else {
                None
            });
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    for env_key in super::PATTERNS_ENV_KEYS_PUBLIC {
        let env_val = std::env::var(env_key).unwrap_or_default();
        let env_val = env_val.trim();
        if !env_val.is_empty() {
            candidates.push(py_expanduser(Path::new(env_val)));
        }
    }
    let home = kc_vault_shared::pypath::py_home_dir();
    let vault_parent: Option<PathBuf> = match &vault_root {
        Some(v) => Some(require_path_attr(v, "parent")?),
        None => None,
    };
    for dir_name in super::PATTERNS_DIR_NAMES_PUBLIC {
        candidates.push(home.join(dir_name));
        if let Some(vp) = &vault_parent {
            let parent = vp
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| vp.clone());
            candidates.push(parent.join(dir_name));
        }
        candidates.push(
            home.join(".cache")
                .join("knowledge-compiler")
                .join(dir_name),
        );
    }
    let mut seen: HashSet<String> = HashSet::new();
    for cand in candidates {
        let key = path_str(&cand);
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);
        if exists(&cand) && is_dir(&cand) {
            let resolved = py_resolve(&cand);
            return Ok(Some(json!({"$path": resolved.to_string_lossy()})));
        }
    }
    Ok(None)
}

/// `default_patterns_clone_target`.
pub fn default_patterns_clone_target(explicit_dir: Option<Value>) -> Result<Value, String> {
    if let Some(explicit) = &explicit_dir {
        let text = value_str(explicit);
        if !text.trim().is_empty() {
            let p = expanded_resolved(&path_from_value(explicit)?);
            return Ok(json!({"$path": p.to_string_lossy()}));
        }
    }
    for env_key in super::PATTERNS_ENV_KEYS_PUBLIC {
        let env_val = std::env::var(env_key).unwrap_or_default();
        let env_val = env_val.trim();
        if !env_val.is_empty() {
            let p = expanded_resolved(Path::new(env_val));
            return Ok(json!({"$path": p.to_string_lossy()}));
        }
    }
    let home = kc_vault_shared::pypath::py_home_dir();
    let p = py_resolve(&home.join(super::PATTERNS_DIR_NAMES_PUBLIC[0]));
    Ok(json!({"$path": p.to_string_lossy()}))
}

/// `ensure_patterns_repo`.
pub fn ensure_patterns_repo(
    repo_dir: Option<Value>,
    repo_url: Option<String>,
    vault_root: Option<Value>,
    auto_clone: bool,
    pull_latest: bool,
    dry_run: bool,
    timeout_sec: i64,
) -> Result<Value, String> {
    let existing = resolve_patterns_repo_dir(repo_dir.clone(), vault_root.clone())?;
    let git_env = env_map(&[("GIT_TERMINAL_PROMPT", "0")]);
    let timeout = Some(Duration::from_secs(timeout_sec.max(0) as u64));

    if let Some(existing_v) = existing {
        let existing_path = path_from_value(&existing_v)?;
        let mut result = Map::new();
        result.insert("ok".to_string(), json!(true));
        result.insert("path".to_string(), existing_v.clone());
        result.insert("cloned".to_string(), json!(false));
        result.insert("updated_remote".to_string(), json!(false));
        result.insert("warning".to_string(), json!(""));
        result.insert(
            "fallback_hint".to_string(),
            json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
        );
        if pull_latest && !dry_run && exists(&existing_path.join(".git")) {
            match run_cmd(
                &git_args(&existing_path, &["pull", "--ff-only"]),
                None,
                Some(&git_env),
                timeout,
            ) {
                Ok(proc) => {
                    if proc.returncode == 0 {
                        result.insert("updated_remote".to_string(), json!(true));
                    } else {
                        let raw = proc.err_or_out();
                        let lines: Vec<String> =
                            super::pyutil::splitlines(&raw).into_iter().collect();
                        let last = lines
                            .last()
                            .filter(|l| !l.is_empty())
                            .cloned()
                            .unwrap_or_else(|| "non-zero exit".to_string());
                        result.insert(
                            "warning".to_string(),
                            json!(format!(
                                "Skipped upstream git pull ({last}); using existing local clone."
                            )),
                        );
                    }
                }
                Err(exc) => {
                    result.insert(
                        "warning".to_string(),
                        json!(format!(
                            "Skipped upstream git pull ({exc}); using existing local clone."
                        )),
                    );
                }
            }
        }
        return Ok(Value::Object(result));
    }

    let clone_target_v = default_patterns_clone_target(repo_dir)?;
    let clone_target = path_from_value(&clone_target_v)?;
    let url_from_arg = repo_url.as_deref().unwrap_or("").trim().to_string();
    let url_from_env = std::env::var("OKF_PATTERNS_REPO_URL")
        .unwrap_or_default()
        .trim()
        .to_string();
    let resolved_url = if !url_from_arg.is_empty() {
        url_from_arg
    } else if !url_from_env.is_empty() {
        url_from_env
    } else {
        String::new()
    };

    if dry_run {
        let mut out = Map::new();
        out.insert("ok".to_string(), json!(false));
        out.insert("dry_run_missing".to_string(), json!(true));
        out.insert("path".to_string(), clone_target_v.clone());
        out.insert("repo_url".to_string(), json!(resolved_url));
        out.insert("cloned".to_string(), json!(false));
        out.insert(
            "error".to_string(),
            json!(format!(
                "Shared patterns repository is not cloned at {} yet.",
                path_str(&clone_target)
            )),
        );
        out.insert(
            "fallback_hint".to_string(),
            json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
        );
        return Ok(Value::Object(out));
    }
    if !auto_clone {
        let mut out = Map::new();
        out.insert("ok".to_string(), json!(false));
        out.insert("path".to_string(), clone_target_v.clone());
        out.insert("repo_url".to_string(), json!(resolved_url));
        out.insert("cloned".to_string(), json!(false));
        out.insert(
            "error".to_string(),
            json!(format!(
                "Shared patterns repository not found at {} (auto-clone disabled).",
                path_str(&clone_target)
            )),
        );
        out.insert(
            "fallback_hint".to_string(),
            json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
        );
        return Ok(Value::Object(out));
    }
    if resolved_url.is_empty() {
        let mut out = Map::new();
        out.insert("ok".to_string(), json!(false));
        out.insert("path".to_string(), clone_target_v.clone());
        out.insert("repo_url".to_string(), json!(""));
        out.insert("cloned".to_string(), json!(false));
        out.insert(
            "error".to_string(),
            json!("Shared patterns repository not found locally and no --repo-url was configured."),
        );
        out.insert(
            "fallback_hint".to_string(),
            json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
        );
        return Ok(Value::Object(out));
    }

    let safe_url = validate_clone_repo_url(&resolved_url)?;
    if let Some(parent) = clone_target.parent() {
        create_dir_all(parent)?;
    }
    let clone_proc = run_cmd(
        &[
            "git".to_string(),
            "clone".to_string(),
            "--depth".to_string(),
            "1".to_string(),
            "--".to_string(),
            safe_url.clone(),
            path_str(&clone_target),
        ],
        None,
        Some(&git_env),
        timeout,
    );
    match clone_proc {
        Err(exc) => {
            let mut out = Map::new();
            out.insert("ok".to_string(), json!(false));
            out.insert("path".to_string(), clone_target_v.clone());
            out.insert("repo_url".to_string(), json!(safe_url));
            out.insert("cloned".to_string(), json!(false));
            out.insert(
                "error".to_string(),
                json!(format!("Auto-clone of {safe_url} failed: {exc}")),
            );
            out.insert(
                "fallback_hint".to_string(),
                json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
            );
            Ok(Value::Object(out))
        }
        Ok(proc) => {
            if proc.returncode != 0 {
                let raw = proc.err_or_out();
                let lines: Vec<String> = super::pyutil::splitlines(&raw);
                let detail = lines
                    .last()
                    .filter(|l| !l.is_empty())
                    .cloned()
                    .unwrap_or_else(|| format!("git clone exited with code {}", proc.returncode));
                let mut out = Map::new();
                out.insert("ok".to_string(), json!(false));
                out.insert("path".to_string(), clone_target_v.clone());
                out.insert("repo_url".to_string(), json!(safe_url));
                out.insert("cloned".to_string(), json!(false));
                out.insert(
                    "error".to_string(),
                    json!(format!(
                        "Could not auto-clone {safe_url} into {}: {detail}",
                        path_str(&clone_target)
                    )),
                );
                out.insert(
                    "fallback_hint".to_string(),
                    json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
                );
                return Ok(Value::Object(out));
            }
            let resolved = py_resolve(&clone_target);
            let mut out = Map::new();
            out.insert("ok".to_string(), json!(true));
            out.insert(
                "path".to_string(),
                json!({"$path": resolved.to_string_lossy()}),
            );
            out.insert("repo_url".to_string(), json!(safe_url));
            out.insert("cloned".to_string(), json!(true));
            out.insert("updated_remote".to_string(), json!(true));
            out.insert("warning".to_string(), json!(""));
            out.insert(
                "fallback_hint".to_string(),
                json!(super::PATTERNS_FALLBACK_HINT_PUBLIC),
            );
            Ok(Value::Object(out))
        }
    }
}

fn extract_updated_date(text: &str) -> Result<String, String> {
    if !text.starts_with("---") {
        return Ok(String::new());
    }
    let parts: Vec<&str> = text.splitn(3, "---").collect();
    if parts.len() < 3 {
        return Ok(String::new());
    }
    let re = rx(r#"(?m)^updated:\s*['"]?(\d{4}-\d{2}-\d{2})"#)?;
    match re.captures(parts[1]) {
        Ok(Some(caps)) => Ok(group(&caps, 1)),
        _ => Ok(String::new()),
    }
}

/// `pull_patterns`.
pub fn pull_patterns(
    source_repo_path: Value,
    vault_root: Option<Value>,
    dry_run: bool,
    overwrite: bool,
) -> Result<Value, String> {
    let source = require_path_attr(&source_repo_path, "exists")?;
    if !exists(&source) || !is_dir(&source) {
        return Err(format!(
            "FileNotFoundError: Shared patterns repository directory does not exist: {}",
            path_str(&source)
        ));
    }
    let vault = match &vault_root {
        Some(v) => require_path_attr(v, "exists")?,
        None => path_from_value(&find_vault_root(None)?)?,
    };
    if !dry_run && !exists(&vault) {
        let marker = json!({"$path": vault.to_string_lossy()});
        let init_res = init_vault_rs::port::init_vault(marker, false, false, true, false);
        if init_res.is_err() {
            create_dir_all(&vault)?;
        }
    }
    let mut pulled_files: Vec<String> = Vec::new();
    let mut skipped_up_to_date: Vec<String> = Vec::new();

    for category in ["wiki/concepts", "wiki/patterns"] {
        let src_cat = source.join(category);
        if !exists(&src_cat) {
            continue;
        }
        let dest_cat = vault.join(category);
        if !dry_run {
            create_dir_all(&dest_cat)?;
        }
        for src_file in glob_md_sorted(&src_cat) {
            let name = py_name(&src_file);
            let dest_file = dest_cat.join(&name);
            let rel_path = format!("{category}/{name}");
            let mut should_copy = true;
            if exists(&dest_file) {
                let src_text = read_text_ignore(&src_file)?;
                let dst_text = read_text_ignore(&dest_file)?;
                if src_text == dst_text {
                    should_copy = false;
                } else if !overwrite {
                    let src_upd = extract_updated_date(&src_text)?;
                    let dst_upd = extract_updated_date(&dst_text)?;
                    let newer = !src_upd.is_empty() && !dst_upd.is_empty() && src_upd > dst_upd;
                    if !newer {
                        should_copy = false;
                        skipped_up_to_date.push(rel_path.clone());
                    }
                }
            }
            if should_copy {
                if !dry_run {
                    std::fs::copy(&src_file, &dest_file).map_err(|e| {
                        let err =
                            format!("OSError: [Errno {}] {}", e.raw_os_error().unwrap_or(0), e);
                        let _ = err;
                        os_err(&dest_file, &e)
                    })?;
                }
                pulled_files.push(rel_path);
            }
        }
    }

    if !pulled_files.is_empty() && !dry_run {
        for rel in &pulled_files {
            let stem = super::pyutil::py_stem(rel.rsplit('/').next().unwrap_or(rel));
            update_target_index(json!({"$path": vault.to_string_lossy()}), rel.clone(), stem)?;
        }
        append_pull_log(
            json!({"$path": vault.to_string_lossy()}),
            pulled_files.clone(),
        )?;
    }

    let mut out = Map::new();
    out.insert("success".to_string(), json!(true));
    out.insert("pulled_count".to_string(), json!(pulled_files.len()));
    out.insert("pulled_files".to_string(), json!(pulled_files));
    out.insert("skipped_count".to_string(), json!(skipped_up_to_date.len()));
    out.insert("dry_run".to_string(), json!(dry_run));
    Ok(Value::Object(out))
}

/// `update_target_index`.
pub fn update_target_index(
    repo_root: Value,
    rel_path: String,
    title: String,
) -> Result<Value, String> {
    let index_file = require_path_div(&repo_root, "index.md")?;
    if !exists(&index_file) {
        return Ok(Value::Null);
    }
    let content = read_text_strict(&index_file)?;
    let rel_no_ext = rel_path
        .strip_suffix(".md")
        .unwrap_or(&rel_path)
        .to_string();
    if content.contains(&format!("[[{title}]]"))
        || content.contains(&format!("[[{title}|"))
        || content.contains(&format!("[[{rel_no_ext}]]"))
        || content.contains(&format!("[[{rel_no_ext}|"))
        || content.contains(&format!("[[{rel_path}]]"))
        || content.contains(&format!("[[{rel_path}|"))
    {
        return Ok(Value::Null);
    }
    let mut target_section = "## 🔬 Core Concepts & Frameworks".to_string();
    if rel_path.contains("patterns") {
        target_section = "## 🛠 Invariants & Engineering Patterns".to_string();
        if !content.contains(&target_section) {
            target_section = "## 🔬 Core Concepts & Frameworks".to_string();
        }
    }
    let lines = super::pyutil::splitlines(&content);
    let mut new_lines: Vec<String> = Vec::new();
    let mut inserted = false;
    for line in lines {
        new_lines.push(line.clone());
        if !inserted && line.contains(&target_section) {
            new_lines.push(format!(
                "- [[{rel_no_ext}|{title}]]: Shared architectural pattern."
            ));
            inserted = true;
        }
    }
    if !inserted {
        new_lines.push(format!(
            "\n- [[{rel_no_ext}|{title}]]: Shared architectural pattern."
        ));
    }
    write_text(&index_file, &format!("{}\n", new_lines.join("\n")))?;
    Ok(Value::Null)
}

fn today() -> String {
    init_vault_rs::init_templates::today_iso()
}

/// `append_target_log`.
pub fn append_target_log(repo_root: Value, title: String, source: String) -> Result<Value, String> {
    let log_file = require_path_div(&repo_root, "log.md")?;
    if !exists(&log_file) {
        return Ok(Value::Null);
    }
    let entry = format!(
        "\n## [{}] share | [[{title}]] (via {source})\n- Sync operation completed.\n",
        today()
    );
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .map_err(|e| os_err(&log_file, &e))?;
    file.write_all(entry.as_bytes())
        .map_err(|e| os_err(&log_file, &e))?;
    Ok(Value::Null)
}

/// `append_pull_log`.
pub fn append_pull_log(repo_root: Value, pulled_files: Vec<String>) -> Result<Value, String> {
    let log_file = require_path_div(&repo_root, "log.md")?;
    if !exists(&log_file) || pulled_files.is_empty() {
        return Ok(Value::Null);
    }
    let bullets: Vec<String> = pulled_files
        .iter()
        .map(|rel| {
            let stem = super::pyutil::py_stem(rel.rsplit('/').next().unwrap_or(rel));
            format!("- Pulled [[{stem}]] (`{rel}`) from shared patterns repository.")
        })
        .collect();
    let entry = format!(
        "\n## [{}] pull | Synchronized {} shared pattern(s) from shared repository\n{}\n",
        today(),
        pulled_files.len(),
        bullets.join("\n")
    );
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .map_err(|e| os_err(&log_file, &e))?;
    file.write_all(entry.as_bytes())
        .map_err(|e| os_err(&log_file, &e))?;
    Ok(Value::Null)
}

const INIT_GEMINI_MD: &str = r#"# Shared Architecture & Patterns Protocol (GEMINI.md)

Welcome to the **Shared Architecture & Patterns** repository (`shared-okf-patterns`).
This repository serves as the shared, federated architectural pattern exchange for engineering teams.

---

## 🏛 Privacy & Anonymization Invariants

1. **Air-Gapped Privacy**:
   - Customer-specific dossiers, pricing, deal terms, and internal performance ratings are strictly forbidden in this repository.
   - All contributions MUST be processed and validated via `scripts/sync_patterns.py` from `knowledge-compiler`.

2. **OKF v0.2 Compliance**:
   - All patterns in `wiki/concepts/` and `wiki/patterns/` adhere to the Open Knowledge Format (OKF v0.2) frontmatter standards.
   - Run `vault-lint` before submitting Pull Requests.

3. **Reciprocal Wikilinking**:
   - Ensure all concept references use standard `[[wikilinks]]`.
"#;

const INIT_README_MD: &str = r#"# Shared Architecture & OKF Patterns (`shared-okf-patterns`)

[![OKF v0.2 Compliant](https://img.shields.io/badge/Schema-OKF%20v0.2-blue)](https://github.com/GoogleCloudPlatform/knowledge-compiler)
[![License](https://img.shields.io/badge/License-Apache%202.0-green.svg)](LICENSE)

A curated catalog of enterprise cloud architecture patterns, autonomous agent frameworks, and engineering invariants.

---

## 📚 Pattern Catalog

### 🔬 Core Concepts (`wiki/concepts/`)
- Architecture patterns for multi-agent systems, A2A communication, FinOps, security shift-left, and context engineering.

### 🛠 Invariants & Diagnostic Patterns (`wiki/patterns/`)
- Engineering invariants, process guards, and robust operational techniques discovered during real-world deployments.

---

## 🔄 How to Share and Pull Patterns

Using the `knowledge-compiler` CLI or skills:

```bash
# Audit local concepts and check readiness for sharing
sync-patterns audit

# Share a pattern to shared-okf-patterns
sync-patterns share "wiki/concepts/A2A Protocol & Agent Interoperability.md"

# Pull latest shared patterns into your personal vault
sync-patterns pull
```
"#;

const INIT_INDEX_MD: &str = r#"---
okf_version: "0.3"
title: "Shared Patterns Index"
description: "Curated, de-identified architectural patterns and engineering invariants."
---

# 📚 Master Pattern Index

Curated architectural patterns and engineering invariants.

---

## 🔬 Core Concepts & Frameworks
- Catalog will be populated as patterns are contributed.

---

## 🛠 Invariants & Engineering Patterns
- Catalog will be populated as patterns are contributed.
"#;

const INIT_WORKFLOW_YML: &str = r#"name: OKF Vault Lint

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: '3.11'
      - name: Install dependencies
        run: |
          pip install pyyaml
      - name: Run Vault Linter
        run: |
          python3 -c "
import sys
from pathlib import Path
# Basic link and frontmatter validation
errors = 0
for f in Path('wiki').rglob('*.md'):
    content = f.read_text(encoding='utf-8')
    if not content.startswith('---'):
        print(f'Missing frontmatter: {f}')
        errors += 1
if errors > 0:
    sys.exit(1)
print('All patterns validated successfully!')
"
"#;

/// `init_patterns_repo`.
pub fn init_patterns_repo(target_dir: Value, init_git: bool) -> Result<Value, String> {
    let target = py_resolve(&require_path_attr(&target_dir, "resolve")?);
    create_dir_all(&target)?;
    create_dir_all(&target.join("wiki").join("concepts"))?;
    create_dir_all(&target.join("wiki").join("patterns"))?;
    create_dir_all(&target.join(".github").join("workflows"))?;

    write_text(&target.join("GEMINI.md"), INIT_GEMINI_MD)?;
    write_text(&target.join("README.md"), INIT_README_MD)?;
    let today_val = today();
    write_text(&target.join("index.md"), INIT_INDEX_MD)?;
    let log_content = format!(
        "# Operations Log\n\nChronological audit ledger of pattern contributions and updates.\n\n## {today_val}\n- **init** | Repository Initialized: Initialized OKF v0.3 shared-okf-patterns repository.\n"
    );
    write_text(&target.join("log.md"), &log_content)?;
    write_text(
        &target.join(".github").join("workflows").join("lint.yml"),
        INIT_WORKFLOW_YML,
    )?;
    write_text(
        &target.join(".gitignore"),
        ".DS_Store\n*.swp\n__pycache__/\n.obsidian/\n",
    )?;

    if init_git {
        let cwd = target.to_string_lossy().to_string();
        let run_one = |args: &[&str]| -> Result<(), String> {
            let argv: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
            let out = run_cmd(&argv, Some(Path::new(&cwd)), None, None)?;
            if out.returncode != 0 {
                return Err(out.err_or_out());
            }
            Ok(())
        };
        let outcome = (|| -> Result<(), String> {
            run_one(&["git", "init"])?;
            run_one(&["git", "add", "-A"])?;
            run_one(&[
                "git",
                "commit",
                "-m",
                "chore: initialize shared-okf-patterns repository with OKF v0.2",
            ])?;
            Ok(())
        })();
        let _ = outcome;
    }
    Ok(Value::Null)
}
