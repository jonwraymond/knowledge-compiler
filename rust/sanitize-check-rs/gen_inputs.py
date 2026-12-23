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

"""Curated deterministic inputs for `rust-anything record` on sanitize-check-rs.

    . rust/sanitize-check-rs/record-env.sh
    python3 rust/sanitize-check-rs/gen_inputs.py > rust/sanitize-check-rs/inputs.jsonl
    rust-anything record rust/sanitize-check-rs --count 0 --inputs rust/sanitize-check-rs/inputs.jsonl

`Path` arguments cross the JSON bridge as plain strings, so the recorded corpus
captures the real `AttributeError` contracts for `collect_repo_link_targets`,
`scan_markdown_file`, `run_sanitize_check` and the `vault_root` keyword. Real
`Path` behavior lives in `kc_verify_sanitize_check.py`.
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
        "SC_RECORD_HOME", str(Path(__file__).resolve().parents[2] / "sc-record-home")
    )))
    vault = str(home / "vault")
    repo = str(home / "shared-repo")

    # normalize_shadow_view
    for text in [
        "hello world",
        "a\u200bb\u00adc\u2060d",
        "<!-- hidden -->visible",
        "before <!--\nmulti\nline\n--> after",
        "\uff21\uff22\uff23",
        "zero\ufeffwidth",
        "tag\U000e0001char",
        "plain\u034ftext",
        "",
    ]:
        add("normalize_shadow_view", text)

    # collect_repo_link_targets: a string is not a Path (AttributeError).
    for value in ["", "/no/such/repo", repo, 5, None]:
        add("collect_repo_link_targets", value)

    # detect_private_entity_wikilinks
    cargo = (
        "Wiki: [[wiki/entities/Grand Trunk]] and [[wiki/entities/Cloud Run|Cloud Run]]\n"
        "Bare [[Grand Trunk]] and [[Private Sponsor]] and [[Clean Note]]\n"
        "Other [[wiki/entities/Hidden|Hidden]] and [[wiki/entities/Other Team]]\n"
        "Code `[[wiki/entities/Grand Trunk]]`\n"
        "```\n[[wiki/entities/Grand Trunk]]\n```\n"
        "External [[https://example.com]] and [[wiki/entities/Grand Trunk#frag|Alias]]\n"
    )
    add("detect_private_entity_wikilinks", cargo)
    add("detect_private_entity_wikilinks", cargo, None, ["Clean Note"])
    add("detect_private_entity_wikilinks", cargo, None, [])
    add("detect_private_entity_wikilinks", "'[[entities/Grand Trunk|GT]]'")
    add("detect_private_entity_wikilinks", "[[Missing Entity]]")
    add("detect_private_entity_wikilinks", "")
    add("detect_private_entity_wikilinks", cargo, vault)
    add("detect_private_entity_wikilinks", cargo, 5)
    add("detect_private_entity_wikilinks", cargo, None, "Clean Note")
    add("detect_private_entity_wikilinks", cargo, None, 5)
    add("detect_private_entity_wikilinks", 5)

    # rewrite_private_entity_wikilinks (vault_root=None only behaves; a string vault raises)
    rewrite_cases = [
        (
            "---\r\ntype: pattern\r\ntitle: R\r\nsources:\r\n  - raw/note.md\r\n"
            "  - Clean Note.md\r\nx-kc-corroborates:\r\n  - wiki/entities/Grand Trunk.md\r\n"
            "  - Clean Note.md\r\nauthors:\r\n  - human:jdoe\r\n  - human:cloud-ce\r\n"
            "aliases:\r\n  - RT\r\n---\r\nBody [[wiki/entities/Grand Trunk|GT]]\r\n"
        ),
        (
            "---\ntype: pattern\nsources: [raw/note.md, Clean Note.md]\n"
            "x-kc-corroborates: [wiki/entities/Grand Trunk.md, Clean Note] # c\n"
            "x-kc-complements:\n  - 'human:other'\n---\nBody\n"
        ),
        (
            "---\ntype: pattern\nsources: []\n---\n"
            "Table | [[wiki/entities/Grand Trunk\\|GT]] | [[wiki/entities/Grand Trunk]] |\n"
            "Escaped again [[wiki/entities/Grand Trunk\\|Grand Trunk Co]]\n"
        ),
        (
            "\ufeff---\r\ntype: pattern\r\nsources:\r\n  - raw/x.md\r\n---\r\n"
            "After CRLF [[wiki/entities/Grand Trunk]]\r\n"
        ),
        (
            "---\ntype: pattern\n---\n"
            "Code `[[wiki/entities/Grand Trunk]]` stays; span\n"
            "```\n[[wiki/entities/Cloud Run]]\n```\n"
            "Real [[wiki/entities/Grand Trunk#frag|GT]] and [[Cloud Run]] and [[Missing Public]]\n"
            "Public path [[wiki/entities/Cloud Run]]\n"
            "Unmapped [[wiki/entities/Unknown Co]]\n"
        ),
        (
            "---\ntype: pattern\n---\n"
            "Private [[raw/note]] and [[wiki/sources/Source One|src]] and [[wiki/synthesis/Synthesis One]]\n"
            "Skill [[wiki/skill-impact]] and [[sources/x]] and [[synthesis/y]]\n"
            "Bare [[Grand Trunk]] and [[Source One]] and [[Private Sponsor]]\n"
        ),
        (
            "---\ntype: pattern\n---\n"
            "Human human:jdoe and \"human:other\" and 'human:third' and human:cloud-ce\n"
            "AcmeCorp and acmecorp and Northwind and Contoso and Fabrikam\n"
            "Names: Acme Corp, Grand Trunk, Cloud Run\n"
        ),
        (
            "---\ntype: pattern\n---\n"
            "Entangled [[wiki/entities/Grand Trunk|Grand Trunk Co]] and "
            "[[wiki/entities/Cloud Run|Cloud]] and [[domain/thing]]\n"
            "Table [[wiki/entities/Grand Trunk\\|GT|x]]\n"
            "HTTP [[https://example.com]] [[http://x]] [[file:///tmp/a]]\n"
        ),
        "no frontmatter [[wiki/entities/Grand Trunk|GT]]\n",
        "",
        "---\n---\n",
        "---\nmalformed\n",
        (
            "---\ntype: pattern\nsources:\n  - raw/a.md\n\n# header\n  - raw/b.md\n"
            "  - Clean Note.md\n---\nBody\n"
        ),
        (
            "---\ntype: pattern\nsources:\n  - raw/a.md\n\n  - raw/b.md\n---\nBody\n"
        ),
        (
            "---\ntype: pattern\nx-kc-supersedes: [raw/a.md]\n---\nBody\n"
        ),
        (
            "---\ntype: pattern\nx-kc-contradicts:\n- raw/a.md\n---\nBody\n"
        ),
        (
            "---\ntype: pattern\nsources: [\n  raw/a.md,\n  Clean Note,\n]\n---\nBody\n"
        ),
        (
            "---\ntype: pattern\naliases: [\n  RT,\n  'RT 2',\n]\n---\nBody [[RT]]\n"
        ),
    ]
    for content in rewrite_cases:
        add("rewrite_private_entity_wikilinks", content)
        add("rewrite_private_entity_wikilinks", content, None, ["Clean Note"])
    add("rewrite_private_entity_wikilinks", "body", vault)
    add("rewrite_private_entity_wikilinks", "body", 5)
    add("rewrite_private_entity_wikilinks", 5)

    # scan_markdown_file: string file_path has no read_text.
    for value in ["", "/no/such/file.md", repo, 5, None]:
        add("scan_markdown_file", value)
    add("scan_markdown_file", repo, repo)
    add("scan_markdown_file", repo, repo, ["Clean Note"], ["AcmeCorp"], vault, False)

    # run_sanitize_check: empty target list returns a report; a string target
    # has no expanduser.
    add("run_sanitize_check", [])
    add("run_sanitize_check", [], repo)
    add("run_sanitize_check", [], None, None, False, False)
    add("run_sanitize_check", [repo])
    add("run_sanitize_check", [repo], repo)
    add("run_sanitize_check", [repo], repo, vault, False, True)
    add("run_sanitize_check", [5])
    add("run_sanitize_check", 5)
    add("run_sanitize_check", [""])

    print("\n".join(json.dumps(case, ensure_ascii=False) for case in OUT))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
