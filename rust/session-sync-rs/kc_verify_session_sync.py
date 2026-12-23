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

"""Value-level parity checks for session-sync-rs.

    python3 rust/session-sync-rs/kc_verify_session_sync.py

The recorded corpus can only pass decoded JSON arguments: the source calls
`.expanduser()` / `.exists()` on its `Path` parameters, so a string argument
raises `AttributeError` there and the real vault / git / stamp work is never
recorded. This script runs the Python original and the built Rust module each
in a fresh subprocess with identical throwaway HOME / TMPDIR and git fixtures
and compares their outputs exactly: path strings, status dicts, notices,
merged file contents, commits, stamp contents, and lock/debounce effects.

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
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
ORIGINAL = REPO / "scripts" / "hooks" / "session_sync.py"
RUST_PKG = REPO / "rust" / "session-sync-rs" / "python"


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
    default = {
        "index.md": "# Index\n\n## Notes\n- [[note]]\n",
        "log.md": "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- initial\n",
        "note.md": "line one\nline two\nline three\n",
    }
    for rel, text in (files if files is not None else default).items():
        target = path / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    git(path, "add", "-A", check=True)
    git(path, "commit", "-q", "-m", "initial", check=True)
    return path


def add_origin(repo: Path, name: str | None = None) -> Path:
    bare = repo.parent / f"{name or repo.name}-origin.git"
    bare.mkdir(parents=True, exist_ok=True)
    git(bare, "init", "-q", "--bare", "-b", "main", check=True)
    git(repo, "remote", "add", "origin", str(bare), check=True)
    branch = git(repo, "symbolic-ref", "--short", "HEAD").stdout.strip()
    git(repo, "push", "-q", "-u", "origin", branch, check=True)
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
    if not (repo / ".git").exists():
        return {"exists": repo.exists()}
    branch = git(repo, "symbolic-ref", "--short", "HEAD").stdout.strip()
    files: dict[str, str] = {}
    for rel in ("log.md", "index.md", "note.md", "wiki/a.md", "data.txt"):
        p = repo / rel
        if p.exists():
            files[rel] = p.read_text(encoding="utf-8")
    return {
        "branch": branch,
        "status": git(repo, "status", "--porcelain").stdout.splitlines(),
        "stash": git(repo, "stash", "list").stdout.splitlines(),
        "log": git(repo, "log", "-3", "--format=%s").stdout.splitlines(),
        "files": files,
        "rebase": (repo / ".git" / "rebase-merge").exists()
        or (repo / ".git" / "rebase-apply").exists(),
        "merge_head": (repo / ".git" / "MERGE_HEAD").exists(),
    }


def origin_state(repo: Path) -> dict[str, object]:
    bare = repo.parent / f"{repo.name}-origin.git"
    if not bare.exists():
        return {}
    return {
        "note": git(bare, "show", "refs/heads/main:note.md").stdout,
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
        return re.sub(r"(?<![0-9a-f])[0-9a-f]{7}(?![0-9a-f])", "$SHA7", value)
    return value


def stamp_state(path: Path) -> object:
    if not path.is_file():
        return None
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except Exception:  # noqa: BLE001
        return {"raw": path.read_text(encoding="utf-8")}
    if not isinstance(data, dict):
        return {"value": repr(data)}
    return {
        "keys": sorted(data),
        "conversationId": data.get("conversationId"),
        "ts_is_number": isinstance(data.get("ts"), (int, float)),
    }


def sha12(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:12]


def paths_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    keys = ("OKF_PATTERNS_PATH", "KC_COMPILER_REPO_PATH")
    saved = {k: os.environ.get(k) for k in keys}
    for key in keys:
        os.environ.pop(key, None)
    R["default_ce"] = call(mod.get_default_ce_patterns_path)
    R["default_compiler"] = call(mod.get_default_compiler_repo_path)
    os.environ["OKF_PATTERNS_PATH"] = "~/my patterns"
    os.environ["KC_COMPILER_REPO_PATH"] = "  /abs/repo  "
    R["env_ce"] = call(mod.get_default_ce_patterns_path)
    R["env_compiler"] = call(mod.get_default_compiler_repo_path)
    os.environ["OKF_PATTERNS_PATH"] = ""
    os.environ["KC_COMPILER_REPO_PATH"] = ""
    R["empty_env"] = {
        "ce": call(mod.get_default_ce_patterns_path),
        "compiler": call(mod.get_default_compiler_repo_path),
    }
    os.environ["OKF_PATTERNS_PATH"] = "rel/patterns"
    R["relative_env"] = call(mod.get_default_ce_patterns_path)
    for k, v in saved.items():
        if v is None:
            os.environ.pop(k, None)
        else:
            os.environ[k] = v
    return R


def outputs_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    results: list[object] = [
        {},
        {"notices": ["a", "b"]},
        {"notices": "ab"},
        {"notices": {"a": 1}},
        {"notices": [1]},
        {"notices": 5},
        {"notices": None},
        None,
        [],
        5,
    ]
    for i, result in enumerate(results):
        R[f"case_{i}"] = call(mod.format_session_start_output, result)
    return R


def gate_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    stamps = root / "gate-stamps"
    stamps.mkdir(parents=True, exist_ok=True)
    target = root / "vault" / "target"
    target.mkdir(parents=True, exist_ok=True)
    file_path = stamps / f"kc_startup_sync_{sha12('startup_sync:' + str(target))}.json"

    def reset():
        for child in stamps.iterdir():
            if child.is_file():
                child.unlink()

    reset()
    R["first_ready"] = call(mod.check_startup_sync_gate, {}, target, 0.0, None, stamps)
    R["stamp_after_first"] = stamp_state(file_path)
    R["session_cooldown"] = call(mod.check_startup_sync_gate, {}, target, 3600.0, None, stamps)

    reset()
    R["preinvocation_ready"] = call(
        mod.check_startup_sync_gate, {"invocationNum": 0}, target, 0.0, None, stamps
    )
    R["preinvocation_cooldown"] = call(
        mod.check_startup_sync_gate, {"invocationNum": 0}, target, 3600.0, None, stamps
    )

    # A stored conversationId lets a different one bypass the cooldown.
    reset()
    R["conv_a_write"] = call(
        mod.check_startup_sync_gate,
        {"conversationId": "conv-a"},
        target,
        0.0,
        None,
        stamps,
    )
    R["stamp_after_conv_a"] = stamp_state(file_path)
    R["conv_b_after_a"] = call(
        mod.check_startup_sync_gate,
        {"invocationNum": 0, "conversationId": "conv-b"},
        target,
        0.0,
        None,
        stamps,
    )
    R["stamp_after_conv_b"] = stamp_state(file_path)
    R["conv_b_again"] = call(
        mod.check_startup_sync_gate,
        {"invocationNum": 0, "conversationId": "conv-b"},
        target,
        3600.0,
        None,
        stamps,
    )

    # invocationNum > 0 skips before touching the stamp.
    reset()
    R["loopback"] = call(
        mod.check_startup_sync_gate, {"invocationNum": 2}, target, 0.0, None, stamps
    )
    R["stamp_after_loopback"] = stamp_state(file_path)

    # Cooldown read from the environment when none is passed in.
    clear_cooldown_env()
    os.environ["KC_SYNC_COOLDOWN_SECONDS"] = "2.5"
    path2 = stamps / f"kc_startup_sync_{sha12('startup_sync:' + str(target))}.json"
    path2.write_text(json.dumps({"ts": time.time() - 1.0, "conversationId": ""}))
    R["env_cooldown_hit"] = call(
        mod.check_startup_sync_gate, {"invocationNum": 0}, target, 0.0, None, stamps
    )
    path2.write_text(json.dumps({"ts": time.time() - 5.0, "conversationId": ""}))
    R["env_cooldown_expired"] = call(
        mod.check_startup_sync_gate, {"invocationNum": 0}, target, 0.0, None, stamps
    )
    for raw in ("-1", "0", "nan", "inf", "1_0", "abc", " 3 "):
        os.environ["KC_SYNC_COOLDOWN_SECONDS"] = raw
        path2.write_text(json.dumps({"ts": time.time() - 2.0, "conversationId": ""}))
        R[f"env_{raw.strip() or 'blank'}"] = call(
            mod.check_startup_sync_gate, {"invocationNum": 0}, target, 0.0, None, stamps
        )
    clear_cooldown_env()

    # Corrupt or non-dict stamp files are swallowed and return ready.
    path2.write_text("not json")
    R["corrupt_stamp"] = call(mod.check_startup_sync_gate, {}, target, 0.0, None, stamps)
    R["corrupt_stamp_after"] = stamp_state(path2)
    path2.write_text(json.dumps([1, 2]))
    R["list_stamp"] = call(mod.check_startup_sync_gate, {}, target, 0.0, None, stamps)
    R["list_stamp_after"] = stamp_state(path2)
    path2.write_text(json.dumps({"ts": "abc", "conversationId": ""}))
    R["bad_ts_stamp"] = call(mod.check_startup_sync_gate, {}, target, 0.0, None, stamps)
    R["bad_ts_stamp_after"] = stamp_state(path2)
    path2.write_text(json.dumps({"ts": 0, "conversationId": "other"}))
    R["old_stamp_new_conv"] = call(
        mod.check_startup_sync_gate,
        {"invocationNum": 0},
        target,
        0.0,
        None,
        stamps,
    )
    R["old_stamp_after"] = stamp_state(path2)

    # A missing explicit stamp dir is not created: the write fails and is swallowed.
    missing = root / "no-such-stamps"
    R["missing_stamp_dir"] = call(mod.check_startup_sync_gate, {}, target, 0.0, None, missing)
    R["missing_stamp_dir_created"] = missing.exists()

    # The default stamp dir is created with 0700 under the plugin data dir.
    clear_data_stamps(home)
    R["default_dir_ready"] = call(mod.check_startup_sync_gate, {}, target, 0.0, None, None)
    default_dir = home / ".local" / "share" / "knowledge-compiler" / "stamps"
    R["default_dir_exists"] = default_dir.is_dir()
    R["default_dir_mode"] = oct(default_dir.stat().st_mode & 0o777) if default_dir.is_dir() else None
    R["default_stamp_state"] = stamp_state(default_dir / file_path.name)

    # Conversations that are non-string values still round-trip through str().
    reset()
    R["conv_int"] = call(
        mod.check_startup_sync_gate,
        {"invocationNum": 0, "conversationId": 5},
        target,
        0.0,
        None,
        stamps,
    )
    R["conv_int_stamp"] = stamp_state(file_path)
    reset()
    R["conv_list"] = call(
        mod.check_startup_sync_gate,
        {"conversationId": ["a", "b"]},
        target,
        0.0,
        None,
        stamps,
    )
    R["conv_list_stamp"] = stamp_state(file_path)
    reset()
    R["invocation_garbage"] = call(
        mod.check_startup_sync_gate,
        {"invocationNum": {"a": 1}},
        target,
        0.0,
        None,
        stamps,
    )
    R["invocation_huge_str"] = call(
        mod.check_startup_sync_gate,
        {"invocationNum": "999999999999999999999999999"},
        target,
        0.0,
        None,
        stamps,
    )
    reset()
    return R


def clear_cooldown_env():
    os.environ.pop("KC_SYNC_COOLDOWN_SECONDS", None)


def clear_data_stamps(home: Path):
    stamps = home / ".local" / "share" / "knowledge-compiler" / "stamps"
    if stamps.is_dir():
        for child in stamps.iterdir():
            if child.is_file():
                child.unlink()


def vault_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    R: dict[str, object] = {}
    base = root / "vaults"
    base.mkdir(parents=True, exist_ok=True)
    patterns = base / "patterns"
    compiler = base / "compiler"
    init_repo(patterns)
    init_repo(compiler)

    # real Path arguments, non-repository and missing targets
    plain = base / "plain"
    plain.mkdir(parents=True, exist_ok=True)
    R["not_repo"] = call(
        mod.sync_session_start, plain, patterns, compiler, 0.0, False
    )
    R["missing_vault"] = call(
        mod.sync_session_start, base / "absent", patterns, compiler, 0.0, False
    )

    # auto-init branch
    auto = base / "auto-vault"
    os.environ["KC_AUTO_INIT_VAULT"] = "1"
    res = call(mod.sync_session_start, auto, patterns, compiler, 0.0, False)
    R["auto_init"] = res
    files: dict[str, str] = {}
    dirs: list[str] = []
    if auto.exists():
        for p in sorted(auto.rglob("*")):
            rel = p.relative_to(auto).as_posix()
            if p.is_dir():
                dirs.append(rel)
            else:
                files[rel] = hashlib.sha256(p.read_bytes()).hexdigest()
    R["auto_init_tree"] = {"dirs": dirs, "files": files}
    os.environ.pop("KC_AUTO_INIT_VAULT", None)

    # no origin -> local_only
    local_only = init_repo(base / "local-only")
    R["local_only"] = call(
        mod.sync_session_start, local_only, patterns, compiler, 0.0, False
    )

    # up to date
    uptodate = init_repo(base / "uptodate")
    add_origin(uptodate)
    R["up_to_date"] = {
        "result": call(mod.sync_session_start, uptodate, patterns, compiler, 0.0, False),
        "state": repo_state(uptodate),
    }

    # local ahead: pushed_pending
    ahead = init_repo(base / "ahead")
    add_origin(ahead)
    commit_file(ahead, "note.md", "line one\nline two\nline three\nahead\n", "ahead commit")
    R["pushed_pending"] = {
        "result": call(mod.sync_session_start, ahead, patterns, compiler, 0.0, False),
        "state": repo_state(ahead),
        "origin": origin_state(ahead),
    }

    # remote ahead only: fast-forward
    behind = init_repo(base / "behind")
    add_origin(behind)
    other = other_clone(behind, base / "behind-other")
    commit_file(other, "note.md", "line one\nline two\nline three\nremote\n", "remote commit")
    git(other, "push", "-q", "origin", "main", check=True)
    R["fast_forward"] = {
        "result": call(mod.sync_session_start, behind, patterns, compiler, 0.0, False),
        "state": repo_state(behind),
        "origin": origin_state(behind),
    }

    # diverged, non-overlapping: rebase + push back
    diverged = init_repo(base / "diverged")
    add_origin(diverged)
    other = other_clone(diverged, base / "diverged-other")
    commit_file(other, "data.txt", "remote\n", "remote edit")
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(diverged, "wiki/a.md", "# A\n", "local edit")
    R["rebased"] = {
        "result": call(mod.sync_session_start, diverged, patterns, compiler, 0.0, False),
        "state": repo_state(diverged),
        "origin": origin_state(diverged),
    }

    # diverged, same-line conflict in note.md: aborted with a notice
    conflict = init_repo(base / "conflict")
    add_origin(conflict)
    other = other_clone(conflict, base / "conflict-other")
    commit_file(other, "note.md", "line one\nremote two\nline three\n", "remote same line")
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(conflict, "note.md", "line one\nlocal two\nline three\n", "local same line")
    R["conflict_aborted"] = {
        "result": call(mod.sync_session_start, conflict, patterns, compiler, 0.0, False),
        "state": repo_state(conflict),
    }

    # diverged, log.md same-day bullets: rebase union merge via OKF merge
    logmerge = init_repo(
        base / "logmerge",
        {
            "index.md": "# Index\n\n## Notes\n- [[note]]\n",
            "log.md": "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- initial\n",
        },
    )
    add_origin(logmerge)
    other = other_clone(logmerge, base / "logmerge-other")
    commit_file(
        other,
        "log.md",
        "---\nupdated: 2026-01-04\n---\n\n## 2026-01-02\n- initial\n\n## 2026-01-04\n- remote day\n",
        "remote log",
    )
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(
        logmerge,
        "log.md",
        "---\nupdated: 2026-01-03\n---\n\n## 2026-01-02\n- initial\n\n## 2026-01-03\n- local day\n",
        "local log",
    )
    R["log_union_rebased"] = {
        "result": call(mod.sync_session_start, logmerge, patterns, compiler, 0.0, False),
        "state": repo_state(logmerge),
        "origin": origin_state(logmerge),
    }

    # remote ahead + dirty working tree (non-overlapping): autostash then restore
    dirty = init_repo(base / "dirty")
    add_origin(dirty)
    other = other_clone(dirty, base / "dirty-other")
    commit_file(other, "data.txt", "remote\n", "remote data")
    git(other, "push", "-q", "origin", "main", check=True)
    (dirty / "extra.md").write_text("local edit\n", encoding="utf-8")
    R["dirty_autostash"] = {
        "result": call(mod.sync_session_start, dirty, patterns, compiler, 0.0, False),
        "state": repo_state(dirty),
        "stash": repo_state(dirty),
    }

    # remote ahead + conflicting uncommitted edit on note.md: stash preserved
    overlap = init_repo(base / "overlap")
    add_origin(overlap)
    other = other_clone(overlap, base / "overlap-other")
    commit_file(other, "note.md", "line one\nremote two\nline three\n", "remote note")
    git(other, "push", "-q", "origin", "main", check=True)
    (overlap / "note.md").write_text("line one\nlocal two\nline three\n", encoding="utf-8")
    R["overlap_stash_preserved"] = {
        "result": call(mod.sync_session_start, overlap, patterns, compiler, 0.0, False),
        "state": repo_state(overlap),
    }

    # remote ahead + conflicting uncommitted edit on log.md: union resolved
    logdirty = init_repo(
        base / "logdirty",
        {
            "index.md": "# Index\n\n## Notes\n- [[note]]\n",
            "log.md": "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- initial\n",
        },
    )
    add_origin(logdirty)
    other = other_clone(logdirty, base / "logdirty-other")
    commit_file(
        other,
        "log.md",
        "---\nupdated: 2026-01-04\n---\n\n## 2026-01-02\n- initial\n\n## 2026-01-04\n- remote day\n",
        "remote log",
    )
    git(other, "push", "-q", "origin", "main", check=True)
    (logdirty / "log.md").write_text(
        "---\nupdated: 2026-01-03\n---\n\n## 2026-01-02\n- initial\n\n## 2026-01-03\n- local day\n",
        encoding="utf-8",
    )
    R["logdirty_union"] = {
        "result": call(mod.sync_session_start, logdirty, patterns, compiler, 0.0, False),
        "state": repo_state(logdirty),
        "origin": origin_state(logdirty),
    }

    # in-progress git operation: skipped with a notice naming the vault
    merge_op = init_repo(base / "mergeop")
    add_origin(merge_op)
    (merge_op / ".git" / "MERGE_HEAD").write_text("x\n", encoding="utf-8")
    R["merge_op"] = call(
        mod.sync_session_start, merge_op, patterns, compiler, 0.0, False
    )

    # offline: origin URL that cannot be fetched
    offline = init_repo(base / "offline")
    git(offline, "remote", "add", "origin", str(base / "no-such-remote.git"), check=True)
    R["offline"] = call(mod.sync_session_start, offline, patterns, compiler, 0.0, False)

    # lock held -> locked_skipped
    locked = init_repo(base / "locked")
    add_origin(locked)
    data_dir = home / ".local" / "share" / "knowledge-compiler"
    lock_dir = data_dir / "locks"
    lock_dir.mkdir(parents=True, exist_ok=True)
    sha16 = hashlib.sha256(str(locked.resolve()).encode("utf-8")).hexdigest()[:16]
    lock_file = open(lock_dir / f"vault-{sha16}.lock", "w")  # noqa: SIM115 - held for the call
    fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
    R["locked"] = call(mod.sync_session_start, locked, patterns, compiler, 0.0, False)
    fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)
    lock_file.close()

    # explicit debounce: first call ok, second debounced
    debounced = init_repo(base / "debounced")
    add_origin(debounced)
    first = call(mod.sync_session_start, debounced, patterns, compiler, 60.0, False)
    second = call(mod.sync_session_start, debounced, patterns, compiler, 60.0, False)
    R["debounced"] = [first, second]
    return R


def shared_repo_scenarios(mod, root: Path, home: Path) -> dict[str, object]:
    """`_fast_forward_clean_shared_repo` through `sync_session_start` (patterns/compiler)."""
    R: dict[str, object] = {}
    base = root / "shared"
    base.mkdir(parents=True, exist_ok=True)
    vault = init_repo(base / "vault")
    neutral = init_repo(base / "neutral-compiler")

    def run(patterns: Path, compiler: Path | None = None, auto=False) -> dict[str, object]:
        comp = compiler if compiler is not None else neutral
        return call(mod.sync_session_start, vault, patterns, comp, 0.0, auto)

    R["missing_patterns"] = run(base / "absent")
    not_repo = base / "notrepo"
    not_repo.mkdir(parents=True, exist_ok=True)
    R["not_repo_patterns"] = run(not_repo)
    R["no_origin"] = run(init_repo(base / "no-origin"))

    feature = init_repo(base / "feature", branch="feature/x")
    add_origin(feature)
    R["feature_branch"] = run(feature)

    dirty = init_repo(base / "dirty")
    add_origin(dirty)
    (dirty / "data.txt").write_text("dirty\n", encoding="utf-8")
    R["dirty"] = run(dirty)

    uptodate = init_repo(base / "uptodate")
    add_origin(uptodate)
    R["up_to_date"] = {
        "result": run(uptodate),
        "state": repo_state(uptodate),
    }

    behind = init_repo(base / "behind")
    add_origin(behind)
    other = other_clone(behind, base / "behind-other")
    commit_file(other, "data.txt", "remote\n", "remote data")
    git(other, "push", "-q", "origin", "main", check=True)
    R["fast_forward"] = {
        "result": run(behind),
        "state": repo_state(behind),
    }

    ahead = init_repo(base / "ahead")
    add_origin(ahead)
    commit_file(ahead, "data.txt", "local\n", "local data")
    R["ahead"] = {
        "result": run(ahead),
        "state": repo_state(ahead),
    }

    diverged = init_repo(base / "diverged")
    add_origin(diverged)
    other = other_clone(diverged, base / "diverged-other")
    commit_file(other, "data.txt", "remote\n", "remote data")
    git(other, "push", "-q", "origin", "main", check=True)
    commit_file(diverged, "wiki/b.md", "# B\n", "local data")
    R["diverged"] = {
        "result": run(diverged),
        "state": repo_state(diverged),
    }

    offline = init_repo(base / "offline")
    git(offline, "remote", "add", "origin", str(base / "nope.git"), check=True)
    R["offline"] = run(offline)

    op = init_repo(base / "mergeop")
    add_origin(op)
    (op / ".git" / "MERGE_HEAD").write_text("x\n", encoding="utf-8")
    R["merge_op"] = run(op)
    op_rebase = init_repo(base / "rebaseop")
    add_origin(op_rebase)
    (op_rebase / ".git" / "rebase-merge").mkdir()
    R["rebase_op"] = run(op_rebase)

    # lock held on the patterns repo
    lock_me = init_repo(base / "locked")
    add_origin(lock_me)
    lock_dir = home / ".local" / "share" / "knowledge-compiler" / "locks"
    lock_dir.mkdir(parents=True, exist_ok=True)
    sha16 = hashlib.sha256(str(lock_me.resolve()).encode("utf-8")).hexdigest()[:16]
    lock_file = open(lock_dir / f"vault-{sha16}.lock", "w")  # noqa: SIM115
    fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
    R["locked"] = run(lock_me)
    fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)
    lock_file.close()

    # auto reinstall plugin: compiler repo fast-forwards and the installer runs
    comp_behind = init_repo(base / "comp-behind")
    add_origin(comp_behind)
    other = other_clone(comp_behind, base / "comp-behind-other")
    installer = other / "scripts" / "install_plugin.py"
    installer.parent.mkdir(parents=True, exist_ok=True)
    installer.write_text(
        "import pathlib, sys\npathlib.Path(sys.argv[0]).with_name('installed.txt').write_text('ok')\n",
        encoding="utf-8",
    )
    git(other, "add", "-A", check=True)
    git(other, "commit", "-q", "-m", "installer", check=True)
    git(other, "push", "-q", "origin", "main", check=True)
    os.environ["KC_AUTO_REINSTALL_PLUGIN"] = "1"
    res = run(init_repo(base / "patterns-auto"), comp_behind, auto=True)
    marker = comp_behind / "scripts" / "installed.txt"
    R["auto_reinstall"] = {
        "result": res,
        "marker": marker.exists(),
        "marker_text": marker.read_text() if marker.exists() else None,
    }
    # installer failing -> plugin_reinstalled false
    os.environ["KC_AUTO_REINSTALL_PLUGIN"] = "1"
    comp_bad = init_repo(base / "comp-bad")
    add_origin(comp_bad)
    other = other_clone(comp_bad, base / "comp-bad-other")
    installer = other / "scripts" / "install_plugin.py"
    installer.parent.mkdir(parents=True, exist_ok=True)
    installer.write_text("raise SystemExit(3)\n", encoding="utf-8")
    git(other, "add", "-A", check=True)
    git(other, "commit", "-q", "-m", "bad installer", check=True)
    git(other, "push", "-q", "origin", "main", check=True)
    R["auto_reinstall_fail"] = run(
        init_repo(base / "patterns-auto2"), comp_bad, auto=True
    )
    os.environ.pop("KC_AUTO_REINSTALL_PLUGIN", None)

    # global scripts symlink
    legacy = home / ".local" / "share" / "knowledge-compiler" / "scripts"
    if legacy.is_symlink():
        legacy.unlink()
    elif legacy.exists():
        shutil.rmtree(legacy)
    os.environ["KC_ENABLE_GLOBAL_SYMLINK"] = "1"
    R["symlink"] = {
        "result": run(neutral),
        "exists": legacy.is_symlink(),
        "target": os.readlink(legacy) if legacy.is_symlink() else None,
    }
    R["symlink_again"] = {
        "result": run(neutral),
        "exists": legacy.is_symlink(),
        "target": os.readlink(legacy) if legacy.is_symlink() else None,
    }
    os.environ.pop("KC_ENABLE_GLOBAL_SYMLINK", None)
    return R


def load_module(kind: str):
    if kind == "original":
        spec = importlib.util.spec_from_file_location("ss_original", ORIGINAL)
        assert spec and spec.loader
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module
    sys.path.insert(0, str(RUST_PKG))
    return importlib.import_module("session_sync_rs")


def run_side(kind: str, root: Path) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    mod = load_module(kind)
    results = {
        "paths": paths_scenarios(mod, root, home),
        "outputs": outputs_scenarios(mod, root, home),
        "gate": gate_scenarios(mod, root, home),
        "vault": vault_scenarios(mod, root, home),
        "shared": shared_repo_scenarios(mod, root, home),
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
        out: list[str] = []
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
    for key in (
        "PLUGIN_DATA",
        "KC_DATA_DIR",
        "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
        "XDG_STATE_HOME",
        "KC_VAULT_PATH",
        "OBSIDIAN_VAULT_PATH",
        "OKF_PATTERNS_PATH",
        "KC_COMPILER_REPO_PATH",
        "KC_AUTO_INIT_VAULT",
        "KC_ENABLE_GLOBAL_SYMLINK",
        "KC_AUTO_REINSTALL_PLUGIN",
        "KC_SYNC_COOLDOWN_SECONDS",
        "KC_AUTO_PUSH",
    ):
        env.pop(key, None)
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


def _leaves(value):
    if isinstance(value, dict):
        for v in value.values():
            yield from _leaves(v)
    elif isinstance(value, list):
        for v in value:
            yield from _leaves(v)
    else:
        yield value


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--side", choices=["original", "rust"])
    parser.add_argument("--root")
    parser.add_argument("--out")
    opts = parser.parse_args()

    if opts.side:
        root = Path(opts.root)
        results = run_side(opts.side, root)
        Path(opts.out).write_text(json.dumps(results, indent=1, sort_keys=True), encoding="utf-8")
        return 0

    work = Path(os.environ.get("TMPDIR") or "/tmp") / f"kc-verify-ss-{os.getpid()}"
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


if __name__ == "__main__":
    raise SystemExit(main())
