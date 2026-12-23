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

"""Curated inputs for `rust-anything record` on session-sync-rs.

    python3 rust/session-sync-rs/gen_inputs.py > rust/session-sync-rs/inputs.jsonl
    . rust/session-sync-rs/record-env.sh
    rust-anything record rust/session-sync-rs --count 0 --inputs rust/session-sync-rs/inputs.jsonl

The generator's random `debounce_seconds` and stamp state would make the
recorded session-start gate time-dependent, so the corpus is curated: every
case below is deterministic under `record-env.sh` (which clears the stamps
directory and pins the environment).

The recorder driver passes decoded JSON values, never a `pathlib.Path`, so the
`Path` parameters only reach the `.expanduser()` / `.exists()` calls here and
raise `AttributeError` or `TypeError` where the source does. The real
git/vault work (with real paths) is proven value-by-value by
`kc_verify_session_sync.py`.
"""

from __future__ import annotations

import argparse
import json
import sys

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def paths() -> None:
    add("get_default_ce_patterns_path")
    add("get_default_compiler_repo_path")


def sync_starts() -> None:
    add("sync_session_start")
    add("sync_session_start", None, None, None, 0.0, False)
    add("sync_session_start", {}, {}, {}, 0.0, False)
    add("sync_session_start", "", "", "", 0.0, False)
    add("sync_session_start", [], [], [], 0.0, False)
    add("sync_session_start", 0, 0, 0, 0.0, False)
    add("sync_session_start", "x", None, None, 0.0, False)
    add("sync_session_start", 5, None, None, 0.0, False)
    add("sync_session_start", None, "x", None, 0.0, False)
    add("sync_session_start", None, None, "x", 0.0, False)
    add("sync_session_start", None, None, None, -1.0, False)
    add("sync_session_start", None, None, None, 0.0, True)
    add("sync_session_start", {"a": "b"}, None, None, 0.0, False)


def outputs() -> None:
    results: list[object] = [
        {},
        {"notices": []},
        {"notices": None},
        {"notices": ""},
        {"notices": 0},
        {"notices": False},
        {"notices": {}},
        {"notices": ["one"]},
        {"notices": ["one", "two"]},
        {"notices": ["line1\nline2", "line3"]},
        {"notices": ["é", "日本"]},
        {"notices": "abc"},
        {"notices": "a\nb"},
        {"notices": {"a": 1, "b": 2}},
        {"notices": {"7": "x"}},
        {"notices": [1]},
        {"notices": [1, "a"]},
        {"notices": ["a", 2]},
        {"notices": [None]},
        {"notices": [True]},
        {"notices": [{"a": 1}]},
        {"notices": [["x"]]},
        {"notices": 5},
        {"notices": 5.5},
        {"notices": True},
        {"notices": ["ok"], "other": 1},
        None,
        [],
        ["notices"],
        "notices",
        "x",
        5,
        True,
        {"notices": ["dup"], "vault": {"status": "up_to_date"}},
    ]
    for result in results:
        add("format_session_start_output", result)


def gates() -> None:
    payloads: list[object] = [
        None,
        {},
        {"invocationNum": 0},
        {"invocationNum": 1},
        {"invocationNum": -1},
        {"invocationNum": "1"},
        {"invocationNum": "0"},
        {"invocationNum": " 2 "},
        {"invocationNum": "1_0"},
        {"invocationNum": "0x10"},
        {"invocationNum": "abc"},
        {"invocationNum": ""},
        {"invocationNum": None},
        {"invocationNum": []},
        {"invocationNum": [1]},
        {"invocationNum": {}},
        {"invocationNum": 1.0},
        {"invocationNum": 1.5},
        {"invocationNum": -0.5},
        {"invocationNum": True},
        {"invocationNum": False},
        {"invocationNum": 1e300},
        {"invocationNum": 0, "conversationId": "c1"},
        {"invocationNum": 0, "conversationId": ""},
        {"invocationNum": 0, "conversationId": None},
        {"invocationNum": 0, "conversationId": 5},
        {"invocationNum": 0, "conversationId": " a "},
        {"invocationNum": 0, "conversationId": ["a"]},
        {"conversationId": "c1"},
        {"conversationId": ""},
        {"conversationId": 5},
        {"conversationId": None},
        {"conversationId": {"a": "b"}},
        {"conversationId": True},
        {"other": "x"},
        [],
        [1],
        ["invocationNum"],
        ["x"],
        "",
        "invocationNum",
        "x",
        0,
        5,
        1.5,
        True,
        False,
    ]
    for payload in payloads:
        add("check_startup_sync_gate", payload, "/target/a", 0.0, None, None)
    for target in ("", "x", "a b", "/target/a", "é/日本", 5, None, {"a": "b"}, ["x"]):
        add("check_startup_sync_gate", {}, target, 0.0, None, None)
    # A window-0 call writes a fresh stamp every time, so a positive-window
    # call right after it is deterministic whatever stamps were left behind.
    add("check_startup_sync_gate", {}, "/target/dedup0", 0.0, None, None)
    add("check_startup_sync_gate", {}, "/target/dedup0", 0.0, None, None)
    add("check_startup_sync_gate", {}, "/target/dedup3600", 0.0, None, None)
    add("check_startup_sync_gate", {}, "/target/dedup3600", 3600.0, None, None)
    add("check_startup_sync_gate", {}, "/target/cooldown", 0.0, None, None)
    add("check_startup_sync_gate", {"invocationNum": 0}, "/target/cooldown", 0.0, None, None)
    # Switching conversationId bypasses the cooldown.
    add(
        "check_startup_sync_gate",
        {"invocationNum": 0, "conversationId": "conv-b"},
        "/target/cooldown",
        0.0,
        None,
        None,
    )
    # A spoken cooldown in seconds bypasses env/default handling.
    add("check_startup_sync_gate", {}, "/target/cooldown2", 0.0, None, None)
    add(
        "check_startup_sync_gate",
        {"invocationNum": 0},
        "/target/cooldown2",
        0.0,
        3600.0,
        None,
    )
    # stamp_dir is a Path parameter: strings and other values raise TypeError.
    add("check_startup_sync_gate", {}, "/target/stamp", 0.0, None, "/tmp/stamps")
    add("check_startup_sync_gate", {}, "/target/stamp", 0.0, None, "relative/stamps")
    add("check_startup_sync_gate", {}, "/target/stamp", 0.0, None, 5)
    add("check_startup_sync_gate", {}, "/target/stamp", 0.0, None, {})
    add("check_startup_sync_gate", {}, "/target/stamp", 0.0, None, ["x"])
    add("check_startup_sync_gate", [], "x", 0.0, None, None)
    add("check_startup_sync_gate", {"invocationNum": 1}, "x", 0.0, None, None)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=None, help="unused; keep the interface")
    parser.add_argument("--record-home", default=None, help="unused; keep the interface")
    parser.parse_args()
    paths()
    sync_starts()
    outputs()
    gates()
    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
