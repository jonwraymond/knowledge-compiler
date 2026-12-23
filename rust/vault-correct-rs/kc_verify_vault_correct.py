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

"""Value-level parity checks for vault-correct-rs.

    python3 rust/vault-correct-rs/kc_verify_vault_correct.py

`cases.jsonl` records the content-only helpers and the string-path
`AttributeError` contracts. This script proves the real `Path` behavior side
by side: `find_vault_root`, reserved/instruction/historical classification,
candidate discovery, note classification, and `execute_vault_correction` with
dry-run previews and `--apply` on fresh vault copies (results plus the written
file tree).

Each side runs in a fresh subprocess with its own throwaway HOME and fixture
vault; both print one JSON object and every key must agree exactly after the
fixture root is replaced with `$HOME`.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path


def call(fn, *args, **kwargs):
    try:
        return {"ok": fn(*args, **kwargs)}
    except Exception as exc:  # noqa: BLE001 - the error text is the evidence
        return {"error": f"{type(exc).__name__}: {exc}"}


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def build_vault(v: Path) -> None:
    write(v / "GEMINI.md", "# Vault\n")
    write(v / "index.md", "# Index\n")
    write(
        v / "log.md",
        "# Operations Log\n\n## [2026-01-01] init | Repository Initialized\n"
        "- **Fact**: Initial state.\n",
    )
    write(
        v / "wiki" / "entities" / "Release Pattern.md",
        "---\ntitle: \"Release Pattern\"\ntype: pattern\nstatus: stable\n"
        "updated: 2020-01-01\ntags:\n  - release\n---\n# Release Pattern\n\n"
        "The old claim is still in the body.\n\n```bash\nold claim inside code\n```\n",
    )
    write(
        v / "wiki" / "concepts" / "Restatement One.md",
        "---\ntitle: \"Restatement One\"\ntype: concept\nstatus: stable\n"
        "updated: 2020-01-01\n---\n# Restatement One\n\n"
        "This note repeats the old claim in prose.\n\n"
        "The old claim also appears with a link [[Clean Note]] and URL "
        "https://example.com/old-claim.\n\n> [!NOTE]\n> The old claim in a callout.\n\n"
        "`old claim in inline code`\n\n```\nold claim in fenced code\n```\n",
    )
    write(
        v / "wiki" / "concepts" / "Restatement Code.md",
        "---\ntitle: \"Restatement Code\"\ntype: concept\nstatus: stable\n"
        "updated: 2020-01-01\n---\n# Restatement Code\n\n```text\nold claim\n```\n\n"
        "    old claim indented code\n",
    )
    write(
        v / "wiki" / "concepts" / "Clean Note.md",
        "---\ntitle: \"Clean Note\"\ntype: concept\nstatus: stable\n"
        "updated: 2020-01-01\n---\n# Clean Note\n\nNo stale text here.\n",
    )
    write(
        v / "wiki" / "concepts" / "Unclosed.md",
        "---\ntitle: \"Unclosed\"\ntype: concept\nstatus: stable\n"
        "updated: 2020-01-01\n---\n# Unclosed\n\nThe old claim is here.\n\n"
        "```text\nnever closed\n",
    )
    write(
        v / "wiki" / "concepts" / "Historical Dated.md",
        "---\ntitle: \"Historical Dated\"\ntype: concept\nstatus: stable\n---\n"
        "# Historical Dated\n\nThe old claim is recorded on 2024-01-02.\n",
    )
    write(
        v / "wiki" / "concepts" / "Deprecated Note.md",
        "---\ntitle: \"Deprecated Note\"\ntype: concept\nstatus: deprecated\n---\n"
        "# Deprecated Note\n\nThe old claim is deprecated.\n",
    )
    write(
        v / "wiki" / "sources" / "Source One.md",
        "---\ntitle: \"Source One\"\ntype: source\n---\n# Source One\n\n"
        "The old claim came from this source.\n",
    )
    write(
        v / "wiki" / "skill-impact.md",
        "---\ntitle: \"Skill Impact\"\ntype: synthesis\n---\n# Skill Impact\n",
    )
    write(v / "raw" / "note.md", "# Raw Note\n\nThe old claim is raw evidence.\n")
    write(v / "archive" / "old.md", "# Old Archive\n\nThe old claim is archived.\n")
    write(v / "rules" / "rule.md", "# Rule\n\nThe old claim is a rule.\n")
    write(
        v / "wiki" / "patterns" / "Wikilink Body.md",
        "---\ntitle: \"Wikilink Body\"\ntype: pattern\nstatus: stable\n"
        "updated: 2020-01-01\n---\n# Wikilink Body\n\n"
        "The old claim is inside [[old claim]] and an HTML comment <!-- old claim -->.\n",
    )
    write(
        v / "wiki" / "concepts" / "Linked.md",
        "---\ntitle: \"Linked\"\ntype: concept\nstatus: stable\n---\n# Linked\n\nold claim\n",
    )
    write(v / "wiki" / "concepts" / "Bad Link.md", "# Bad\n\nold claim\n")
    try:
        (v / "wiki" / "symlink.md").symlink_to(v / "wiki" / "concepts" / "Clean Note.md")
        (v / "wiki" / "symlinkdir").symlink_to(v / "wiki" / "concepts", target_is_directory=True)
    except OSError:
        pass


def build_fixture(home: Path) -> None:
    v = home / "vault"
    build_vault(v)
    shutil.copytree(v, home / "apply-basic")
    shutil.copytree(v, home / "apply-replacement")
    shutil.copytree(v, home / "apply-target")
    shutil.copytree(v, home / "apply-auto")
    write(home / "empty-vault" / "README.txt", "empty\n")


def tree_snapshot(root: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if path.is_file() and not path.is_symlink():
            out[rel] = path.read_text(encoding="utf-8", errors="replace")
        elif path.is_dir() and not path.is_symlink():
            out[rel + "/"] = "<dir>"
    return out


def norm(value, home: str):
    if isinstance(value, dict):
        return {k: norm(v, home) for k, v in value.items()}
    if isinstance(value, (set, frozenset)):
        return sorted((norm(v, home) for v in value), key=json.dumps)
    if isinstance(value, (list, tuple)):
        return [norm(v, home) for v in value]
    if isinstance(value, Path):
        return str(value).replace(home, "$HOME")
    if isinstance(value, str):
        return value.replace(home, "$HOME")
    return value


def run_side(side: str, repo: str) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    build_fixture(home)
    if side == "python":
        sys.path.insert(0, str(Path(repo) / "scripts"))
        import vault_correct as vc  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "vault-correct-rs" / "python"))
        import vault_correct_rs as vc  # type: ignore

    v = home / "vault"
    checks: dict[str, object] = {}

    checks["find_root_path"] = call(vc.find_vault_root, v)
    checks["find_root_str"] = call(vc.find_vault_root, str(v))
    checks["find_root_missing"] = call(vc.find_vault_root, home / "missing-vault")
    checks["parse"] = call(vc.parse_frontmatter, "---\ntitle: X\n---\nbody")
    checks["update_date"] = call(
        vc.update_frontmatter_date,
        "---\nupdated: 2020-01-01\n---\nbody",
        "2026-12-23",
    )

    reserved_cases = [
        v / "wiki" / "concepts" / "Restatement One.md",
        v / "index.md",
        v / "GEMINI.md",
        v / "rules" / "rule.md",
        v / "wiki" / "symlink.md",
        v / "wiki" / "symlinkdir" / "Clean Note.md",
        v / "wiki" / "concepts" / "Linked.md",
    ]
    for i, p in enumerate(reserved_cases):
        checks[f"reserved_{i}"] = call(vc.is_reserved_or_instruction_path, p, v)
    checks["reserved_outside"] = call(
        vc.is_reserved_or_instruction_path, home / "outside.md", v
    )
    checks["reserved_missing"] = call(
        vc.is_reserved_or_instruction_path, v / "wiki" / "nope.md", v
    )

    historical_cases = [
        v / "log.md",
        v / "wiki" / "skill-impact.md",
        v / "raw" / "note.md",
        v / "archive" / "old.md",
        v / "wiki" / "sources" / "Source One.md",
        v / "wiki" / "concepts" / "Historical Dated.md",
        v / "wiki" / "concepts" / "Deprecated Note.md",
        v / "wiki" / "concepts" / "Clean Note.md",
        v / "wiki" / "symlink.md",
    ]
    for i, p in enumerate(historical_cases):
        checks[f"historical_{i}"] = call(vc.is_historical_note, p, v, {})
    checks["historical_status"] = call(
        vc.is_historical_note,
        v / "wiki" / "concepts" / "Clean Note.md",
        v,
        {"status": "superseded"},
    )
    checks["historical_month"] = call(
        vc.is_historical_note,
        v / "wiki" / "concepts" / "Clean Note.md",
        v,
        {},
    )

    checks["candidates"] = call(vc.find_candidate_notes, v, ["old claim"])
    checks["candidates_exclude"] = call(
        vc.find_candidate_notes, v, ["old claim"], ["concepts"]
    )
    checks["candidates_empty"] = call(vc.find_candidate_notes, v, ["zzz-no-match"])
    checks["candidates_missing"] = call(
        vc.find_candidate_notes, home / "missing-vault", ["old claim"]
    )

    candidates = vc.find_candidate_notes(v, ["old claim"])
    checks["classify_target"] = call(
        vc.classify_notes,
        candidates,
        v,
        "Release Pattern",
        "old claim",
    )
    checks["classify_none"] = call(vc.classify_notes, candidates, v, None, "old claim")
    checks["classify_no_such"] = call(
        vc.classify_notes, candidates, v, "No Such Note", "old claim"
    )
    checks["classify_empty"] = call(vc.classify_notes, [], v, None, "old claim")

    checks["replace_release"] = call(
        vc.replace_restatements_with_link,
        (v / "wiki" / "concepts" / "Restatement One.md").read_text(encoding="utf-8"),
        ["old claim"],
        "Release Pattern",
    )
    checks["replace_code"] = call(
        vc.replace_restatements_with_link,
        "```\nold claim\n```\nThe old claim outside.\n",
        ["old claim"],
        "Release Pattern",
    )

    checks["dry_basic"] = call(
        vc.execute_vault_correction,
        v,
        "New claim is true.",
        "old claim",
        "Release Pattern",
        True,
        False,
        None,
        None,
    )
    checks["dry_replacement"] = call(
        vc.execute_vault_correction,
        v,
        "New claim is true.",
        "old claim",
        "Release Pattern",
        True,
        False,
        "Replaced stale.",
        False,
    )
    checks["dry_auto"] = call(
        vc.execute_vault_correction,
        v,
        "New claim is true.",
        "old claim",
        None,
        True,
        True,
        None,
        None,
    )
    checks["dry_target"] = call(
        vc.execute_vault_correction,
        v,
        "New claim is true.",
        "old claim",
        "Historical Dated",
        True,
        False,
        None,
        None,
    )
    checks["dry_index"] = call(
        vc.execute_vault_correction,
        v,
        "New claim is true.",
        "old claim",
        "index.md",
        True,
        False,
        None,
        None,
    )
    checks["dry_missing_vault"] = call(
        vc.execute_vault_correction,
        home / "missing-vault",
        "New claim is true.",
        "old claim",
    )
    checks["dry_empty_vault"] = call(
        vc.execute_vault_correction,
        home / "empty-vault",
        "New claim is true.",
        "old claim",
    )
    checks["dry_no_stale"] = call(
        vc.execute_vault_correction, v, "New claim is true."
    )

    for name, target, replacement, auto in [
        ("apply-basic", "Release Pattern", None, False),
        ("apply-replacement", "Release Pattern", "Replaced stale.", False),
        ("apply-target", "Restatement One", None, False),
        ("apply-auto", None, None, True),
    ]:
        root = home / name
        checks[f"{name}_result"] = call(
            vc.execute_vault_correction,
            root,
            "New claim is true.",
            "old claim",
            target,
            False,
            auto,
            replacement,
            True,
        )
        checks[f"{name}_tree"] = tree_snapshot(root)

    checks["apply_second_result"] = call(
        vc.execute_vault_correction,
        home / "apply-basic",
        "New claim is true.",
        "old claim",
        "Release Pattern",
        False,
        False,
        None,
        True,
    )
    checks["apply_second_tree"] = tree_snapshot(home / "apply-basic")
    return checks


def run_in_subprocess(side: str, repo: str) -> dict[str, object]:
    proc = subprocess.run(
        [sys.executable, __file__, "--side", side, "--repo", repo],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"{side} failed: {proc.stderr[-5000:]}")
    start = proc.stdout.find("{")
    return json.loads(proc.stdout[start:])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--side", choices=["python", "rust"])
    parser.add_argument("--repo", default=str(Path(__file__).resolve().parents[2]))
    args = parser.parse_args()
    if args.side:
        home = os.environ["HOME"]
        print(json.dumps(norm(run_side(args.side, args.repo), home), indent=2, ensure_ascii=False))
        return 0

    repo = args.repo
    results = {}
    for side in ("python", "rust"):
        home = Path(os.environ["HOME"])
        home.mkdir(parents=True, exist_ok=True)
        for child in list(home.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
        results[side] = run_in_subprocess(side, repo)

    checks: dict[str, bool] = {}
    for key in results["python"]:
        checks[key] = results["python"][key] == results["rust"][key]
    passed = sum(1 for v in checks.values() if v)
    for key, ok in checks.items():
        print(f"{'PASS' if ok else 'FAIL'} {key}")
        if not ok:
            print("  python:", json.dumps(results["python"][key], ensure_ascii=False)[:2000])
            print("  rust  :", json.dumps(results["rust"][key], ensure_ascii=False)[:2000])
    print(f"{passed}/{len(checks)} value checks agree")
    return 0 if passed == len(checks) else 1


if __name__ == "__main__":
    raise SystemExit(main())
