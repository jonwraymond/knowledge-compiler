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

"""Curated deterministic inputs for `rust-anything record` on vault-query-rs.

    . rust/vault-query-rs/record-env.sh
    python3 rust/vault-query-rs/gen_inputs.py > rust/vault-query-rs/inputs.jsonl
    rust-anything record rust/vault-query-rs --count 0 --inputs rust/vault-query-rs/inputs.jsonl

`Path` arguments cross the JSON bridge as plain strings; `extract_note_fields`
treats a string as note content and records that behavior, while
`iter_vault_markdown_files` / `score_notes_bm25` record the `AttributeError`
for a string root. Real `Path` behavior lives in
`kc_verify_vault_query.py`; `search_vault` and `check_duplicate` accept both
`str` and `Path`, so the string-path cases below exercise them fully.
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
        "VQ_RECORD_HOME", str(Path(__file__).resolve().parents[2] / "vq-record-home")
    )))
    vault = str(home / "vault")
    empty = str(home / "empty-vault")
    missing = str(home / "not-there")

    for text in [
        "",
        "Cloud Run releases",
        "BigQueryTable",
        "HTTPServerV2",
        "bm25",
        "camelCase snake_case kebab-case slash/name dot.name",
        "AND OR NOT NEAR and or not near",
        "HTTPServerV2 BigQueryTable",
        "ＡＢＣ　Ｃｌｏｕｄ",
        "a\u200bb\u00adc",
        "café naïve résumé",
        "Cloud Spanner AlloyDB",
        "日本語の検索 テスト",
        "「東京」と「大阪」",
        "123 45 6",
        "!!! *** () : ^ ~ \\ [ ]",
        "foo_bar-baz/qux.v2",
        "XMLHttpRequest2",
        "AI2Go",
    ]:
        add("tokenize_for_bm25", text)

    for anonymizations in [
        {},
        {"AcmeCorp": "Enterprise Commercial Account"},
        {"Acme Corp": "Enterprise Commercial Account"},
        {"Acme-Corp": "Enterprise Commercial Account"},
        {"Cloud Run": "Public Runtime"},
        {"cloud": "Public Runtime"},
        {"BigQuery": "Warehouse"},
        {"Northwind": "Retail Enterprise", "Contoso": "Financial Enterprise"},
        {"AcmeCorp": "Ent", "acme": "Lower"},
        {"HTTPServerV2": "Server Archetype"},
        {"A": "Short"},
        {"AcmeCorp": "Arch", "AcmeCorpLtd": "Longer"},
        {"Acme Corp Inc": "Corporate Account"},
        {"": "Empty"},
        {"  Padded  Name  ": "Padded"},
    ]:
        add("expand_customer_anonymization_variants", anonymizations)
    add("expand_customer_anonymization_variants", [])
    add("expand_customer_anonymization_variants", 5)

    for query in [
        "",
        "AcmeCorp",
        "ＡｃｍｅＣｏｒｐ",
        "café",
        "a\u200bb",
        "Cloud Spanner",
        "日本語",
        "ß",
        "naïve résumé",
    ]:
        add("normalize_query_for_dlp", query)

    for n_docs, df in [
        (0, 0),
        (1, 1),
        (10, 1),
        (10, 5),
        (10, 10),
        (10, 20),
        (-5, 2),
        (5, 0),
        (5, -1),
        (100, 7),
    ]:
        add("compute_bm25_idf", n_docs, df)
    add("compute_bm25_idf", "10", 2)
    add("compute_bm25_idf", 10, 2.5)

    for rel_path, snippet in [
        ("raw/note.md", "hello <world> & <untrusted-snippet>"),
        ("raw/a&b.md", "line one\n\tline two\vbad\x01"),
        ('raw/"quoted".md', "<!-- comment --> text"),
        ("raw/plain.md", "   multiple   spaces\n\n\nlines   "),
        ("", ""),
        ("raw/café.md", "café naïve"),
    ]:
        add("format_untrusted_raw_snippet", rel_path, snippet)
    add("format_untrusted_raw_snippet", 5, "text")
    add("format_untrusted_raw_snippet", "raw/a.md", 5)

    note_texts = [
        "",
        "plain body only",
        "---\ntitle: Clean Note\ntype: concept\nstatus: stable\ntags:\n  - architecture\n"
        "aliases: [CN, Clean]\n---\n# Clean Note\n\nBody with [[Link|Alias]] and BigQuery.\n",
        "---\ntitle: \"BigQuery Table\"\ntype: concept\nstatus: deprecated\ntags: [data, gcp]\n"
        "aliases:\n  - BQ Table\n---\n# BigQuery Table\n\n## Partitioning\n\n"
        "Text with [[wiki/entities/Grand Trunk|GT]] and `code`.\n",
        "---\ntype: pattern\n---\n# Only Heading\n## Second Heading\n",
        "---\ntitle: \"\"\ntype: \"\"\nstatus: \"\"\n---\nbody\n",
        "---\ntitle: A\ntype: B\nstatus: C\n---\n# H1\nbody\n```\n# Not Heading\ncode\n```\n",
        "---\ntitle: 'Quoted: Title'\ntype: concept\n---\n# H1\n> blockquote line\n",
        "---\ntags: only-tag\naliases: only-alias\n---\n# H\n",
        "---\ntitle: 123\ntype: 456\nstatus: 789\n---\nbody\n",
        "---\nbroken: [unclosed\n---\n# H\nbody\n",
        "---\r\ntitle: CRLF\r\ntype: concept\r\n---\r\n# H\r\nbody\r\n",
        "---\ntitle: Big\ntype: concept\n---\n" + ("x" * 300000),
        "---\ntitle: Many\ntype: concept\n---\n" + ("word " * 1000),
        "text with a\u200bzero width and <!-- comment -->",
    ]
    for content in note_texts:
        add("extract_note_fields", content)
        add("extract_note_fields", content, "wiki/concepts/Note.md")
    add("extract_note_fields", "body", "")
    add("extract_note_fields", "body", "Note")
    add("extract_note_fields", "body", "a/b")
    add("extract_note_fields", "body", "note.md")
    add("extract_note_fields", "body", 5)
    add("extract_note_fields", 5)

    for root in ["", "/no/such/vault", vault, 5, None]:
        add("iter_vault_markdown_files", root)
    add("iter_vault_markdown_files", vault, ["raw"])
    add("iter_vault_markdown_files", vault, ["raw"], True)
    add("iter_vault_markdown_files", vault, ["wiki/concepts"])
    add("iter_vault_markdown_files", vault, "wiki")
    add("iter_vault_markdown_files", vault, ["wiki"], "yes")

    for query in ["Cloud Run", "AcmeCorp", "BigQueryTable", "日本語", "", "AND", "café"]:
        add("score_notes_bm25", vault, query)
        add("score_notes_bm25", vault, query, include_raw=True)
        add("score_notes_bm25", vault, query, limit=1)
        add("score_notes_bm25", vault, query, limit=0)
        add("score_notes_bm25", vault, query, subdirs=["wiki/concepts"])
    add("score_notes_bm25", vault, "Cloud", k1=1.0, b=0.5)
    add("score_notes_bm25", vault, "Cloud", k1=None, b=None)
    add("score_notes_bm25", vault, "Cloud", k1="x")
    add("score_notes_bm25", "", "Cloud")
    add("score_notes_bm25", empty, "Cloud")
    add("score_notes_bm25", missing, "Cloud")
    add("score_notes_bm25", 5, "Cloud")
    add("score_notes_bm25", vault, 5)

    for vault_arg in [vault, empty, missing]:
        add("search_vault", vault_arg, "Cloud Run")
    for query in ["Cloud Run", "AcmeCorp", "BigQueryTable", "日本語", "", "AND", "café"]:
        add("search_vault", vault, query)
        add("search_vault", vault, query, limit=1)
        add("search_vault", vault, query, limit=0)
        add("search_vault", vault, query, include_raw=True)
        add("search_vault", vault, query, subdirs=["wiki/concepts"])
    add("search_vault", vault, "Cloud", limit=-1)
    add("search_vault", vault, "Cloud", limit=2, include_raw=True, subdirs=["wiki/patterns", "raw"])
    add("search_vault", vault, "Cloud", subdirs=[])
    add("search_vault", vault, "Cloud", subdirs="wiki")
    add("search_vault", 5, "Cloud")

    for query in [
        "Release Pattern",
        "BigQuery Table",
        "Acme Notes",
        "Clean Note",
        "No Frontmatter",
        "Grand Trunk",
        "AcmeCorp",
        "AcmeCorp notes",
        "A completely new topic",
        "",
        "   ",
        "ＢＩＧＱＵＥＲＹ　ＴＡＢＬＥ",
        "café",
    ]:
        add("check_duplicate", vault, query)
        add("check_duplicate", vault, query, limit=1)
        add("check_duplicate", vault, query, limit=0)
    add("check_duplicate", empty, "AcmeCorp")
    add("check_duplicate", missing, "AcmeCorp")
    add("check_duplicate", vault, "Acme")
    add("check_duplicate", vault, 5)
    add("check_duplicate", 5, "Acme")

    print("\n".join(json.dumps(case, ensure_ascii=False) for case in OUT))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
