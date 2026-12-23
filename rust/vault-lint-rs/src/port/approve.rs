//! Human verification stamping for `scripts/vault_lint.py`.

use serde_json::{Value, json};

use super::lint::{RESERVED_BUNDLE_FILENAMES, exc_bare, has_symlink_component, simple_error};
use super::util::*;
use kc_vault_shared::pystr::py_repr_str;

fn sanitize_human_actor(raw_actor: &Option<String>) -> (Option<String>, Option<String>) {
    match raw_actor {
        None => {
            let mut candidate = String::new();
            for key in ["USER", "LOGNAME", "USERNAME"] {
                if let Ok(val) = std::env::var(key) {
                    let v = strip(&val);
                    if !v.is_empty() {
                        candidate = v;
                        break;
                    }
                }
            }
            if candidate.is_empty() {
                for key in ["LOGNAME", "USER", "LNAME", "USERNAME"] {
                    if let Ok(val) = std::env::var(key) {
                        let v = strip(&val);
                        if !v.is_empty() {
                            candidate = v;
                            break;
                        }
                    }
                }
            }
            let candidate = candidate.split('@').next().unwrap_or("").to_string();
            let candidate = strip(&candidate);
            let sanitized = rx("[^A-Za-z0-9._-]+")
                .ok()
                .map(|r| r.replace_all(&candidate, "-").to_string())
                .unwrap_or(candidate.clone());
            let sanitized = sanitized.trim_matches(['.', '-']).to_string();
            let id = if sanitized.is_empty() {
                "reviewer".to_string()
            } else {
                sanitized
            };
            (Some(format!("human:{id}")), None)
        }
        Some(raw) => {
            let cleaned = strip(raw).trim_matches(['"', '\'']).to_string();
            if cleaned.is_empty() {
                return (None, Some("Actor identifier cannot be empty".to_string()));
            }

            let actor_id = if cleaned.contains(':') {
                let (prefix, rest) = cleaned.split_once(':').unwrap_or((&cleaned, ""));
                if prefix != "human" {
                    return (
                        None,
                        Some(format!(
                            "--approve-human requires a 'human:<id>' actor, got {}",
                            py_repr_str(raw)
                        )),
                    );
                }
                strip(rest)
            } else {
                cleaned.clone()
            };
            let valid = !actor_id.is_empty()
                && rx("^[A-Za-z0-9._@+-]+$")
                    .map(|r| r.is_match(&actor_id).unwrap_or(false))
                    .unwrap_or(false)
                && actor_id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._@+-".contains(c));
            if !valid {
                return (
                    None,
                    Some(format!(
                        "Invalid human actor identifier: {}",
                        py_repr_str(raw)
                    )),
                );
            }
            (Some(format!("human:{actor_id}")), None)
        }
    }
}

pub fn approve_human_note(
    vault_root: Value,
    note_path: Value,
    actor: Option<String>,
    at_iso: Option<String>,
) -> Value {
    let raw_vault = match py_path(&vault_root) {
        Ok(p) => p,
        Err(e) => return simple_error(&e),
    };
    if !path_exists(&raw_vault) || !path_is_dir(&raw_vault) {
        return simple_error(&format!(
            "Vault directory not found: {}",
            path_str(&raw_vault)
        ));
    }
    let v_root = resolve(&raw_vault);
    let wiki_dir = join_path(&v_root, "wiki");
    if path_is_symlink(&wiki_dir) || !path_is_dir(&wiki_dir) {
        return simple_error(&format!(
            "Vault wiki directory not found at {}",
            path_str(&wiki_dir)
        ));
    }
    let wiki_root = resolve(&wiki_dir);
    let note_arg_str = value_str(&note_path);

    let (clean_actor_opt, actor_err) = sanitize_human_actor(&actor);
    if let Some(err) = actor_err {
        return simple_error(&err);
    }
    let Some(clean_actor) = clean_actor_opt else {
        return simple_error("Invalid human actor");
    };

    let raw_note = match py_path(&note_path) {
        Ok(p) => p,
        Err(e) => return simple_error(&e),
    };
    let candidate: std::path::PathBuf;
    if raw_note.to_string_lossy().starts_with('/') {
        if path_is_symlink(&raw_note) {
            return simple_error(&format!("Refusing symlink target: {}", path_str(&raw_note)));
        }
        candidate = std::path::PathBuf::from(normpath(&path_str(&raw_note)));
    } else {
        let cand_in_vault =
            std::path::PathBuf::from(normpath(&path_str(&join_pathbuf(&v_root, &raw_note))));
        let cand_in_cwd =
            std::path::PathBuf::from(normpath(&path_str(&join_pathbuf(&cwd(), &raw_note))));
        if !path_exists(&cand_in_vault)
            && !path_is_symlink(&cand_in_vault)
            && (path_exists(&cand_in_cwd) || path_is_symlink(&cand_in_cwd))
        {
            candidate = cand_in_cwd;
        } else {
            candidate = cand_in_vault;
        }
    }

    if has_symlink_component(&candidate, &v_root) {
        return simple_error(&format!(
            "Target must reside inside {} without symlinks: {note_arg_str}",
            path_str(&wiki_root)
        ));
    }
    let resolved = resolve(&candidate);
    if relative_to(&resolved, &wiki_root).is_none() {
        return simple_error(&format!(
            "Target must resolve strictly inside wiki/: {note_arg_str}"
        ));
    }
    if resolved == wiki_root {
        return simple_error("Target must be a markdown note file inside wiki/");
    }
    let rel_to_vault = relative_to(&resolved, &v_root).unwrap_or_default();
    if rel_to_vault.split('/').any(is_ignored_dir) {
        return simple_error(&format!(
            "Target sits inside an ignored directory: {note_arg_str}"
        ));
    }
    if path_suffix_lower(&resolved) != ".md" {
        return simple_error(&format!(
            "Target must be a .md note inside wiki/: {note_arg_str}"
        ));
    }
    let resolved_name = path_name(&resolved);
    if RESERVED_BUNDLE_FILENAMES.contains(&resolved_name.to_lowercase().as_str()) {
        return simple_error(&format!(
            "Reserved filename cannot be approved as a concept: {resolved_name}"
        ));
    }
    if !path_is_file(&resolved) {
        return simple_error(&format!(
            "Target wiki note not found: {}",
            path_str(&resolved)
        ));
    }
    let (orig_text, valid_utf8) = match read_text_preserve_eol(&resolved) {
        Ok(v) => v,
        Err(e) => return simple_error(&exc_bare(&e)),
    };
    if !valid_utf8 {
        return simple_error(&format!(
            "Target wiki note is not valid UTF-8: {resolved_name}"
        ));
    }
    let updated_text = match okf_rs::port::stamp_human_verification(
        orig_text.clone(),
        clean_actor.clone(),
        at_iso,
        true,
    ) {
        Ok(t) => t,
        Err(e) => {
            return simple_error(&format!(
                "Failed to stamp verification on {resolved_name}: {}",
                exc_bare(&e)
            ));
        }
    };
    let rel_posix = relative_to(&resolved, &v_root).unwrap_or_default();
    if updated_text != orig_text {
        let _ = atomic_write_text(&resolved, &updated_text);
    }
    let doc = okf_rs::port::parse_okf_document(updated_text, false, true)
        .unwrap_or(json!({"frontmatter": {}}));
    let fm = doc.get("frontmatter").cloned().unwrap_or(json!({}));
    let trust_tier =
        okf_rs::port::derive_trust_tier(fm.clone()).unwrap_or_else(|_| "unverified".to_string());
    let verified_val = as_dict(&fm)
        .map(|m| m.get("verified").cloned().unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    let verified = okf_rs::port::normalize_verified_list(verified_val).unwrap_or_default();
    json!({
        "success": true,
        "vault_path": path_str(&v_root),
        "file": rel_posix,
        "actor": clean_actor,
        "trust_tier": trust_tier,
        "verified": verified,
    })
}
