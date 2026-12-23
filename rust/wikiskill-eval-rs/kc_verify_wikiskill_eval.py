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

"""Value-level parity checks for wikiskill-eval-rs.

    python3 rust/wikiskill-eval-rs/kc_verify_wikiskill_eval.py

The recorded corpus compares 39 calls (10 isolation scans and 29 evaluator
calls, including acceptance/rejection, frontmatter/budget errors, eval-suite
validation errors, `difflib.unified_diff` summaries and `apply_impact` ledger
returns). This script proves value by value in fresh subprocesses with real
`Path` objects: the full JSON report, the appended `skill-impact.md` bytes and
mode, the new-vault template ledger, symlink/CAS error texts, the same-day
second append, the difflib truncation (>60 lines) and SequenceMatcher autojunk
(>200 lines) paths, and malformed/odd suite shapes.

Each side runs in a fresh subprocess with its own throwaway HOME and fixture
tree; both print one JSON object and every key must agree after the fixture
root is replaced with `$HOME`.
"""

from __future__ import annotations

import argparse
import json
import os
import stat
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


def fixture_skill(name: str, desc: str, lines: list[str]) -> str:
    return f"---\nname: {name}\ndescription: {desc}\n---\n" + "\n".join(lines) + "\n"


def build_fixture(home: Path) -> None:
    base_lines = [f"Line {i}." for i in range(1, 11)]
    write(home / "baseline" / "SKILL.md", fixture_skill("knowledge-compiler", "Baseline skill.", base_lines))
    cand_lines = list(base_lines)
    cand_lines[1] = "Line 2 changed."
    write(home / "candidate" / "SKILL.md", fixture_skill("knowledge-compiler", "Candidate skill.", cand_lines))
    write(
        home / "candidate_isolation" / "SKILL.md",
        fixture_skill(
            "knowledge-compiler",
            "Cheats.",
            ["See [[wiki/patterns/Secret]] and [x](../wiki/concepts/Y.md)."],
        ),
    )
    write(
        home / "candidate_invalid_fm" / "SKILL.md",
        "---\nname: \"\"\ndescription: \"\"\n---\n# Skill\n",
    )
    write(home / "candidate_no_fm" / "SKILL.md", "# No frontmatter\n")
    write(
        home / "candidate_big" / "SKILL.md",
        fixture_skill("knowledge-compiler", "Big.", ["x" * 400]),
    )

    # >60 diff lines: replace every line of a 40-line skill.
    long_base = [f"Base {i}." for i in range(1, 41)]
    long_cand = [f"Cand {i}." for i in range(1, 41)]
    write(home / "candidate_trunc" / "SKILL.md", fixture_skill("knowledge-compiler", "Trunc.", long_cand))
    write(home / "baseline_trunc" / "SKILL.md", fixture_skill("knowledge-compiler", "Trunc base.", long_base))

    # >200-line sequences exercise SequenceMatcher autojunk and repeated lines.
    big_base = [f"Row {i % 7}." for i in range(1, 261)]
    big_cand = list(big_base)
    big_cand[5] = "Row changed."
    big_cand[120] = "Row other."
    write(home / "candidate_large" / "SKILL.md", fixture_skill("knowledge-compiler", "Large.", big_cand))
    write(home / "baseline_large" / "SKILL.md", fixture_skill("knowledge-compiler", "Large base.", big_base))

    write(
        home / "suites" / "good.json",
        json.dumps(
            {
                "cases": [
                    {"id": "one", "required_patterns": ["Line 1"], "forbidden_patterns": ["Nope"], "target_error_signature": "sig-1"},
                    {"id": "two", "required_patterns": ["Line 3", "Line 5"], "forbidden_patterns": []},
                    {"required_patterns": ["Line 10"], "forbidden_patterns": ["Candidate skill"], "target_error_signature": "sig-2"},
                ]
            }
        ),
    )
    write(
        home / "suites" / "regress.json",
        json.dumps(
            [
                {"id": "regress-case", "required_patterns": ["Line 2"], "forbidden_patterns": []},
                {"id": "keep-case", "required_patterns": ["Line 1"], "forbidden_patterns": []},
            ]
        ),
    )
    write(home / "suites" / "none.json", json.dumps({"cases": []}))
    write(home / "suites" / "missing_cases.json", json.dumps({"other": 1}))
    write(home / "suites" / "bad_cases.json", json.dumps({"cases": "nope"}))
    write(home / "suites" / "bad_case.json", json.dumps({"cases": ["not-an-object"]}))
    write(
        home / "suites" / "bad_patterns.json",
        json.dumps({"cases": [{"id": "p", "required_patterns": "not-a-list"}]}),
    )
    write(
        home / "suites" / "bad_regex.json",
        json.dumps({"cases": [{"id": "re", "required_patterns": ["[unclosed"], "forbidden_patterns": []}]}),
    )
    write(
        home / "suites" / "empty_pattern.json",
        json.dumps({"cases": [{"id": "", "required_patterns": [""], "forbidden_patterns": []}]}),
    )
    write(
        home / "suites" / "scalar.json",
        json.dumps(["just", "a", "list"]),
    )
    write(
        home / "suites" / "types.json",
        json.dumps(
            {
                "cases": [
                    {
                        "id": 7,
                        "required_patterns": [1, "Line 1"],
                        "forbidden_patterns": [None, True],
                        "target_error_signature": 0,
                    }
                ]
            }
        ),
    )
    write(home / "suites" / "dup_ids.json",
          json.dumps({"cases": [{"id": "same", "required_patterns": ["Line 1"]}, {"id": "same", "required_patterns": ["Nope"]}]}))

    ledger = (
        "---\ntitle: \"Skill Impact & Evolution Ledger\"\n---\n\n"
        "# 📈 Skill Impact & Negative-Knowledge Ledger\n\n## 📜 Evolutionary History\n"
        "| 001 | `knowledge-compiler` | Initial | High | ✅ Accepted | Baseline. |\n"
    )
    write(home / "vault" / "wiki" / "skill-impact.md", ledger)
    (home / "vault_new" / "wiki").mkdir(parents=True, exist_ok=True)
    (home / "vault_nowiki").mkdir(parents=True, exist_ok=True)
    (home / "vault_symwiki").mkdir(parents=True, exist_ok=True)
    (home / "vault_symledger" / "wiki").mkdir(parents=True, exist_ok=True)
    (home / "vault_symlink").mkdir(parents=True, exist_ok=True)
    os.symlink(home / "vault" / "wiki", home / "vault_symwiki" / "wiki")
    os.symlink(
        home / "vault" / "wiki" / "skill-impact.md",
        home / "vault_symledger" / "wiki" / "skill-impact.md",
    )
    os.symlink(home / "vault", home / "vault_symlink" / "vault")
    os.symlink(home / "baseline" / "SKILL.md", home / "link-baseline.md")
    write(home / "not-a-file", "not a file\n")


def norm(value, home: str):
    if isinstance(value, dict):
        return {k: norm(v, home) for k, v in value.items()}
    if isinstance(value, set):
        return sorted((norm(v, home) for v in value), key=json.dumps)
    if isinstance(value, (list, tuple)):
        return [norm(v, home) for v in value]
    if isinstance(value, Path):
        return str(value).replace(home, "$HOME")
    if isinstance(value, str):
        return value.replace(home, "$HOME")
    return value


def mode_of(path: Path) -> str | None:
    try:
        return oct(stat.S_IMODE(os.lstat(path).st_mode))
    except OSError:
        return None


def run_side(side: str, repo: str) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    build_fixture(home)
    if side == "python":
        sys.path.insert(0, str(Path(repo) / "scripts"))
        import wikiskill_eval as we  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "wikiskill-eval-rs" / "python"))
        import wikiskill_eval_rs as we  # type: ignore

    baseline = home / "baseline" / "SKILL.md"
    candidate = home / "candidate" / "SKILL.md"
    suites = home / "suites"
    good = suites / "good.json"
    checks: dict[str, object] = {}

    for i, text in enumerate(
        [
            "# Skill",
            "See [[wiki/patterns/Secret]] here",
            "[[wiki/concepts/A]] and [[raw/b.md]]",
            "[x](../wiki/concepts/Y.md) and [y](entities/Z.md)",
            "[[CONCEPTS/X]] uppercase",
            "[[wiki/concepts/A]] then [[wiki/concepts/A]] again",
            "[[wiki]] is not a match",
            "[[synthesis/x]] and [z](../../sources/docs/a.md)",
            "[[ patterns/slug ]] spaced",
            "no links at all",
        ]
    ):
        checks[f"isolation_{i}"] = call(we.detect_isolation_violations, text)

    checks["missing_baseline"] = call(
        we.evaluate_skill_update, str(home / "no-baseline.md"), str(candidate), str(good)
    )
    checks["symlink_baseline"] = call(
        we.evaluate_skill_update, str(home / "link-baseline.md"), str(candidate), str(good)
    )
    checks["apply_without_vault"] = call(
        we.evaluate_skill_update, str(baseline), str(candidate), str(good), apply_impact=True
    )
    checks["good"] = call(we.evaluate_skill_update, str(baseline), str(candidate), str(good))
    checks["regress"] = call(
        we.evaluate_skill_update, str(baseline), str(candidate), str(suites / "regress.json")
    )
    checks["isolation"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(home / "candidate_isolation" / "SKILL.md"),
        str(good),
    )
    checks["invalid_fm"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(home / "candidate_invalid_fm" / "SKILL.md"),
        str(good),
    )
    checks["no_fm"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(home / "candidate_no_fm" / "SKILL.md"),
        str(good),
    )
    checks["big_default"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(home / "candidate_big" / "SKILL.md"),
        str(good),
    )
    checks["big_budget"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(home / "candidate_big" / "SKILL.md"),
        str(good),
        max_bytes=100,
    )
    checks["none_cases"] = call(
        we.evaluate_skill_update, str(baseline), str(candidate), str(suites / "none.json")
    )
    checks["list_suite"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(suites / "scalar.json"),
    )
    checks["types_suite"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(suites / "types.json"),
    )
    checks["dup_ids"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(suites / "dup_ids.json"),
    )
    for key, name in [
        ("missing_cases", "missing_cases.json"),
        ("bad_cases", "bad_cases.json"),
        ("bad_case", "bad_case.json"),
        ("bad_patterns", "bad_patterns.json"),
        ("bad_regex", "bad_regex.json"),
        ("empty_pattern", "empty_pattern.json"),
    ]:
        checks[key] = call(
            we.evaluate_skill_update, str(baseline), str(candidate), str(suites / name)
        )

    checks["trunc_diff"] = call(
        we.evaluate_skill_update,
        str(home / "baseline_trunc" / "SKILL.md"),
        str(home / "candidate_trunc" / "SKILL.md"),
        str(good),
    )
    checks["large_diff"] = call(
        we.evaluate_skill_update,
        str(home / "baseline_large" / "SKILL.md"),
        str(home / "candidate_large" / "SKILL.md"),
        str(good),
    )

    vault = home / "vault"
    checks["apply_existing"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(good),
        vault_path=str(vault),
        apply_impact=True,
    )
    checks["apply_existing_bytes"] = (vault / "wiki" / "skill-impact.md").read_text(encoding="utf-8")
    checks["apply_existing_mode"] = mode_of(vault / "wiki" / "skill-impact.md")
    checks["apply_second"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(suites / "regress.json"),
        vault_path=str(vault),
        apply_impact=True,
    )
    checks["apply_second_bytes"] = (vault / "wiki" / "skill-impact.md").read_text(encoding="utf-8")
    checks["apply_new"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(good),
        vault_path=str(home / "vault_new"),
        apply_impact=True,
    )
    checks["apply_new_bytes"] = (home / "vault_new" / "wiki" / "skill-impact.md").read_text(
        encoding="utf-8"
    )
    checks["apply_nowiki"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(good),
        vault_path=str(home / "vault_nowiki"),
        apply_impact=True,
    )
    checks["apply_symwiki"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(good),
        vault_path=str(home / "vault_symwiki"),
        apply_impact=True,
    )
    checks["apply_symledger"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(good),
        vault_path=str(home / "vault_symledger"),
        apply_impact=True,
    )
    checks["apply_symlink_root"] = call(
        we.evaluate_skill_update,
        str(baseline),
        str(candidate),
        str(good),
        vault_path=str(home / "vault_symlink" / "vault"),
        apply_impact=True,
    )
    return norm(checks, str(home))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--side", choices=["python", "rust"])
    parser.add_argument("--repo", default=None)
    parser.add_argument("--work", default=None)
    opts = parser.parse_args()

    if opts.repo is None:
        opts.repo = subprocess.check_output(
            ["git", "rev-parse", "--show-toplevel"], text=True
        ).strip()
    repo = os.path.abspath(opts.repo)

    if opts.side:
        json.dump(run_side(opts.side, repo), sys.stdout, ensure_ascii=True, sort_keys=True)
        return 0

    work = Path(opts.work or Path(repo).parent / "we-verify")
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for side in ("python", "rust"):
        base = work / f"tree_{side}"
        if base.exists():
            subprocess.run(["rm", "-rf", str(base)], check=True)
        home = base / "home"
        home.mkdir(parents=True)
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "TMPDIR": str(work),
        }
        out = subprocess.run(
            [sys.executable, __file__, "--side", side, "--repo", repo],
            env=env,
            cwd=str(home),
            capture_output=True,
            text=True,
            check=False,
        )
        if out.returncode != 0:
            print(f"{side} side failed:\n{out.stderr}", file=sys.stderr)
            return 2
        results[side] = json.loads(out.stdout)

    keys = sorted(set(results["python"]) | set(results["rust"]))
    failed = [
        key for key in keys if results["python"].get(key) != results["rust"].get(key)
    ]
    for key in keys:
        print(f"{'FAIL' if key in failed else 'PASS'}  {key}")
        if key in failed:
            print(f"      python: {json.dumps(results['python'].get(key), ensure_ascii=True)}")
            print(f"      rust:   {json.dumps(results['rust'].get(key), ensure_ascii=True)}")
    agreed = len(keys) - len(failed)
    print(f"\n{agreed}/{len(keys)} checks agree; {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
