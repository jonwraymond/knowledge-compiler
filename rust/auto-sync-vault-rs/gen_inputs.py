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

"""Curated inputs for `rust-anything record` on auto-sync-vault-rs.

    python3 rust/auto-sync-vault-rs/gen_inputs.py > rust/auto-sync-vault-rs/inputs.jsonl
    . rust/auto-sync-vault-rs/record-env.sh
    rust-anything record rust/auto-sync-vault-rs --count 2 --inputs rust/auto-sync-vault-rs/inputs.jsonl

The recorder's generator hands random values to every parameter and never a
path-shaped one, so the `Path` parameters (`vault_path`, `repo_dir`) only ever
see non-paths here: the source calls `.exists()` / `/` on them and raises
`AttributeError` / `TypeError` before reaching the real git work. This file
adds the deterministic strings the generator cannot produce: real directories
for the git helpers, markdown shapes for the two union merges and the three-way
`git merge-file` path, plus subprocess shapes for `run_cmd`.

Value-level behaviour that needs a real `pathlib.Path` argument (and so cannot
be recorded through the driver, which passes decoded JSON values) is proven
by `kc_verify_auto_sync.py` against throwaway repositories.

Deterministic (no randomness). Paths are absolute so they do not depend on the
recorder's random working directory. The only side effects are temporary
directories created and deleted by `merge_living_note_three_way`, plus git
reads on `/` (not a repository).
"""

from __future__ import annotations

import argparse
import json
import os
import sys

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def detect() -> None:
    payloads: list[object] = [
        None,
        {},
        {"transcriptPath": "/.gemini/antigravity/chat/x"},
        {"transcriptPath": "/.gemini/llmext_bridge/chat/x"},
        {"transcriptPath": "/.gemini/ANTIGRAVITY/x"},
        {"transcriptPath": "/home/x/.gemini/antigravity/session.json"},
        {"transcriptPath": ""},
        {"transcriptPath": 5},
        {"transcriptPath": None},
        {"transcriptPath": ["a", 1]},
        {"transcriptPath": {"a": "b"}},
        {"other": "x"},
        [],
        "",
        0,
        True,
        "not a payload",
        ["a"],
        [{"transcriptPath": "/.gemini/antigravity/x"}],
    ]
    for payload in payloads:
        if payload is None:
            add("detect_harness")
        else:
            add("detect_harness", payload)


def commands(repo: str) -> None:
    add("run_cmd", ["true"], "/")
    add("run_cmd", ["true"], "/", 15)
    add("run_cmd", ["/bin/true"], "/")
    add("run_cmd", ["printf", "hello"], "/")
    add("run_cmd", ["printf", "hello"], "/", 15, None)
    add("run_cmd", ["printf", "hello"], "/", 15, {})
    add("run_cmd", ["printf", "hello"], "/", 15, {"EXTRA_X": "y"})
    add("run_cmd", ["sh", "-c", "echo out; echo err >&2; exit 3"], "/")
    add("run_cmd", ["sh", "-c", "exit 5"], "/")
    add("run_cmd", ["sh", "-c", "printf '\\377'"], "/")
    add("run_cmd", ["sh", "-c", "[ \"$GIT_TERMINAL_PROMPT\" = 0 ]"], "/")
    add("run_cmd", ["git", "--version"], "/")
    add("run_cmd", ["git", "--version"], repo)
    add("run_cmd", ["true"], "/no/such/dir")
    add("run_cmd", ["true"], "/etc/hostname")
    add("run_cmd", ["true"], "")
    add("run_cmd", ["no-such-program-xyz"], "/")
    add("run_cmd", ["/no/such/program"], "/")
    add("run_cmd", ["sleep", "3"], "/", 1)
    add("run_cmd", ["true"], "/", 0)
    add("run_cmd", ["true"], "/", -1)
    add("run_cmd", [], "/")
    add("run_cmd", [], "x")
    add("run_cmd", ["true"], "x")
    add("run_cmd", ["true"], {})
    add("run_cmd", ["true"], {"a": "b"})
    add("run_cmd", ["true"], ["x"])
    add("run_cmd", ["true"], None)
    add("run_cmd", ["true"], "/", 15, {"A": 5})
    add("run_cmd", ["true"], "/", 15, [["A", "B"]])


def git_helpers(repo: str) -> None:
    for cwd in ("/", "/etc", repo, "/no/such/dir", "", "/etc/hostname"):
        add("has_origin_remote", cwd)
        add("get_active_branch", cwd)
        add("is_rebase_in_progress", cwd)
        add("has_in_progress_git_operation", cwd)
    for cwd in ({}, {"a": "b"}, [], ["x"], None, 5, True):
        add("has_origin_remote", cwd)
        add("get_active_branch", cwd)
        add("is_rebase_in_progress", cwd)
        add("has_in_progress_git_operation", cwd)
        add("resolve_unmerged_index_files", cwd)
        add("rebase_onto_origin", cwd, "main")
    for cwd in ("/", "/etc", repo, "", None):
        add("resolve_unmerged_index_files", cwd)
        add("rebase_onto_origin", cwd, "main")
        add("rebase_onto_origin", cwd, "feature/x")
        add("rebase_onto_origin", cwd, "")


def merges(repo: str) -> None:
    logs = [
        "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- remote bullet\n",
        "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- local bullet\n",
        "---\r\nupdated: 2026-01-05\r\ntitle: x\r\n---\r\n\r\n## [2026-01-05] entry\r\n- crlf bullet\r\n",
        "---\nupdated: 2026-01-01\ntitle: remote\n---\n\n# Log\n\n## [2026-01-03] remote day\n- r1\n- r2\n\n## 2026-01-02\n- plain one\n",
        "---\nupdated: 2026-01-04\ntitle: local\n---\n\n# Local log\n\n## [2026-01-03] local day\n- l1\n\n## 2026-01-02\n- plain local\n\n## 2026-01-01\n- older\n",
        "## 2026-01-02\n- no frontmatter\n- second\n",
        "## [2026-01-02] bracketed\n- b1\n",
        "\ufeff---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- bom\n",
        "---\ntitle: no updated\n---\n\n## 2026-01-02\n- a\n",
        "---\nupdated: '2026-01-02'\n---\nbody\n## 2026-01-02\n- quoted\n",
        "---\nupdated: \"2026-01-02\"  \n---\n\n## 2026-01-02\n- dq\n",
        "---\nupdated:2026-01-02\n---\n\n## 2026-01-02\n- tight\n",
        "---\nupdated:   2026-01-02\t\n---\n\n## 2026-01-02\n- tabs\n",
        "---\nupdated: 2026-01-02\n---\n\n## 2026-01-02\n- same\n\n## 2026-01-02\n- dup-\n",
        "",
        "   \n\n",
        "## 0000-00-00\n- zero\n",
        "## 2026-13-40\n- invalid date\n",
        "## 2026-01-02\n\n- after blank\n",
        "## 2026-01-02 \n- trailing space heading\n",
        "## 2026-01-02T10:00\n- time suffix\n",
    ]
    for remote in logs:
        for local in logs:
            add("merge_log_markdown", remote, local)

    indexes = [
        "# Index\n\n## Concepts\n- [[alpha]]\n- [[beta|B]]\n\n---\n",
        "# Index\n\n## Concepts\n- [[beta]]\n- [[gamma]]\n\n## Sources\n- [[s1]]\n",
        "## Concepts\n- [[alpha]]\n- raw bullet\n",
        "## Concepts\n- [[alpha]]\n\n## Empty\n",
        "## Concepts\n- [[alpha]]",
        "",
        "   ",
        "---\nupdated: 2026-01-02\n---\n\n## Concepts\n- [[a]]\n",
        "---\nupdated: 2026-01-03\n---\n\n## Concepts\n- [[a]]\n- [[b]]\n\n## Notes\n- note one\n",
        "## A\n- [[x.md]]\n- [[dir/y.md]]\n",
        "## A\n- [[x#heading]]\n- [[x|alias]]\n",
        "## A\n- plain mention\n- [[w]]\n\n## B\n- [[w]]\n",
    ]
    for remote in indexes:
        for local in indexes:
            add("merge_index_markdown", remote, local)

    notes = [
        ("base line\n", "base line\nremote add\n", "base line\nlocal add\n"),
        ("a\nb\nc\n", "a\nB\nc\n", "a\nb\nC\n"),
        ("same\n", "same\n", "same\n"),
        ("a\n", "a1\n", "a2\n"),
        ("---\nupdated: 2026-01-01\n---\nbody\n", "---\nupdated: 2026-01-02\n---\nbody\n", "---\nupdated: 2026-01-03\n---\nbody\n"),
        ("", "line\n", "other\n"),
        ("a\r\nb\r\n", "a\r\nb1\r\n", "a\r\nb2\r\n"),
    ]
    for base, remote, local in notes:
        for cwd in ("/", repo):
            add("merge_living_note_three_way", base, remote, local, cwd)
        add("merge_living_note_three_way", base, remote, local, "/no/such/dir")


def vault_paths(repo: str) -> None:
    for path in ("/", "/etc", repo, "/no/such/vault", "", "/etc/hostname", ".", {}):
        add("sync_vault", path, "abcdefgh-1234", "Antigravity", 0.0)
        add("sync_vault", path)
    add("sync_vault", "/", "", "Codex", 1.5)
    add("sync_vault", "/", "conv", "Antigravity", -1.0)
    add("sync_vault", "/", 5, "Antigravity", 0.0)
    add("sync_vault", "/", "conv", 5, 0.0)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=os.getcwd(), help="checkout root (default: current directory)")
    parser.add_argument(
        "--record-home",
        default=None,
        help="synthetic HOME used by record-env.sh (default: <parent of repo>/asv-record-home)",
    )
    opts = parser.parse_args()
    repo = os.path.abspath(opts.repo)
    _home = os.path.abspath(
        opts.record_home or os.path.join(os.path.dirname(repo), "asv-record-home")
    )
    add("get_plugin_data_dir")
    add("get_default_vault_path")
    add("find_lint_script")
    detect()
    commands(repo)
    git_helpers(repo)
    merges(repo)
    vault_paths(repo)
    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
