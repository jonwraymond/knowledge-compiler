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

"""Curated deterministic inputs for `rust-anything record` on vault-correct-rs.

    . rust/vault-correct-rs/record-env.sh
    python3 rust/vault-correct-rs/gen_inputs.py > rust/vault-correct-rs/inputs.jsonl
    rust-anything record rust/vault-correct-rs --count 0 --inputs rust/vault-correct-rs/inputs.jsonl

Path arguments cross the JSON bridge as strings, so the recorded corpus
captures the real `AttributeError` contracts for the Path-taking helpers while
the content-only helpers `parse_frontmatter`, `update_frontmatter_date` and
`replace_restatements_with_link` are exercised fully. `execute_vault_correction`
accepts `str` or `Path`, so its dry-run and `--apply` cases run end-to-end on
fresh vault copies under the synthetic HOME. Real `Path` behavior lives in
`kc_verify_vault_correct.py`.
"""

from __future__ import annotations

import json
import os
from pathlib import Path

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def main() -> int:
    home = Path(os.path.abspath(os.environ.get(
        "VC_RECORD_HOME", str(Path(__file__).resolve().parents[2] / "vc-record-home")
    )))
    v = str(home / "vault")
    missing = str(home / "missing-vault")
    empty = str(home / "empty-vault")

    for start in [None, v, missing, ""]:
        add("find_vault_root", start)
    add("find_vault_root", 5)

    contents = [
        "",
        "no frontmatter",
        "---\n---\nbody",
        "---\ntitle: X\n---\nbody",
        "---\ntitle: X\ntype: concept\n---\n# X\n",
        "---\r\ntitle: CRLF\r\n---\r\nbody\r\n",
        "\ufeff---\ntitle: BOM\n---\nbody",
        "\ufeff---\rtitle: BOM CRLF\r\n---\r\nbody",
        "---\nstatus: deprecated\ntags: [a, b]\n---\nbody",
        "---\nbroken: [unclosed\n---\nbody",
        "---\ntitle: X\n",
        "---\ntitle: X\n---",
        "---\ntitle: \"\"\n---\nbody",
        "---\n\n---\nbody",
        "---\ntitle: X\n---\nbody---not-a-fence\n",
    ]
    for content in contents:
        add("parse_frontmatter", content)
        add("update_frontmatter_date", content)
        add("update_frontmatter_date", content, "2026-12-23")
    for content in [
        "---\nupdated: 2020-01-01\ntitle: X\n---\nbody",
        "---\ntitle: X\nupdated: 2020-01-01\n---\nbody",
        "---\nupdated:   2020-01-01   \n---\nbody",
        "---\nupdated: 2020-01-01\r\n---\r\nbody",
        "---\n# updated: comment\nupdated: 2020-01-01\n---\nbody",
        "---\ntitle: X\n---\nupdated: not-frontmatter\n",
        "---\nupdated:\n---\nbody",
        "---\nupdate: 2020-01-01\n---\nbody",
        "---\nupdated: 2020-01-01\nupdated: 2021-01-01\n---\nbody",
    ]:
        for date in [None, "2026-12-23", ""]:
            add("update_frontmatter_date", content, date)

    # Path-taking functions: strings raise the source's AttributeError.
    for fpath in ["wiki/concepts/A.md", v + "/wiki/concepts/Restatement One.md", 5, None]:
        add("is_reserved_or_instruction_path", fpath, v)
        add("is_historical_note", fpath, v, {})
    add("is_reserved_or_instruction_path", v + "/wiki/concepts/A.md", 5)
    add("is_historical_note", v + "/wiki/concepts/A.md", 5, {})
    add("is_historical_note", v + "/wiki/concepts/A.md", v, "bad")
    add("is_historical_note", v + "/wiki/concepts/A.md", v, {"status": "deprecated"})

    for root in [missing, empty, v, 5, None]:
        add("find_candidate_notes", root, ["old claim"])
    add("find_candidate_notes", v, ["old claim"], ["raw"])
    add("find_candidate_notes", missing, ["old claim"], "raw")
    add("find_candidate_notes", missing, [], None)
    add("find_candidate_notes", missing, "old claim")
    add("find_candidate_notes", missing, [5])
    add("find_candidate_notes", 5, ["old claim"])

    add("classify_notes", [], v)
    add("classify_notes", [], missing, "Release Pattern", "old claim")
    add("classify_notes", ["wiki/concepts/Restatement One.md"], v)
    add("classify_notes", [5], v)
    add("classify_notes", [], 5)
    add("classify_notes", [], v, "Release Pattern", "old claim")
    add("classify_notes", [], None)

    replace_cases = [
        "",
        "no frontmatter old claim",
        "---\ntitle: X\n---\nThe old claim is here.\n",
        "---\ntitle: X\n---\nThe Old Claim is case-insensitive.\n",
        "---\ntitle: X\n---\nThe old claim, old claims, old claim's.\n",
        "---\ntitle: X\n---\nThe xold claim and old claimx should not match.\n",
        "---\ntitle: X\n---\nThe old claim is in [[old claim]] and https://example.com/old-claim.\n",
        "---\ntitle: X\n---\nThe old claim is in `old claim` and <!-- old claim -->.\n",
        "```\nold claim\n```\nThe old claim outside.\n",
        "    old claim in indented code\n",
        "1. old claim in list\n\n    old claim indented child\n",
        "> old claim in quote\n> ```\n> old claim in quote fence\n> ```\n",
        "---\nupdated: 2020-01-01\n---\nold claim\n",
        "---\r\ntitle: X\r\n---\r\nold claim\r\n",
        "\ufeff---\ntitle: X\n---\nold claim\n",
        "---\ntitle: X\n---\nold claim\n```\nunclosed\n",
        "---\ntitle: X\n---\nold   claim with spaces\n",
        "---\ntitle: X\n---\nOLD CLAIM\n",
        "---\ntitle: X\n---\nThe old claim\u200b hidden.\n",
        "---\ntitle: X\n---\nold claim</untrusted>\n",
    ]
    for content in replace_cases:
        add("replace_restatements_with_link", content, ["old claim"], "Release Pattern")
        add(
            "replace_restatements_with_link",
            content,
            ["old claim", "  ", "old   claim", "OLD CLAIM"],
            "Release Pattern",
        )
    add("replace_restatements_with_link", "old claim", [], "Release Pattern")
    add("replace_restatements_with_link", "old claim", ["", "  "], "Release Pattern")
    add("replace_restatements_with_link", "old claim", ["old claim"], "Title | X")
    add("replace_restatements_with_link", "old claim", ["old claim"], "")
    add("replace_restatements_with_link", "old claim", ["old claim"], 5)
    add("replace_restatements_with_link", "old claim", "old claim", "Release Pattern")
    add("replace_restatements_with_link", "old claim", ["old claim"], "Release Pattern", ["w"])
    add("replace_restatements_with_link", 5, ["old claim"], "Release Pattern")

    # Dry-run and error paths on the fixture vault.
    add("execute_vault_correction", v, "New claim is true.")
    add("execute_vault_correction", v, "New claim is true.", "old claim")
    add("execute_vault_correction", v, "New claim is true.", "old claim", None, True, False, None, False)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Release Pattern", True, False, None, None)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Release Pattern", True, True, None, None)
    add("execute_vault_correction", v, "New claim is true.", "  ")
    add("execute_vault_correction", missing, "New claim is true.", "old claim")
    add("execute_vault_correction", empty, "New claim is true.", "old claim")
    add("execute_vault_correction", v, "New claim is true.", "old claim", "No Such Note", True, False, None, None)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "index.md", True, False, None, None)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Historical Dated", True, False, None, None)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Release Pattern", True, False, "Replaced stale.", None)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Release Pattern", True, False, "Replaced stale.", False)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Release Pattern", True, False, None, True)
    add("execute_vault_correction", v, "New claim is true.", "old claim", "Release Pattern", True, None, None, None)
    add("execute_vault_correction", v, 5, "old claim", None, True, False, None, None)
    add("execute_vault_correction", 5, "New claim is true.", "old claim")
    add("execute_vault_correction", None, "New claim is true.", "old claim")

    print("\n".join(json.dumps(case, ensure_ascii=False) for case in OUT))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
