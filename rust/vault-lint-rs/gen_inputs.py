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

"""Curated deterministic inputs for `rust-anything record` on vault-lint-rs.

    . rust/vault-lint-rs/record-env.sh
    python3 rust/vault-lint-rs/gen_inputs.py > rust/vault-lint-rs/inputs.jsonl
    rust-anything record rust/vault-lint-rs --count 0 --inputs rust/vault-lint-rs/inputs.jsonl

All paths are absolute strings under the synthetic HOME, rebuilt by
record-env.sh. Path parameters of functions that call ``Path(...)`` accept
strings; ``find_vault_root`` calls ``start_path.resolve()`` directly, so its
string cases record the real ``AttributeError`` contract and value-level Path
parity lives in ``kc_verify_vault_lint.py``.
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
    home = Path(
        os.path.abspath(
            os.environ.get(
                "VL_RECORD_HOME",
                str(Path(__file__).resolve().parents[2] / "vl-record-home"),
            )
        )
    )
    base = str(home / "vault-base")
    missing = str(home / "missing-vault")
    empty = str(home / "empty-vault")
    no_wiki = str(home / "no-wiki")
    approve = str(home / "vault-approve")
    apply_dir = str(home / "vault-apply")
    convert = str(home / "vault-convert")
    migrate = str(home / "vault-migrate")
    fix_sources = str(home / "vault-fix-sources")
    fix_v03 = str(home / "vault-fix-v03")
    fix_portable = str(home / "vault-fix-portable")

    # check_upstream_okf_version: immediate timeout => deterministic offline branch.
    for timeout in (0.0, 0.000001):
        add("check_upstream_okf_version", timeout)

    # find_vault_root: Path method on a string/None raises AttributeError.
    for arg in (base, missing, None, 5):
        add("find_vault_root", arg)

    # parse_simple_yaml
    yaml_texts = [
        "",
        "no frontmatter",
        "---\n---\nbody",
        "---\ntitle: X\n---\nbody",
        "---\ntitle: X\ntype: concept\ntags:\n  - a\n  - b\n---\n# X\n",
        "---\r\ntitle: CRLF\r\nstatus: stable\r\n---\r\nbody\r\n",
        "\ufeff---\ntitle: BOM\n---\nbody",
        "---\nbroken: [unclosed\n---\nbody",
        "---\ntitle: 0.3\naliases: [A, B]\n---\n",
        "---\n---",
        "---\n",
        "---\n- a\n- b\n",
        "---\ntitle: Null\nempty:\n---\n",
    ]
    for text in yaml_texts:
        add("parse_simple_yaml", text)

    # approve_human_note
    add(
        "approve_human_note",
        approve,
        "wiki/concepts/Clean Note.md",
        "human:reviewer",
        "2026-01-02T03:04:05Z",
    )
    add(
        "approve_human_note",
        approve,
        "wiki/concepts/Clean Note.md",
        "alice",
        "2026-01-03T03:04:05Z",
    )
    add("approve_human_note", approve, "wiki/patterns/Release Pattern.md", "", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "wiki/patterns/Release Pattern.md", "bot:alice", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "wiki/patterns/Release Pattern.md", "human:bad id!", "2026-01-04T00:00:00Z")
    add("approve_human_note", missing, "wiki/a.md", "human:alice", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "raw/note.md", "human:alice", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "wiki/missing.md", "human:alice", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "wiki/index.md", "human:alice", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "index.md", "human:alice", "2026-01-04T00:00:00Z")
    add("approve_human_note", approve, "../outside.md", "human:alice", "2026-01-04T00:00:00Z")

    # generate_dedup_manifest
    add("generate_dedup_manifest", base, str(home / "out-dedup.json"))
    add("generate_dedup_manifest", empty, str(home / "out-empty.json"))
    add("generate_dedup_manifest", missing, str(home / "out-missing.json"))

    # apply_dedup_manifest (fresh vault copy; folder has a same-title duplicate)
    add("apply_dedup_manifest", apply_dir, str(home / "manifest-not-approved.json"))
    add("apply_dedup_manifest", apply_dir, str(home / "manifest-bad-sha.json"))
    add("apply_dedup_manifest", apply_dir, str(home / "manifest-missing.json"))
    add("apply_dedup_manifest", apply_dir, str(home / "manifest-approved.json"))
    add("apply_dedup_manifest", missing, str(home / "manifest-approved.json"))

    # convert_wikilinks_to_markdown_links (fresh copy)
    add("convert_wikilinks_to_markdown_links", convert)
    add("convert_wikilinks_to_markdown_links", empty)
    add("convert_wikilinks_to_markdown_links", missing)

    # migrate_vault_to_v03 (fresh copies; portable variant uses its own copy)
    add("migrate_vault_to_v03", migrate)
    add("migrate_vault_to_v03", convert)
    add("migrate_vault_to_v03", empty)
    add("migrate_vault_to_v03", missing)

    # run_vault_lint covering flags and branches.
    lint_cases = [
        (base, {}),
        (base, {"strict": True}),
        (base, {"strict_drift": True}),
        (base, {"include_mentions": True}),
        (base, {"as_json": True}),
        (base, {"check_okf_upstream": False}),
        (empty, {}),
        (missing, {}),
        (no_wiki, {}),
        (no_wiki, {"as_json": True}),
        (fix_sources, {"auto_fix": True, "migrate_sources": True}),
        (fix_v03, {"auto_fix": True, "migrate_v03": True}),
        (fix_portable, {"auto_fix": True, "portable_links": True}),
        (fix_v03, {"auto_fix": True, "migrate_v03": True, "portable_links": True}),
        (apply_dir, {"include_mentions": True, "strict": False}),
    ]
    for v, kwargs in lint_cases:
        add("run_vault_lint", v, **kwargs)

    for case in OUT:
        print(json.dumps(case, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
