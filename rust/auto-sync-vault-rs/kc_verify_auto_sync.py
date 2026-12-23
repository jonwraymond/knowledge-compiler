# Copyright 2026 Google LLC
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

"""Value-level parity checks for auto-sync-vault-rs.

    python3 rust/auto-sync-vault-rs/kc_verify_auto_sync.py

The recorded corpus can only pass decoded JSON arguments: the source calls
`.exists()` / `/` on its `Path` parameters, so a string argument raises
`AttributeError` / `TypeError` there and the real git and filesystem work is
never recorded. This script runs the Python original and the built Rust module
each in a fresh subprocess with identical throwaway HOME / TMPDIR / git
fixtures and compares their outputs exactly: path strings, error messages,
status dicts, commits, merged file contents, and lock/debounce effects.

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import fcntl
import hashlib
import importlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
ORIGINAL = REPO / "scripts" / "hooks" / "auto_sync_vault.py"
RUST_PKG = REPO / "rust" / "auto-sync-vault-rs" / "python"


def git(cwd: Path, *args: str, check: bool = False) -> subprocess.CompletedProcess[str]:
    proc = subprocess.run(
        ["git", *args],
        cwd=str(cwd),
        capture_output=True,
        text=True,
        env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
        check=False,
    )
    if check and proc.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed: {proc.stderr}")
    return proc


def init_repo(path: Path, files: dict[str, str] | None = None, branch: str = "main") -> Path:
    path.mkdir(parents=True, exist_ok=True)
    git(path, "init", "-q", "-b", branch, check=True)
    git(path, "config", "user.email", "verify@example.com", check=True)
    git(path, "config", "user.name", "Verify", check=True)
    git(path, "config", "commit.gpgsign", "false", check=True)
    for rel, text in (files or {"index.md": "# Index\n\n## Notes\n- [[note]]\n", "log.md": "## 2026-01-02\n- initial\n", "note.md": "line one\nline two\nline three\n"}).items():
        target = path / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    git(path, "add", "-A", check=True)
    git(path, "commit", "-q", "-m", "initial", check=True)
    return path


def add_origin(repo: Path, name: str) -> Path:
    bare = repo.parent / f"{name}-origin.git"
    bare.mkdir(parents=True, exist_ok=True)
    git(bare, "init", "-q", "--bare", "-b", "main", check=True)
    git(repo, "remote", "add", "origin", str(bare), check=True)
    git(repo, "push", "-q", "-u", "origin", "main", check=True)
    return bare


def other_clone(repo: Path, other: Path) -> Path:
    bare = repo.parent / f"{repo.name}-origin.git"
    git(repo.parent, "clone", "-q", str(bare), str(other), check=True)
    git(other, "config", "user.email", "other@example.com", check=True)
    git(other, "config", "user.name", "Other", check=True)
    git(other, "config", "commit.gpgsign", "false", check=True)
    return other


def commit_file(repo: Path, rel: str, text: str, message: str) -> None:
    target = repo / rel
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="utf-8")
    git(repo, "add", "-A", check=True)
    git(repo, "commit", "-q", "-m", message, check=True)


def repo_state(repo: Path) -> dict[str, object]:
    """Post-condition observations shared by both sides."""
    branch = git(repo, "symbolic-ref", "--short", "HEAD").stdout.strip()
    status = git(repo, "status", "--porcelain").stdout
    log = git(repo, "log", "-3", "--format=%s").stdout.splitlines()
    files: dict[str, str] = {}
    for rel in ("log.md", "index.md", "note.md", "note-a.md", "note-b.md", "data.txt", "wiki/a.md"):
        p = repo / rel
        if p.exists():
            files[rel] = p.read_text(encoding="utf-8")
    return {
        "branch": branch,
        "status": status.splitlines(),
        "log": log,
        "rebase_merge": (repo / ".git" / "rebase-merge").exists(),
        "rebase_apply": (repo / ".git" / "rebase-apply").exists(),
        "merge_head": (repo / ".git" / "MERGE_HEAD").exists(),
        "files": files,
        "unmerged": git(repo, "diff", "--name-only", "--diff-filter=U").stdout.splitlines(),
    }


def origin_state(repo: Path) -> dict[str, object]:
    bare = repo.parent / f"{repo.name}-origin.git"
    if not bare.exists():
        return {}
    show = git(bare, "show", "refs/heads/main:note.md")
    return {
        "note": show.stdout if show.returncode == 0 else None,
        "log": git(bare, "show", "refs/heads/main:log.md").stdout,
        "tip": git(bare, "log", "-1", "--format=%s", "refs/heads/main").stdout.strip(),
    }


def call(fn, *args, **kwargs):
    try:
        return {"ok": fn(*args, **kwargs)}
    except (KeyboardInterrupt, SystemExit):
        raise
    except BaseException as exc:  # noqa: BLE001 - the error text is the evidence
        return {"error": f"{type(exc).__name__}: {exc}"}


def completed(proc) -> dict[str, object]:
    return {
        "args": proc.args,
        "returncode": proc.returncode,
        "stdout": proc.stdout,
        "stderr": proc.stderr,
    }


def norm(value, root: Path, home: Path):
    if isinstance(value, Path):
        return norm(str(value), root, home)
    if isinstance(value, dict):
        return {k: norm(v, root, home) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [norm(v, root, home) for v in value]
    if isinstance(value, str):
        value = value.replace(str(home), "$HOME").replace(str(root), "$ROOT")
        value = value.replace(str(REPO), "$REPO")
        return value
    return value


def plugin_data_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    keys = ("PLUGIN_DATA", "ANTIGRAVITY_EXECUTABLE_DATA_DIR", "KC_DATA_DIR", "XDG_STATE_HOME")
    saved = {k: os.environ.get(k) for k in keys}
    configs: list[tuple[str, dict[str, str]]] = [
        ("default", {}),
        ("plugin_data_abs", {"PLUGIN_DATA": "/abs/plugin-data"}),
        ("plugin_data_tilde", {"PLUGIN_DATA": "  ~/pd ~ space  "}),
        ("plugin_data_relative", {"PLUGIN_DATA": "rel/pd"}),
        ("plugin_data_blank_falls_to_kc", {"PLUGIN_DATA": "   ", "ANTIGRAVITY_EXECUTABLE_DATA_DIR": " ", "KC_DATA_DIR": "/abs/kc"}),
        ("alt_data_dir", {"ANTIGRAVITY_EXECUTABLE_DATA_DIR": "~/alt data"}),
        ("xdg", {"XDG_STATE_HOME": "/abs/xdg"}),
        ("xdg_trim", {"XDG_STATE_HOME": "  ~/xdg  "}),
        ("xdg_blank_default", {"XDG_STATE_HOME": "   "}),
    ]
    for name, cfg in configs:
        for k in keys:
            os.environ.pop(k, None)
        os.environ.update(cfg)
        R[name] = call(mod.get_plugin_data_dir)
    for k, v in saved.items():
        if v is None:
            os.environ.pop(k, None)
        else:
            os.environ[k] = v
    return R


def default_vault_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    keys = ("KC_VAULT_PATH", "OBSIDIAN_VAULT_PATH")
    saved = {k: os.environ.get(k) for k in keys}

    def reset():
        for k in keys:
            os.environ.pop(k, None)

    reset()
    R["missing"] = call(mod.get_default_vault_path)
    (home / "ObsidianVault").mkdir(parents=True, exist_ok=True)
    R["obsidian_exists"] = call(mod.get_default_vault_path)
    (home / "knowledge-vault").mkdir(parents=True, exist_ok=True)
    R["knowledge_exists"] = call(mod.get_default_vault_path)
    reset()
    os.environ["OBSIDIAN_VAULT_PATH"] = "~/obs-env"
    R["obsidian_env"] = call(mod.get_default_vault_path)
    os.environ["KC_VAULT_PATH"] = " /abs/kc vault "
    R["kc_wins"] = call(mod.get_default_vault_path)
    os.environ["KC_VAULT_PATH"] = ""
    os.environ["OBSIDIAN_VAULT_PATH"] = " "
    R["blank_obsidian_env"] = call(mod.get_default_vault_path)
    os.environ["KC_VAULT_PATH"] = ""
    os.environ["OBSIDIAN_VAULT_PATH"] = ""
    R["empty_envs"] = call(mod.get_default_vault_path)
    for k, v in saved.items():
        if v is None:
            os.environ.pop(k, None)
        else:
            os.environ[k] = v
    return R


def detect_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    payloads = {
        "none": None,
        "empty": {},
        "first_party": {"transcriptPath": "/x/.gemini/antigravity/chat.json"},
        "bridge": {"transcriptPath": "/x/.gemini/llmext_bridge/chat.json"},
        "upper": {"transcriptPath": "/x/.gemini/ANTIGRAVITY/chat.json"},
        "plain": {"transcriptPath": "/tmp/chat.json"},
        "empty_path": {"transcriptPath": ""},
        "int_path": {"transcriptPath": 5},
        "list_path": {"transcriptPath": ["a"]},
        "false_payload": False,
        "zero_payload": 0,
        "blank_payload": "",
        "empty_list": [],
        "list_payload": ["x"],
        "str_payload": "not a payload",
        "int_payload": 7,
        "true_payload": True,
    }
    for name, payload in payloads.items():
        if payload is None:
            R[name] = call(mod.detect_harness)
        else:
            R[name] = call(mod.detect_harness, payload)
    saved = os.environ.pop("ANTIGRAVITY_VERIFY_FLAG", None)
    os.environ["ANTIGRAVITY_VERIFY_FLAG"] = "1"
    R["env_flag"] = call(mod.detect_harness, {"transcriptPath": "/tmp/chat.json"})
    if saved is None:
        os.environ.pop("ANTIGRAVITY_VERIFY_FLAG", None)
    else:
        os.environ["ANTIGRAVITY_VERIFY_FLAG"] = saved
    return R


def run_cmd_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}

    def one(name: str, fn, *args, **kwargs):
        value = call(fn, *args, **kwargs)
        if "ok" in value:
            value = {"ok": completed(value["ok"])}
        R[name] = value

    saved_git_prompt = os.environ.pop("GIT_TERMINAL_PROMPT", None)
    one("true", mod.run_cmd, ["true"], "/")
    one("printf", mod.run_cmd, ["printf", "hello"], "/")
    one("default_timeout", mod.run_cmd, ["true"], "/", 15)
    one("abs_program", mod.run_cmd, ["/bin/true"], "/")
    one("nonzero", mod.run_cmd, ["sh", "-c", "echo out; echo err >&2; exit 3"], "/")
    one("invalid_utf8", mod.run_cmd, ["sh", "-c", "printf '\\377'"], "/")
    one("git_prompt_default", mod.run_cmd, ["sh", "-c", "printf %s \"$GIT_TERMINAL_PROMPT\""], "/")
    os.environ["GIT_TERMINAL_PROMPT"] = "1"
    one("git_prompt_preset", mod.run_cmd, ["sh", "-c", "printf %s \"$GIT_TERMINAL_PROMPT\""], "/")
    if saved_git_prompt is None:
        os.environ.pop("GIT_TERMINAL_PROMPT", None)
    else:
        os.environ["GIT_TERMINAL_PROMPT"] = saved_git_prompt
    one("extra_env", mod.run_cmd, ["sh", "-c", "printf %s \"$EXTRA_X\""], "/", 15, {"EXTRA_X": "y"})
    one("extra_env_blank", mod.run_cmd, ["true"], "/", 15, {})
    one("cwd_relative", mod.run_cmd, ["pwd"], str(root))
    one("cwd_missing", mod.run_cmd, ["true"], str(root / "no-such-dir"))
    one("cwd_file", mod.run_cmd, ["true"], str(root / "plain.txt"))
    one("cwd_empty", mod.run_cmd, ["true"], "")
    one("cwd_none", mod.run_cmd, ["true"], None)
    one("cwd_dict", mod.run_cmd, ["true"], {"a": "b"})
    one("cwd_list", mod.run_cmd, ["true"], ["x"])
    one("cwd_bool", mod.run_cmd, ["true"], True)
    one("cwd_int", mod.run_cmd, ["true"], 5)
    one("program_missing", mod.run_cmd, ["no-such-program-xyz"], "/")
    one("program_path_missing", mod.run_cmd, ["/no/such/program"], "/")
    one("program_empty", mod.run_cmd, [""], "/")
    one("program_nonexec", mod.run_cmd, ["/etc/hostname"], "/")
    one("program_dir", mod.run_cmd, ["/etc"], "/")
    one("args_empty", mod.run_cmd, [], "/")
    one("args_empty_bad_cwd", mod.run_cmd, [], str(root / "no-such-dir"))
    one("timeout", mod.run_cmd, ["sleep", "3"], "/", 1)
    one("timeout_zero", mod.run_cmd, ["true"], "/", 0)
    one("timeout_negative", mod.run_cmd, ["true"], "/", -1)
    one("env_int", mod.run_cmd, ["true"], "/", 15, {"A": 5})
    return R


def git_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    base = root / "repos"
    base.mkdir(parents=True, exist_ok=True)

    plain = init_repo(base / "plain")
    R["remote_absent"] = call(mod.has_origin_remote, plain)
    R["branch_main"] = call(mod.get_active_branch, plain)
    git(plain, "checkout", "-q", "-b", "feature/x", check=True)
    R["branch_feature"] = call(mod.get_active_branch, plain)
    git(plain, "checkout", "-q", "--detach", check=True)
    R["branch_detached"] = call(mod.get_active_branch, plain)
    R["not_a_repo"] = {
        "remote": call(mod.has_origin_remote, base),
        "branch": call(mod.get_active_branch, base),
        "rebase": call(mod.is_rebase_in_progress, base),
        "ops": call(mod.has_in_progress_git_operation, base),
    }
    R["missing_repo"] = {
        "remote": call(mod.has_origin_remote, base / "nope"),
        "branch": call(mod.get_active_branch, base / "nope"),
    }

    with_origin = init_repo(base / "origin")
    add_origin(with_origin, "origin")
    R["remote_present"] = call(mod.has_origin_remote, with_origin)

    # Operation state markers.
    state = init_repo(base / "states")
    R["state_clean"] = {
        "rebase": call(mod.is_rebase_in_progress, state),
        "ops": call(mod.has_in_progress_git_operation, state),
    }
    (state / ".git" / "rebase-apply").mkdir()
    R["state_rebase_apply"] = {
        "rebase": call(mod.is_rebase_in_progress, state),
        "ops": call(mod.has_in_progress_git_operation, state),
    }
    (state / ".git" / "rebase-apply").rmdir()
    (state / ".git" / "rebase-merge").mkdir()
    R["state_rebase_merge"] = {
        "rebase": call(mod.is_rebase_in_progress, state),
        "ops": call(mod.has_in_progress_git_operation, state),
    }
    (state / ".git" / "rebase-merge").rmdir()
    for name, target, kind in (
        ("merge", state / ".git" / "MERGE_HEAD", "file"),
        ("cherry_pick", state / ".git" / "CHERRY_PICK_HEAD", "file"),
        ("revert", state / ".git" / "REVERT_HEAD", "file"),
        ("sequencer", state / ".git" / "sequencer", "dir"),
        ("bisect", state / ".git" / "BISECT_LOG", "file"),
    ):
        if kind == "file":
            target.write_text("x\n", encoding="utf-8")
        else:
            target.mkdir()
        R[f"state_{name}"] = call(mod.has_in_progress_git_operation, state)
        if kind == "file":
            target.unlink()
        else:
            target.rmdir()

    # Conflict resolution: log.md, index.md, note.md, data.txt.
    def conflict_repo(name: str, edit_a: dict[str, str], edit_b: dict[str, str]) -> Path:
        repo = init_repo(
            base / name,
            {
                "index.md": "# Index\n\n## Notes\n- [[note]]\n",
                "log.md": "## 2026-01-02\n- base entry\n",
                "note.md": "line one\nline two\nline three\n",
                "data.txt": "base\n",
            },
        )
        git(repo, "checkout", "-q", "-b", "other", check=True)
        for rel, text in edit_a.items():
            (repo / rel).write_text(text, encoding="utf-8")
        git(repo, "add", "-A", check=True)
        git(repo, "commit", "-q", "-m", "other edit", check=True)
        git(repo, "checkout", "-q", "main", check=True)
        for rel, text in edit_b.items():
            (repo / rel).write_text(text, encoding="utf-8")
        git(repo, "add", "-A", check=True)
        git(repo, "commit", "-q", "-m", "main edit", check=True)
        git(repo, "merge", "other", check=False)
        return repo

    log_repo = conflict_repo(
        "conflict-log",
        {"log.md": "## 2026-01-02\n- base entry\n\n## 2026-01-04\n- remote day\n- remote two\n"},
        {"log.md": "## 2026-01-02\n- base entry\n\n## 2026-01-03\n- local day\n"},
    )
    R["conflict_log"] = {
        "ops": call(mod.has_in_progress_git_operation, log_repo),
        "resolve": call(mod.resolve_unmerged_index_files, log_repo),
        "state": repo_state(log_repo),
    }

    log_same_repo = conflict_repo(
        "conflict-log-same-day",
        {"log.md": "## 2026-01-02\n- base entry\n- remote bullet\n"},
        {"log.md": "## 2026-01-02\n- base entry\n- local bullet\n"},
    )
    R["conflict_log_same_day"] = {
        "resolve": call(mod.resolve_unmerged_index_files, log_same_repo),
        "state": repo_state(log_same_repo),
    }

    index_repo = conflict_repo(
        "conflict-index",
        {"index.md": "# Index\n\n## Notes\n- [[note]]\n- [[other]]\n"},
        {"index.md": "# Index\n\n## Notes\n- [[note]]\n- [[mine]]\n"},
    )
    R["conflict_index"] = {
        "resolve": call(mod.resolve_unmerged_index_files, index_repo),
        "state": repo_state(index_repo),
    }

    note_repo = conflict_repo(
        "conflict-note",
        {"note.md": "line one\nline two\nline three\nremote tail\n"},
        {"note.md": "local head\nline one\nline two\nline three\n"},
    )
    R["conflict_note_clean"] = {
        "resolve": call(mod.resolve_unmerged_index_files, note_repo),
        "state": repo_state(note_repo),
    }

    note_bad = conflict_repo(
        "conflict-note-same-line",
        {"note.md": "line one\nremote two\nline three\n"},
        {"note.md": "line one\nlocal two\nline three\n"},
    )
    R["conflict_note_conflict"] = {
        "resolve": call(mod.resolve_unmerged_index_files, note_bad),
        "state": repo_state(note_bad),
    }

    data_bad = conflict_repo(
        "conflict-data",
        {"data.txt": "remote\n"},
        {"data.txt": "local\n"},
    )
    R["conflict_non_markdown"] = {
        "resolve": call(mod.resolve_unmerged_index_files, data_bad),
        "state": repo_state(data_bad),
    }
    return R


def rebase_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    base = root / "rebases"
    base.mkdir(parents=True, exist_ok=True)

    fresh = init_repo(base / "fresh")
    add_origin(fresh, "fresh")
    R["up_to_date"] = {
        "result": call(mod.rebase_onto_origin, fresh, "main"),
        "state": repo_state(fresh),
    }

    clean = init_repo(
        base / "clean",
        {
            "index.md": "# Index\n",
            "log.md": "## 2026-01-02\n- base\n",
            "note-a.md": "a one\na two\n",
            "note-b.md": "b one\nb two\n",
        },
    )
    add_origin(clean, "clean")
    other = other_clone(clean, base / "clean-other")
    commit_file(other, "note-a.md", "a one\na remote\n", "remote edit")
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(clean, "note-b.md", "b one\nb local\n", "local edit")
    git(clean, "fetch", "-q", "origin", "main", check=True)
    R["clean_three_way"] = {
        "result": call(mod.rebase_onto_origin, clean, "main"),
        "state": repo_state(clean),
    }

    logc = init_repo(
        base / "logconflict",
        {
            "index.md": "# Index\n",
            "log.md": "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- base\n",
        },
    )
    add_origin(logc, "logconflict")
    other = other_clone(logc, base / "logconflict-other")
    commit_file(
        other,
        "log.md",
        "---\nupdated: 2026-01-04\n---\n\n## 2026-01-02\n- base\n\n## 2026-01-04\n- remote day\n",
        "remote log",
    )
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(
        logc,
        "log.md",
        "---\nupdated: 2026-01-03\n---\n\n## 2026-01-02\n- base\n\n## 2026-01-03\n- local day\n",
        "local log",
    )
    git(logc, "fetch", "-q", "origin", "main", check=True)
    R["log_union"] = {
        "result": call(mod.rebase_onto_origin, logc, "main"),
        "state": repo_state(logc),
    }

    bad = init_repo(
        base / "conflict",
        {
            "index.md": "# Index\n",
            "log.md": "## 2026-01-02\n- base\n",
            "note.md": "line one\nline two\nline three\n",
        },
    )
    add_origin(bad, "conflict")
    other = other_clone(bad, base / "conflict-other")
    commit_file(other, "note.md", "line one\nremote two\nline three\n", "remote same line")
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(bad, "note.md", "line one\nlocal two\nline three\n", "local same line")
    git(bad, "fetch", "-q", "origin", "main", check=True)
    R["same_line_conflict"] = {
        "result": call(mod.rebase_onto_origin, bad, "main"),
        "state": repo_state(bad),
    }
    return R


def sync_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    base = root / "syncs"
    base.mkdir(parents=True, exist_ok=True)

    plain_dir = base / "notrepo"
    plain_dir.mkdir(parents=True, exist_ok=True)
    R["not_a_repo"] = {
        "result": call(mod.sync_vault, plain_dir, "conv-1234", "Antigravity", 0.0),
        "state": {},
    }
    R["missing"] = {
        "result": call(mod.sync_vault, base / "absent", "conv-1234", "Antigravity", 0.0),
        "state": {},
    }

    clean = init_repo(base / "clean")
    add_origin(clean, "clean")
    R["clean"] = {
        "result": call(mod.sync_vault, clean, "conv-1234", "Antigravity", 0.0),
        "state": repo_state(clean),
        "origin": origin_state(clean),
    }

    local_only = init_repo(base / "local")
    commit_file(local_only, "wiki/a.md", "# A\n", "seed")
    (local_only / "wiki" / "a.md").write_text("# A\n\nupdated\n", encoding="utf-8")
    R["dirty_local_only"] = {
        "result": call(mod.sync_vault, local_only, "abcd1234-efgh", "Codex", 0.0),
        "state": repo_state(local_only),
    }

    (local_only / "wiki" / "a.md").write_text("# A\n\nupdated again\n", encoding="utf-8")
    R["dirty_local_short_id"] = {
        "result": call(mod.sync_vault, local_only, "", "Antigravity", 0.0),
        "state": repo_state(local_only),
    }

    pushed = init_repo(base / "pushed")
    add_origin(pushed, "pushed")
    commit_file(pushed, "wiki/a.md", "# A\n", "seed")
    (pushed / "wiki" / "a.md").write_text("# A\n\nupdated\n", encoding="utf-8")
    R["dirty_pushed"] = {
        "result": call(mod.sync_vault, pushed, "conv12345678", "Antigravity", 0.0),
        "state": repo_state(pushed),
        "origin": origin_state(pushed),
    }

    nopush = init_repo(base / "nopush")
    add_origin(nopush, "nopush")
    commit_file(nopush, "wiki/a.md", "# A\n", "seed")
    (nopush / "wiki" / "a.md").write_text("# A\n\nupdated\n", encoding="utf-8")
    saved_push = os.environ.pop("KC_AUTO_PUSH", None)
    os.environ["KC_AUTO_PUSH"] = "0"
    R["auto_push_disabled"] = {
        "result": call(mod.sync_vault, nopush, "conv", "Antigravity", 0.0),
        "state": repo_state(nopush),
        "origin": origin_state(nopush),
    }
    if saved_push is None:
        os.environ.pop("KC_AUTO_PUSH", None)
    else:
        os.environ["KC_AUTO_PUSH"] = saved_push

    debounced = init_repo(base / "debounced")
    add_origin(debounced, "debounced")
    commit_file(debounced, "wiki/a.md", "# A\n", "seed")
    (debounced / "wiki" / "a.md").write_text("# A\n\nupdated\n", encoding="utf-8")
    first = call(mod.sync_vault, debounced, "conv", "Antigravity", 60.0)
    second = call(mod.sync_vault, debounced, "conv", "Antigravity", 60.0)
    R["debounced"] = {"result": [first, second], "state": repo_state(debounced)}

    locked = init_repo(base / "locked")
    add_origin(locked, "locked")
    commit_file(locked, "wiki/a.md", "# A\n", "seed")
    data_dir = home / ".local" / "share" / "knowledge-compiler"
    lock_dir = data_dir / "locks"
    lock_dir.mkdir(parents=True, exist_ok=True)
    sha16 = hashlib.sha256(str(locked.resolve()).encode("utf-8")).hexdigest()[:16]
    lock_file = open(lock_dir / f"vault-{sha16}.lock", "w")  # noqa: SIM115 - held for the call
    fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
    R["locked"] = {
        "result": call(mod.sync_vault, locked, "conv", "Antigravity", 0.0),
        "state": {},
    }
    fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)
    lock_file.close()

    for name, marker in (("merge", "MERGE_HEAD"), ("cherry_pick", "CHERRY_PICK_HEAD"), ("revert", "REVERT_HEAD")):
        repo = init_repo(base / f"op-{name}")
        (repo / ".git" / marker).write_text("x\n", encoding="utf-8")
        R[f"op_{name}"] = {
            "result": call(mod.sync_vault, repo, "conv", "Antigravity", 0.0),
            "state": {},
        }
    op_rebase = init_repo(base / "op-rebase")
    (op_rebase / ".git" / "rebase-merge").mkdir()
    R["op_rebase"] = {
        "result": call(mod.sync_vault, op_rebase, "conv", "Antigravity", 0.0),
        "state": {},
    }
    op_unmerged = init_repo(
        base / "op-unmerged",
        {"index.md": "# Index\n", "log.md": "## 2026-01-02\n- base\n", "note.md": "one\ntwo\n", "data.txt": "base\n"},
    )
    git(op_unmerged, "checkout", "-q", "-b", "other", check=True)
    (op_unmerged / "note.md").write_text("one\nremote\n", encoding="utf-8")
    git(op_unmerged, "add", "-A", check=True)
    git(op_unmerged, "commit", "-q", "-m", "other", check=True)
    git(op_unmerged, "checkout", "-q", "main", check=True)
    (op_unmerged / "note.md").write_text("one\nlocal\n", encoding="utf-8")
    git(op_unmerged, "add", "-A", check=True)
    git(op_unmerged, "commit", "-q", "-m", "local", check=True)
    git(op_unmerged, "merge", "other", check=False)
    (op_unmerged / ".git" / "MERGE_HEAD").unlink()
    R["op_unmerged"] = {
        "result": call(mod.sync_vault, op_unmerged, "conv", "Antigravity", 0.0),
        "state": {},
    }

    # Push rejected, OKF union rebase succeeds, retry push succeeds.
    retry = init_repo(
        base / "retry",
        {
            "index.md": "# Index\n",
            "log.md": "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- base\n",
            "note-a.md": "a one\na two\n",
            "note-b.md": "b one\nb two\n",
        },
    )
    add_origin(retry, "retry")
    other = other_clone(retry, base / "retry-other")
    commit_file(
        other,
        "log.md",
        "---\nupdated: 2026-01-04\n---\n\n## 2026-01-02\n- base\n\n## 2026-01-04\n- remote day\n",
        "remote log",
    )
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(
        retry,
        "log.md",
        "---\nupdated: 2026-01-03\n---\n\n## 2026-01-02\n- base\n\n## 2026-01-03\n- local day\n",
        "local log",
    )
    R["push_retry_union"] = {
        "result": call(mod.sync_vault, retry, "conv123456", "Antigravity", 0.0),
        "state": repo_state(retry),
        "origin": origin_state(retry),
    }

    # Push rejected, same-line conflict aborts the rebase without markers.
    conflict = init_repo(
        base / "push-conflict",
        {
            "index.md": "# Index\n",
            "log.md": "## 2026-01-02\n- base\n",
            "note.md": "line one\nline two\nline three\n",
        },
    )
    add_origin(conflict, "push-conflict")
    other = other_clone(conflict, base / "push-conflict-other")
    commit_file(other, "note.md", "line one\nremote two\nline three\n", "remote same line")
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(conflict, "note.md", "line one\nlocal two\nline three\n", "local same line")
    R["push_conflict_aborted"] = {
        "result": call(mod.sync_vault, conflict, "conv123456", "Antigravity", 0.0),
        "state": repo_state(conflict),
        "origin": origin_state(conflict),
    }
    return R


def load_module(kind: str):
    if kind == "original":
        spec = importlib.util.spec_from_file_location("asv_original", ORIGINAL)
        assert spec and spec.loader
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module
    sys.path.insert(0, str(RUST_PKG))
    return importlib.import_module("auto_sync_vault_rs")


def run_side(kind: str, root: Path) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    (root / "plain.txt").write_text("x\n", encoding="utf-8")
    mod = load_module(kind)
    results = {
        "plugin_data": plugin_data_scenarios(mod, root, home),
        "default_vault": default_vault_scenarios(mod, root, home),
        "lint_script": call(mod.find_lint_script),
        "detect": detect_scenarios(mod, root, home),
        "run_cmd": run_cmd_scenarios(mod, root, home),
        "git": git_scenarios(mod, root, home),
        "rebase": rebase_scenarios(mod, root, home),
        "sync": sync_scenarios(mod, root, home),
    }
    return norm(results, root, home)


def differ(a, b, path: str = "") -> list[str]:
    if type(a) is not type(b):
        return [f"{path}: expected {a!r}, got {b!r}"]
    if isinstance(a, dict):
        out: list[str] = []
        for key in sorted(set(a) | set(b)):
            if key not in a or key not in b:
                out.append(f"{path}.{key}: missing on one side")
            else:
                out += differ(a[key], b[key], f"{path}.{key}")
        return out
    if isinstance(a, list):
        if len(a) != len(b):
            return [f"{path}: length {len(a)} != {len(b)}"]
        out = []
        for i, (x, y) in enumerate(zip(a, b)):
            out += differ(x, y, f"{path}[{i}]")
        return out
    if a != b:
        return [f"{path}: expected {a!r}, got {b!r}"]
    return []


def run_side_subprocess(kind: str, root: Path) -> dict[str, object]:
    env = os.environ.copy()
    env["HOME"] = str(root / "home")
    env["TMPDIR"] = str(root / "tmp")
    env.pop("PLUGIN_DATA", None)
    env.pop("KC_DATA_DIR", None)
    env.pop("ANTIGRAVITY_EXECUTABLE_DATA_DIR", None)
    env.pop("XDG_STATE_HOME", None)
    env.pop("KC_VAULT_PATH", None)
    env.pop("OBSIDIAN_VAULT_PATH", None)
    env.pop("KC_AUTO_PUSH", None)
    env["PYTHONHASHSEED"] = "0"
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    cwd = root / "cwd"
    cwd.mkdir(parents=True, exist_ok=True)
    out = root / "result.json"
    proc = subprocess.run(
        [sys.executable, str(Path(__file__).resolve()), "--side", kind, "--root", str(root), "--out", str(out)],
        cwd=str(cwd),
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"{kind} side failed: {proc.stderr[-2000:]}")
    return json.loads(out.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--side", choices=["original", "rust"])
    parser.add_argument("--root")
    parser.add_argument("--out")
    parser.add_argument("--normalize-to", default=None)
    opts = parser.parse_args()

    if opts.side:
        root = Path(opts.root)
        results = run_side(opts.side, root)
        Path(opts.out).write_text(json.dumps(results, indent=1, sort_keys=True), encoding="utf-8")
        return 0

    work = Path(os.environ.get("TMPDIR") or "/tmp") / f"kc-verify-asv-{os.getpid()}"
    try:
        original_root = work / "original"
        rust_root = work / "rust"
        for root in (original_root, rust_root):
            (root / "home").mkdir(parents=True, exist_ok=True)
            (root / "tmp").mkdir(parents=True, exist_ok=True)
        left = run_side_subprocess("original", original_root)
        right = run_side_subprocess("rust", rust_root)
        diffs = differ(left, right)
        total = sum(1 for _ in _leaves(left))
        if diffs:
            print(f"FAIL: {len(diffs)} difference(s) across {total} checks")
            for line in diffs[:40]:
                print(" ", line)
            return 1
        print(f"PASS: {total} checks agree")
        return 0
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _leaves(value):
    if isinstance(value, dict):
        for v in value.values():
            yield from _leaves(v)
    elif isinstance(value, list):
        for v in value:
            yield from _leaves(v)
    else:
        yield value


if __name__ == "__main__":
    raise SystemExit(main())
