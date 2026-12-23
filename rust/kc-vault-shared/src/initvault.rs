// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! The `init_vault` subset `scripts/hooks/session_sync.py` calls
//! (`init_vault(vault_path, quiet=True, init_git=False)`), ported from
//! `scripts/init_vault.py:502` so the auto-init branch behaves like the
//! original until `scripts/init_vault.py` is a unit of its own.

use std::path::Path;

use serde_json::{Value, json};

use crate::init_templates::{DIRECTORIES, templates, today_iso};
use crate::pypath::py_resolve;

fn os_error(errno: i32, text: &str, path: &Path) -> String {
    format!("[Errno {errno}] {text}: '{}'", path.to_string_lossy())
}

/// `init_vault(target_path, force=False, as_json=False, quiet=False, init_git=False)`.
pub fn init_vault(target_path: &Path, force: bool, init_git: bool) -> Value {
    let resolved = py_resolve(target_path);
    let mut directories_created: Vec<String> = Vec::new();
    let mut files_created: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut success = true;

    let mut run = || -> Result<(), String> {
        for rel in DIRECTORIES {
            let dir = resolved.join(rel);
            if !dir.exists() {
                std::fs::create_dir_all(&dir).map_err(|e| {
                    os_error(
                        e.raw_os_error().unwrap_or(0),
                        "cannot create directory",
                        &dir,
                    )
                })?;
                directories_created.push(rel.to_string());
            }
        }
        let today = today_iso();
        for (rel, content) in templates(&today) {
            let file_path = resolved.join(rel);
            if !file_path.exists() || force {
                if let Some(parent) = file_path.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| {
                        os_error(
                            e.raw_os_error().unwrap_or(0),
                            "cannot create directory",
                            parent,
                        )
                    })?;
                }
                std::fs::write(&file_path, content).map_err(|e| {
                    os_error(
                        e.raw_os_error().unwrap_or(0),
                        "cannot write file",
                        &file_path,
                    )
                })?;
                files_created.push(rel.to_string());
            }
        }
        if init_git && !resolved.join(".git").exists() {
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
    json!({
        "target_path": resolved.to_string_lossy(),
        "directories_created": directories_created,
        "files_created": files_created,
        "errors": errors,
        "success": success,
    })
}
