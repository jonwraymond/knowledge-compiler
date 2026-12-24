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

"""Value-level parity checks for analyze-trace-rs.

    python3 rust/analyze-trace-rs/kc_verify_analyze_trace.py

The recorded corpus passes fixture paths to `analyze_transcript` and compares
reports, but it cannot express: the proposal files' exact bytes and modes,
default error-log discovery (HOME / XDG_STATE_HOME / PLUGIN_DATA / `~/.gemini`
children), env vault guards, symlink guards, `SystemExit(1)` on missing inputs
(the recorder re-raises SystemExit), the hook redactor being active when
`hooks.log_tool_failure` is importable, and CRLF / invalid-UTF-8 inputs. This
script runs the Python original and the built Rust module against identical
throwaway trees and compares their outcomes exactly.

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
from contextlib import contextmanager
from pathlib import Path
from typing import Any, Iterator

REPO = Path(__file__).resolve().parent.parent.parent
ORIGINAL = REPO / "skills" / "wikiskill" / "scripts" / "analyze_trace.py"
RUST_PKG = REPO / "rust" / "analyze-trace-rs" / "python"
FIXTURES = REPO / "rust" / "analyze-trace-rs" / "fixtures"

ENV_KEYS = (
    "HOME",
    "XDG_STATE_HOME",
    "PLUGIN_DATA",
    "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
    "KC_DATA_DIR",
    "OBSIDIAN_VAULT_PATH",
    "KC_VAULT_PATH",
)

SIDE_ENV_NAMES = (
    "antigravity-executable-data-dir",
    "kc-data-dir",
    "obsidian-vault-path",
    "kc-vault-path",
)

CHECKS = 0
FAILURES: list[str] = []


def check(label: str, condition: bool, detail: str = "") -> None:
    global CHECKS
    CHECKS += 1
    if not condition:
        FAILURES.append(f"{label}: {detail}")


def load_original() -> Any:
    spec = importlib.util.spec_from_file_location("analyze_trace_original", ORIGINAL)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def load_rust() -> Any:
    sys.path.insert(0, str(RUST_PKG))
    import analyze_trace_rs  # type: ignore[import-not-found]

    return analyze_trace_rs


@contextmanager
def env_values(values: dict[str, str | None]) -> Iterator[None]:
    saved = {key: os.environ.get(key) for key in values}
    for key, value in values.items():
        if value is None:
            os.environ.pop(key, None)
        else:
            os.environ[key] = value
    try:
        yield
    finally:
        for key, value in saved.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value


def clear_side_env() -> dict[str, str | None]:
    return {key: None for key in ENV_KEYS}


def normalize(value: Any, subs: list[tuple[str, str]]) -> Any:
    if isinstance(value, str):
        for old, new in subs:
            value = value.replace(old, new)
        return value
    if isinstance(value, dict):
        return {normalize(k, subs): normalize(v, subs) for k, v in value.items()}
    if isinstance(value, list):
        return [normalize(v, subs) for v in value]
    if isinstance(value, tuple):
        return tuple(normalize(v, subs) for v in value)
    return value


def run_call(module: Any, args: list[Any], kwargs: dict[str, Any]) -> Any:
    try:
        value = module.analyze_transcript(*args, **kwargs)
    except BaseException as exc:  # the source raises SystemExit on missing inputs
        return {
            "raised": type(exc).__name__,
            "text": str(exc),
            "code": getattr(exc, "code", None),
        }
    return {"ok": value}


def compare(
    label: str,
    original: Any,
    rust: Any,
    args: list[Any],
    kwargs: dict[str, Any] | None = None,
    subs: list[tuple[str, str]] | None = None,
) -> tuple[Any, Any]:
    kwargs = kwargs or {}
    subs = subs or []
    py_result = normalize(run_call(original, args, kwargs), subs)
    rs_result = normalize(run_call(rust, args, kwargs), subs)
    if py_result != rs_result:
        detail = f"python={py_result!r:.600} rust={rs_result!r:.600}"
    else:
        detail = ""
    check(label, py_result == rs_result, detail)
    return py_result, rs_result


def proposal_files(out_dir: Path) -> list[str]:
    if not out_dir.is_dir():
        return ["<missing>"]
    return sorted(p.name for p in out_dir.iterdir())


def compare_proposal_dirs(
    label: str, py_out: Path, rs_out: Path, claimed: Path
) -> None:
    check(
        f"{label} dir mode",
        stat.S_IMODE(claimed.stat().st_mode) == 0o700,
        oct(stat.S_IMODE(claimed.stat().st_mode)),
    )
    check(
        f"{label} file list",
        proposal_files(py_out) == proposal_files(rs_out) == ["latest_proposals.json", "latest_proposals.md"],
        f"{proposal_files(py_out)} vs {proposal_files(rs_out)}",
    )
    for name in ("latest_proposals.json", "latest_proposals.md"):
        py_file = py_out / name
        rs_file = rs_out / name
        if not (py_file.is_file() and rs_file.is_file()):
            check(f"{label} {name} exists", False, "missing proposal file")
            continue
        check(
            f"{label} {name} bytes",
            py_file.read_bytes() == rs_file.read_bytes(),
            "proposal file bytes differ",
        )
        check(
            f"{label} {name} mode",
            stat.S_IMODE(rs_file.stat().st_mode) == 0o600,
            oct(stat.S_IMODE(rs_file.stat().st_mode)),
        )
    leftover = [p.name for p in rs_out.iterdir() if p.name.endswith(".tmp")]
    check(f"{label} no temp leftovers", not leftover, str(leftover))


def compare_proposals(label: str, original: Any, rust: Any, tree: Path, spec: dict[str, Any]) -> None:
    kind = spec.get("kind", "proposal_dir")
    if kind == "default":
        clean = clear_side_env()
        py_home = tree / f"home-py-{label}"
        rs_home = tree / f"home-rs-{label}"
        py_home.mkdir()
        rs_home.mkdir()
        with env_values({**clean, "HOME": str(py_home)}):
            py_res = normalize(run_call(original, spec["args"], {"propose": True}),
                               [(str(py_home), "<HOME>"), (str(tree), "<TREE>")])
        with env_values({**clean, "HOME": str(rs_home)}):
            rs_res = normalize(run_call(rust, spec["args"], {"propose": True}),
                               [(str(rs_home), "<HOME>"), (str(tree), "<TREE>")])
        check(f"{label} report", py_res == rs_res,
              f"python={py_res!r:.600} rust={rs_res!r:.600}")
        py_out = py_home / ".local" / "share" / "knowledge-compiler" / "proposals"
        rs_out = rs_home / ".local" / "share" / "knowledge-compiler" / "proposals"
        compare_proposal_dirs(label, py_out, rs_out, rs_out)
        return
    py_dir = tree / f"py-{label}"
    rs_dir = tree / f"rs-{label}"
    subs = [(str(py_dir), "<OUT>"), (str(rs_dir), "<OUT>")]
    py_res = normalize(
        run_call(original, spec["args"], {"propose": True, "proposal_dir": str(py_dir)}), subs
    )
    rs_res = normalize(
        run_call(rust, spec["args"], {"propose": True, "proposal_dir": str(rs_dir)}), subs
    )
    check(f"{label} report", py_res == rs_res,
          f"python={py_res!r:.600} rust={rs_res!r:.600}")
    compare_proposal_dirs(label, py_dir, rs_dir, rs_dir)


def build_tree(root: Path) -> dict[str, Any]:
    home = root / "home"
    home.mkdir()
    tree: dict[str, Any] = {"root": root, "home": home}

    # Symlink and vault fixtures.
    (root / "real-props").mkdir()
    (root / "real-parent").mkdir()
    (root / "symlink-props").symlink_to(root / "real-props")
    (root / "symlink-parent").symlink_to(root / "real-parent")
    (root / "props-linked").mkdir()
    (root / "linked-target.json").write_text("{}\n", encoding="utf-8")
    (root / "props-linked" / "latest_proposals.json").symlink_to(root / "linked-target.json")
    (root / "fake-vault" / "wiki").mkdir(parents=True)
    (root / "fake-vault" / "index.md").write_text("# Index\n", encoding="utf-8")
    (root / "afile").write_text("x\n", encoding="utf-8")
    return tree


def base_subs(tree: dict[str, Any], extra: list[tuple[str, str]] | None = None) -> list[tuple[str, str]]:
    subs = [(str(tree["home"]), "<HOME>"), (str(tree["root"]), "<TREE>")]
    return subs + (extra or [])


def fixture_checks(tree: Path, original: Any, rust: Any, env: dict[str, str | None]) -> dict[str, Any]:
    data = build_tree(tree)
    subs = base_subs(data)
    with env_values(env):
        fixtures = {
            "basic": str(FIXTURES / "transcript_basic.jsonl"),
            "empty": str(FIXTURES / "transcript_empty.jsonl"),
            "invalid": str(FIXTURES / "transcript_invalid.jsonl"),
            "bad-tools": str(FIXTURES / "transcript_bad_toolcalls.jsonl"),
            "many": str(FIXTURES / "transcript_many.jsonl"),
            "none": None,
        }
        errs = {
            "err-basic": str(FIXTURES / "error_traces_basic.jsonl"),
            "err-many": str(FIXTURES / "error_traces_many.jsonl"),
            "none": None,
        }
        cases = [
            ("no-args", [], {}),
            ("explicit-none", [None, None], {}),
            ("basic", [fixtures["basic"]], {}),
            ("basic-none", [fixtures["basic"], None], {}),
            ("empty", [fixtures["empty"]], {}),
            ("invalid", [fixtures["invalid"]], {}),
            ("bad-tools", [fixtures["bad-tools"]], {}),
            ("err-only", [None, errs["err-basic"]], {}),
            ("basic-err", [fixtures["basic"], errs["err-basic"]], {}),
            ("invalid-err", [fixtures["invalid"], errs["err-basic"]], {}),
            ("basic-errmany", [fixtures["basic"], errs["err-many"]], {}),
            ("many-none", [fixtures["many"]], {}),
            ("many-err", [fixtures["many"], errs["err-many"]], {}),
            ("none-errmany", [None, errs["err-many"]], {}),
            ("transcript-missing", [str(FIXTURES / "missing.jsonl")], {}),
            ("errlog-missing", [None, str(FIXTURES / "missing_traces.jsonl")], {}),
            ("transcript-dict", [{"a": 1}], {}),
            ("transcript-int", [5], {}),
            ("transcript-list", [["x"]], {}),
            ("transcript-bool", [True], {}),
            ("errlog-dict", [fixtures["basic"], {"a": 1}], {}),
            ("errlog-int", [fixtures["basic"], 5], {}),
            ("errlog-list", [fixtures["basic"], ["x"]], {}),
            ("propose-without-dir", [fixtures["basic"], errs["err-basic"]], {"propose": True}),
            ("propose-protected-skill", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "SKILL.md")}),
            ("propose-protected-agents", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "dir" / "Agents.md")}),
            ("propose-protected-gemini", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "GEMINI.md")}),
            ("propose-protected-claude", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "Claude.md")}),
            ("propose-wiki", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "wiki" / "props")}),
            ("propose-wiki-mixed", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "x" / "Wiki" / "y")}),
            ("propose-symlink", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "symlink-props")}),
            ("propose-symlink-ancestor", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "symlink-props" / "sub")}),
            ("propose-vault-root", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "fake-vault" / "proposals")}),
            ("propose-symlink-target", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "props-linked")}),
            ("propose-symlink-parent", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "symlink-parent" / "child")}),
            ("propose-file-exists", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": str(data["root"] / "afile")}),
            ("propose-dir-int", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": 5}),
            ("propose-dir-dict", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": {"a": 1}}),
            ("propose-dir-list", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": []}),
            ("propose-dir-bool", [fixtures["basic"], errs["err-basic"]],
             {"propose": True, "proposal_dir": True}),
        ]
        for label, args, kwargs in cases:
            compare(f"fixture {label}", original, rust, args, kwargs, subs)

        compare_proposals("props-basic", original, rust, data["root"], {
            "args": [fixtures["basic"], errs["err-basic"]],
        })
        compare_proposals("props-many", original, rust, data["root"], {
            "args": [fixtures["many"], errs["err-many"]],
        })
        compare_proposals("props-none-err", original, rust, data["root"], {
            "args": [fixtures["basic"], None],
        })
        compare_proposals("props-default-dir", original, rust, data["root"], {
            "args": [fixtures["basic"], errs["err-basic"]],
            "kind": "default",
        })
        # Writing twice over an existing out dir is idempotent.
        existing = data["root"] / "props-existing"
        existing.mkdir(mode=0o755)
        (existing / "unrelated.txt").write_text("keep\n", encoding="utf-8")
        compare_proposals("props-existing", original, rust, data["root"], {
            "args": [fixtures["basic"]],
        })
        (data["root"] / "props-existing").rename(data["root"] / "props-existing.setup")
    return data


def default_log_checks(tree: Path, original: Any, rust: Any) -> None:
    # Each scenario gets a fresh HOME and explicitly cleared side env.
    scenarios: list[tuple[str, dict[str, str | None], Any]] = []

    def setup(name: str, env: dict[str, str | None], files: Any) -> None:
        home = tree / name
        home.mkdir()
        if files is not None:
            files(home)
        clean = clear_side_env()
        clean["HOME"] = str(home)
        clean.update({k: v.replace("<HOME>", str(home)) if v else v for k, v in env.items()})
        scenarios.append((name, clean, None))

    def write_log(path: Path, records: list[dict[str, Any]]) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("".join(json.dumps(r) + "\n" for r in records), encoding="utf-8")

    def share(h):
        return h / ".local" / "share" / "knowledge-compiler" / "logs" / "error_traces.jsonl"

    def state(h):
        return h / ".local" / "state" / "knowledge-compiler" / "logs" / "error_traces.jsonl"

    setup("home-local-share", {}, lambda h: write_log(share(h), [{"tool_name": "a", "error": "one"}]))
    setup("home-local-share-and-state", {}, lambda h: (
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
        write_log(state(h), [{"tool_name": "b", "error": "state"}]),
    ))
    setup("home-local-state-only", {}, lambda h: write_log(state(h), [{"tool_name": "b", "error": "state"}]))
    setup("home-xdg", {"XDG_STATE_HOME": "<HOME>/xdg"}, lambda h: (
        write_log(h / "xdg" / "knowledge-compiler" / "logs" / "error_traces.jsonl",
                  [{"tool_name": "x", "error": "xdg"}]),
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
    ))
    setup("home-xdg-missing-file", {"XDG_STATE_HOME": "<HOME>/xdg"}, lambda h: (
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
    ))
    setup("home-xdg-blank", {"XDG_STATE_HOME": "   ", "PLUGIN_DATA": "<HOME>/pd"}, lambda h: (
        write_log(h / "pd" / "logs" / "error_traces.jsonl", [{"tool_name": "p", "error": "pd"}]),
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
    ))
    setup("home-plugin-data", {"PLUGIN_DATA": "<HOME>/pd", "KC_DATA_DIR": "<HOME>/kc"}, lambda h: (
        write_log(h / "pd" / "logs" / "error_traces.jsonl", [{"tool_name": "p", "error": "pd"}]),
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
    ))
    setup("home-antigravity-data", {"ANTIGRAVITY_EXECUTABLE_DATA_DIR": "<HOME>/ag",
                                    "KC_DATA_DIR": "<HOME>/kc"}, lambda h: (
        write_log(h / "ag" / "logs" / "error_traces.jsonl", [{"tool_name": "g", "error": "ag"}]),
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
    ))
    setup("home-kc-data", {"KC_DATA_DIR": "<HOME>/kc"}, lambda h: (
        write_log(h / "kc" / "logs" / "error_traces.jsonl", [{"tool_name": "k", "error": "kc"}]),
        write_log(share(h), [{"tool_name": "a", "error": "share"}]),
    ))
    setup("home-plugin-empty", {"PLUGIN_DATA": "", "KC_DATA_DIR": "<HOME>/kc"}, lambda h: (
        write_log(h / "kc" / "logs" / "error_traces.jsonl", [{"tool_name": "k", "error": "kc"}]),
    ))

    def gemini_fixture(h: Path) -> None:
        root = h / ".gemini"
        for child in ("old", "new", "link"):
            (root / child / "plugin_data" / "knowledge-compiler" / "logs").mkdir(parents=True)
        write_log(root / "old" / "plugin_data" / "knowledge-compiler" / "logs" / "error_traces.jsonl",
                  [{"tool_name": "o", "error": "old"}])
        write_log(root / "new" / "plugin_data" / "knowledge-compiler" / "logs" / "error_traces.jsonl",
                  [{"tool_name": "n", "error": "new"}])
        # Symlinked child is skipped even though its target holds a log.
        shutil.rmtree(root / "link")
        (root / "link").symlink_to(root / "old")
        os.utime(root / "old" / "plugin_data" / "knowledge-compiler" / "logs" / "error_traces.jsonl",
                 (1_600_000_000, 1_600_000_000))
        os.utime(root / "new" / "plugin_data" / "knowledge-compiler" / "logs" / "error_traces.jsonl",
                 (1_700_000_000, 1_700_000_000))
        # A non-directory child is ignored.
        (root / "plain.txt").write_text("x\n", encoding="utf-8")
        # A symlinked error_traces.jsonl file inside a child is ignored too.
        (root / "other" / "plugin_data" / "knowledge-compiler" / "logs").mkdir(parents=True)
        (root / "other" / "plugin_data" / "knowledge-compiler" / "logs" / "error_traces.jsonl").symlink_to(
            root / "old" / "plugin_data" / "knowledge-compiler" / "logs" / "error_traces.jsonl"
        )
        write_log(share(h), [{"tool_name": "a", "error": "share"}])

    setup("home-gemini-newest", {}, gemini_fixture)

    def gemini_only(h: Path) -> None:
        root = h / ".gemini" / "one" / "plugin_data" / "knowledge-compiler" / "logs"
        root.mkdir(parents=True)
        write_log(root / "error_traces.jsonl", [{"tool_name": "g", "error": "only"}])

    setup("home-gemini-only", {}, gemini_only)
    setup("home-none", {}, None)

    for name, clean_env, _ in scenarios:
        with env_values(clean_env):
            # default error log with a transcript present and absent
            compare(f"default {name} transcript", original, rust,
                    [str(FIXTURES / "transcript_basic.jsonl"), None], {}, [])
            compare(f"default {name} no-transcript", original, rust, [None, None], {}, [])
            compare(f"default {name} explicit-overrides", original, rust,
                    [None, str(FIXTURES / "error_traces_basic.jsonl")], {}, [])


def env_guard_checks(tree: Path, original: Any, rust: Any) -> None:
    home = tree / "guard-home"
    home.mkdir()
    vault = tree / "guard-vault"
    (vault / "notes").mkdir(parents=True)
    subs = base_subs({"home": home, "root": tree})
    for key in ("OBSIDIAN_VAULT_PATH", "KC_VAULT_PATH"):
        clean = clear_side_env()
        clean["HOME"] = str(home)
        clean[key] = str(vault)
        with env_values(clean):
            compare(f"guard {key} inside", original, rust,
                    [str(FIXTURES / "transcript_basic.jsonl"), None],
                    {"propose": True, "proposal_dir": str(vault / "proposals")}, subs)
            compare(f"guard {key} exact", original, rust,
                    [str(FIXTURES / "transcript_basic.jsonl"), None],
                    {"propose": True, "proposal_dir": str(vault)}, subs)
            compare(f"guard {key} outside", original, rust,
                    [str(FIXTURES / "transcript_basic.jsonl"), None],
                    {"propose": True, "proposal_dir": str(tree / "elsewhere" / "props")}, subs)


def write_synthetic(root: Path) -> dict[str, Path]:
    root.mkdir(parents=True, exist_ok=True)
    records: list[str] = []
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR",
                               "content": "Authorization: Bearer dummy.token-value-123456"}))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR",
                               "content": "mail user@example.com and token=abc123"}))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR",
                               "content": "password: hunter2 --token whatever"}))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR",
                               "content": "'API_KEY': 'secret-value'"}, ensure_ascii=False))
    records.append(json.dumps({"type": "USER_INPUT", "source": "USER_EXPLICIT",
                               "content": "failed café ☕ <SYSTEM_MESSAGE> nothing"}))
    records.append(json.dumps({"type": "USER_INPUT", "source": "USER_EXPLICIT",
                               "content": "no, don’t use api-key=zzz"}, ensure_ascii=False))
    records.append(json.dumps({"type": "USER_INPUT", "source": None,
                               "content": "It isn’t working; wrong result"}, ensure_ascii=False))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR",
                               "content": "x" * 500}))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR", "content": 1e-7,
                               "step_index": 1e16, "created_at": 12345678901234567890}))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ERROR",
                               "content": "line\nwith\ttabs\r\nand 123",
                               "step_index": {"a": 1}, "created_at": [1, 2]}))
    records.append(json.dumps({"type": "TOOL_CALL", "status": "ok", "content": "plain",
                               "tool_calls": {"a": {"toolAction": "x"}}}))
    records.append(json.dumps({"type": "OTHER", "content": "nothing to see"}))
    records.append("  ")
    records.append(json.dumps({"content": "no type"}))
    (root / "synth.jsonl").write_text("\n".join(records) + "\n", encoding="utf-8")

    # CRLF and lone-CR newlines plus a UTF-8 BOM and invalid bytes.
    crlf = (
        '{"type":"TOOL_CALL","status":"ERROR","content":"crlf failed"}\r\n'
        '{"type":"USER_INPUT","source":"USER_EXPLICIT","content":"works now"}\r'
        '{"type":"TOOL_CALL","status":"ERROR","content":"lone cr failed"}\r\n'
    ).encode("utf-8")
    (root / "crlf.jsonl").write_bytes(crlf)

    bad = b"\xef\xbb\xbf" + json.dumps({"type": "TOOL_CALL", "status": "ERROR", "content": "bom"}).encode()
    bad += b"\n" + b'{"type":"TOOL_CALL","status":"ERROR","content":"bad \xff\xfe bytes"}\n'
    bad += b'{"type":"USER_INPUT","source":"USER_EXPLICIT","content":"bad \xc3\x28 failed"}\n'
    (root / "encoding.jsonl").write_bytes(bad)

    errors = root / "err.jsonl"
    errors.write_text(
        json.dumps({"tool_name": "bash", "error": "mail user@example.com failed",
                    "timestamp": 1e-5, "step_index": 1e16,
                    "conversation_id": 12345678901234567890, "harness": False}) + "\n"
        + json.dumps({"tool_name": {"name": "run"}, "error": "unicode café ☕", "harness": "café"},
                     ensure_ascii=False) + "\n"
        + json.dumps({"tool_name": None, "error": "Authorization: Bearer dummy.token-value-123456"}) + "\n"
        + json.dumps({"tool_name": "bash", "error": "password: hunter2", "step_index": None}) + "\n"
        + json.dumps({"tool_name": "Bash", "error": "mail user@example.com failed"}) + "\n",
        encoding="utf-8",
    )
    return {"synth": root / "synth.jsonl", "crlf": root / "crlf.jsonl",
            "encoding": root / "encoding.jsonl", "errors": errors}


def synthetic_checks(tree: Path, original: Any, rust: Any) -> None:
    root = tree / "synthetic"
    files = write_synthetic(root)
    home = tree / "synth-home"
    home.mkdir()
    clean = clear_side_env()
    clean["HOME"] = str(home)
    subs = base_subs({"home": home, "root": tree})
    with env_values(clean):
        for key, path in files.items():
            compare(f"synthetic {key}", original, rust,
                    [str(path), str(files["errors"])], {}, subs)
            compare(f"synthetic {key}-noerr", original, rust, [str(path)], {}, subs)
        compare_proposals("props-synthetic", original, rust, tree, {
            "args": [str(files["synth"]), str(files["errors"])],
        })
        py_out, rs_out = tree / "py-synth-enc", tree / "rs-synth-enc"
        compare("synthetic encoding report", original, rust,
                [str(files["encoding"]), str(files["errors"])],
                {"propose": True, "proposal_dir": str(py_out)},
                subs + [(str(py_out), "<OUT>")])
        compare("synthetic encoding report rust", original, rust,
                [str(files["encoding"]), str(files["errors"])],
                {"propose": True, "proposal_dir": str(rs_out)},
                subs + [(str(rs_out), "<OUT>")])
        check("synthetic encoding proposals equal",
              (py_out / "latest_proposals.json").read_bytes()
              == (rs_out / "latest_proposals.json").read_bytes()
              if (py_out / "latest_proposals.json").is_file()
              and (rs_out / "latest_proposals.json").is_file() else False,
              "proposal json differs")
        check("synthetic encoding markdown equal",
              (py_out / "latest_proposals.md").read_bytes()
              == (rs_out / "latest_proposals.md").read_bytes()
              if (py_out / "latest_proposals.md").is_file()
              and (rs_out / "latest_proposals.md").is_file() else False,
              "proposal markdown differs")


def hook_child(mode: str, workdir: Path) -> int:
    """Run both sides with the hook redactor importable from `sys.path`."""
    if mode == "scripts":
        sys.path.insert(0, str(REPO / "scripts"))
    else:
        sys.path.insert(0, str(REPO))
    original = load_original()
    rust = load_rust()
    active = original._hook_redact_secrets is not None
    print(f"HOOK_ACTIVE={active}")
    root = workdir / f"hook-{mode}"
    root.mkdir(parents=True, exist_ok=True)
    home = root / "home"
    home.mkdir()
    clean = clear_side_env()
    clean["HOME"] = str(home)
    subs = base_subs({"home": home, "root": root})
    with env_values(clean):
        py_out, rs_out = root / "py-props", root / "rs-props"
        py_res = normalize(run_call(original, [str(FIXTURES / "transcript_basic.jsonl"),
                                               str(FIXTURES / "error_traces_basic.jsonl")],
                                    {"propose": True, "proposal_dir": str(py_out)}),
                           [(str(py_out), "<OUT>")] + subs)
        rs_res = normalize(run_call(rust, [str(FIXTURES / "transcript_basic.jsonl"),
                                          str(FIXTURES / "error_traces_basic.jsonl")],
                                   {"propose": True, "proposal_dir": str(rs_out)}),
                           [(str(rs_out), "<OUT>")] + subs)
        if py_res != rs_res:
            print("MISMATCH report")
            return 1
        for name in ("latest_proposals.json", "latest_proposals.md"):
            if (py_out / name).read_bytes() != (rs_out / name).read_bytes():
                print(f"MISMATCH {name}")
                return 1
    print("AGREE")
    return 0


def hook_checks(tree: Path) -> None:
    for mode in ("scripts", "repo"):
        env = {**os.environ}
        env["PYTHONPATH"] = str(REPO / "scripts") if mode == "scripts" else str(REPO)
        proc = subprocess.run(
            [sys.executable, str(Path(__file__).resolve()), "--hook-child", mode,
             "--workdir", str(tree)],
            cwd=str(REPO), capture_output=True, text=True, env=env, timeout=120,
        )
        check(f"hook mode {mode}", proc.returncode == 0 and "HOOK_ACTIVE=True" in proc.stdout
              and "AGREE" in proc.stdout,
              f"rc={proc.returncode} out={proc.stdout[-200:]} err={proc.stderr[-300:]}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--hook-child", choices=("scripts", "repo"), default=None)
    parser.add_argument("--workdir", default=None)
    parser.add_argument("--keep", action="store_true")
    opts = parser.parse_args()
    if opts.hook_child is not None:
        assert opts.workdir is not None
        return hook_child(opts.hook_child, Path(opts.workdir))

    original = load_original()
    rust = load_rust()
    tmp = Path(tempfile.mkdtemp(prefix=".kc-verify-", dir=str(REPO / "rust" / "analyze-trace-rs")))
    try:
        tree = tmp / "fixtures"
        tree.mkdir()
        clean = clear_side_env()
        clean["HOME"] = str(tree / "fixture-home")
        (tree / "fixture-home").mkdir()
        fixture_checks(tree, original, rust, clean)
        default_log_checks(tree, original, rust)
        env_guard_checks(tree, original, rust)
        synthetic_checks(tree, original, rust)
        hook_checks(tree)
    finally:
        if not opts.keep:
            shutil.rmtree(tmp, ignore_errors=True)
        else:
            print(f"kept {tmp}")

    if FAILURES:
        for failure in FAILURES[:20]:
            print(f"FAIL {failure}")
        print(f"FAIL: {len(FAILURES)} of {CHECKS} checks disagree")
        return 1
    print(f"PASS: {CHECKS} checks agree")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
