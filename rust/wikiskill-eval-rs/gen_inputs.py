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

"""Curated deterministic inputs for `rust-anything record` on wikiskill-eval-rs.

    . rust/wikiskill-eval-rs/record-env.sh
    python3 rust/wikiskill-eval-rs/gen_inputs.py > rust/wikiskill-eval-rs/inputs.jsonl
    rust-anything record rust/wikiskill-eval-rs --count 0 --inputs rust/wikiskill-eval-rs/inputs.jsonl

`evaluate_skill_update` builds `Path(...)` from its arguments, so plain string
paths exercise the whole behavior in the corpus: acceptance/rejection, the
frontmatter/budget errors, the isolation scan, the eval-suite validation
errors, `difflib.unified_diff` truncation, and the `apply_impact` ledger write
(with SHA-256 CAS). `kc_verify_wikiskill_eval.py` additionally compares the
ledger bytes, the JSON report, and the thrown `decode`/CAS contracts.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def main() -> int:
    home = Path(
        os.path.abspath(
            os.environ.get("WE_RECORD_HOME", str(Path(__file__).resolve().parents[2] / "we-record-home"))
        )
    )
    baseline = str(home / "baseline" / "SKILL.md")
    candidate = str(home / "candidate" / "SKILL.md")
    cand_iso = str(home / "candidate_isolation" / "SKILL.md")
    cand_invalid = str(home / "candidate_invalid_fm" / "SKILL.md")
    cand_no_fm = str(home / "candidate_no_fm" / "SKILL.md")
    cand_big = str(home / "candidate_big" / "SKILL.md")
    suites = home / "suites"
    vault = str(home / "vault")
    vault_new = str(home / "vault_new")
    vault_nowiki = str(home / "vault_nowiki")
    vault_symwiki = str(home / "vault_symwiki")
    vault_symledger = str(home / "vault_symledger")
    vault_link = str(home / "vault_symlink" / "vault")
    link_baseline = str(home / "link-baseline.md")
    not_a_file = str(home / "not-a-file")

    # detect_isolation_violations
    for text in [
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
    ]:
        add("detect_isolation_violations", text)

    good_suite = str(suites / "good.json")
    regress_suite = str(suites / "regress.json")
    none_suite = str(suites / "none.json")
    missing_cases = str(suites / "missing_cases.json")
    bad_cases = str(suites / "bad_cases.json")
    bad_case = str(suites / "bad_case.json")
    bad_patterns = str(suites / "bad_patterns.json")
    bad_regex = str(suites / "bad_regex.json")
    empty_pattern = str(suites / "empty_pattern.json")

    # evaluate_skill_update: input validation errors
    add("evaluate_skill_update", str(home / "no-baseline.md"), candidate, good_suite)
    add("evaluate_skill_update", baseline, str(home / "no-candidate.md"), good_suite)
    add("evaluate_skill_update", baseline, candidate, str(home / "no-suite.json"))
    add("evaluate_skill_update", link_baseline, candidate, good_suite)
    add("evaluate_skill_update", baseline, candidate, good_suite, max_bytes=10)
    add("evaluate_skill_update", baseline, candidate, good_suite, apply_impact=True)

    # Accepted / rejected decisions.
    add("evaluate_skill_update", baseline, candidate, good_suite)
    add("evaluate_skill_update", baseline, candidate, regress_suite)
    add("evaluate_skill_update", baseline, cand_iso, good_suite)
    add("evaluate_skill_update", baseline, cand_invalid, good_suite)
    add("evaluate_skill_update", baseline, cand_no_fm, good_suite)
    add("evaluate_skill_update", baseline, cand_big, good_suite)
    add("evaluate_skill_update", baseline, cand_big, good_suite, max_bytes=100)
    add("evaluate_skill_update", baseline, candidate, none_suite)
    add("evaluate_skill_update", baseline, candidate, bad_regex)
    add("evaluate_skill_update", baseline, candidate, empty_pattern)
    add("evaluate_skill_update", 5, candidate, good_suite)
    add("evaluate_skill_update", baseline, candidate, missing_cases)
    add("evaluate_skill_update", baseline, candidate, bad_cases)
    add("evaluate_skill_update", baseline, candidate, bad_case)
    add("evaluate_skill_update", baseline, candidate, bad_patterns)

    # apply_impact writes: existing ledger, then a fresh vault.
    add("evaluate_skill_update", baseline, candidate, good_suite, vault_path=vault, apply_impact=True)
    add("evaluate_skill_update", baseline, candidate, regress_suite, vault_path=vault, apply_impact=True)
    add("evaluate_skill_update", baseline, candidate, good_suite, vault_path=vault_new, apply_impact=True)
    add("evaluate_skill_update", baseline, cand_iso, good_suite, vault_path=vault_symledger, apply_impact=True)
    add("evaluate_skill_update", baseline, candidate, good_suite, vault_path=vault_nowiki, apply_impact=True)
    add("evaluate_skill_update", baseline, candidate, good_suite, vault_path=vault_symwiki, apply_impact=True)
    add("evaluate_skill_update", baseline, candidate, good_suite, vault_path=vault_link, apply_impact=True)
    add("evaluate_skill_update", not_a_file, candidate, good_suite)

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
