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

"""Value-level parity checks for vault-query-rs.

    python3 rust/vault-query-rs/kc_verify_vault_query.py

`cases.jsonl` records the string-only behavior and the `AttributeError`
contracts for the path-taking functions. This script proves the real `Path`
behavior side by side: `extract_note_fields` on a file, `iter_vault_markdown_files`
with subdirs/include_raw/symlinks, multi-field BM25 scoring, `search_vault`
with a `Path`, and `check_duplicate`.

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


RELEASE = """---
title: "Release Pattern"
type: pattern
status: stable
tags:
  - release
  - deployment
aliases: [RP, "Release Playbook"]
created: 2026-01-01
updated: 2026-01-02
---
# Release Pattern

## Deployment Checklist

Use Cloud Run and BigQuery for releases.

See [[wiki/concepts/Clean Note]] and [[Cloud Run|the runtime]].

```bash
kubectl apply -f release.yaml
```

<!-- hidden comment -->
"""

BIGQUERY = """---
title: "BigQuery Table"
type: concept
status: deprecated
tags: [data, gcp]
aliases:
  - BQ Table
updated: 2020-01-01
---
# BigQuery Table

## Partitioning

AcmeCorp uses /home/alice/raw/note.md and HTTPServerV2.

## 日本語の見出し

BigQueryTable and cloud spanner references.
"""


def build_fixture(home: Path) -> None:
    v = home / "vault"
    write(v / "GEMINI.md", "# Vault\n")
    write(v / "wiki" / "patterns" / "Release Pattern.md", RELEASE)
    write(v / "wiki" / "concepts" / "BigQuery Table.md", BIGQUERY)
    write(
        v / "wiki" / "concepts" / "Clean Note.md",
        "---\ntype: concept\ntags:\n  - architecture\n---\n# Clean Note\n\n"
        "Generic pattern with [[Release Pattern]] and [[wiki/entities/Grand Trunk]].\n",
    )
    write(
        v / "wiki" / "concepts" / "Archive Old.md",
        "---\ntitle: \"Archive Old\"\ntype: pattern\nstatus: superseded\ntags: [archive]\n---\n"
        "# Archive Old\n\nSuperseded release notes.\n",
    )
    write(
        v / "wiki" / "concepts" / "No Frontmatter.md",
        "# No Frontmatter\n\nJust prose about BigQuery and Cloud Run.\n",
    )
    write(
        v / "wiki" / "entities" / "Grand Trunk.md",
        "---\ntitle: \"Grand Trunk\"\ntype: entity\nstatus: stable\ntags:\n  - customer\n---\n"
        "# Grand Trunk\n",
    )
    write(
        v / "wiki" / "concepts" / "Acme Notes.md",
        "---\ntitle: \"Acme Notes\"\ntype: concept\nstatus: stable\ntags: [notes]\n"
        "aliases: [ACME, AcmeCorp Notes]\n---\n# Acme Notes\n\n"
        "AcmeCorp notes with Northwind mention.\n",
    )
    write(
        v / "raw" / "note.md",
        "# Raw Note\n\nUnfenced raw content with AcmeCorp and <b>tags</b>.\n",
    )
    write(v / ".obsidian" / "ignored.md", "# Ignored\n\nAcmeCorp ignored.\n")
    write(v / "archive" / "old.md", "# Old Archive\n\nArchived content.\n")
    write(v / "wiki" / "concepts" / "empty.md", "")
    # Symlinked note and directory are skipped by iter_vault_markdown_files.
    try:
        (v / "wiki" / "concepts" / "Linked.md").symlink_to(v / "wiki" / "concepts" / "Clean Note.md")
        (v / "wiki" / "linkdir").symlink_to(v / "wiki" / "concepts", target_is_directory=True)
    except OSError:
        pass
    write(home / "empty-vault" / "README.txt", "empty\n")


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
        import vault_query as vq  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "vault-query-rs" / "python"))
        import vault_query_rs as vq  # type: ignore

    vault = home / "vault"
    empty = home / "empty-vault"
    missing = home / "missing-vault"
    checks: dict[str, object] = {}

    checks["tokenize"] = call(
        vq.tokenize_for_bm25,
        "HTTPServerV2 BigQueryTable 日本語の検索 Cloud Spanner",
    )
    checks["tokenize_diacritics"] = call(vq.tokenize_for_bm25, "café naïve résumé")
    checks["expand"] = call(
        vq.expand_customer_anonymization_variants,
        {"Acme Corp": "Enterprise Account", "Cloud Run": "Public", "HTTPServerV2": "Server"},
    )
    checks["normalize"] = call(vq.normalize_query_for_dlp, "ＡｃｍｅＣｏｒｐ café")
    checks["idf"] = call(vq.compute_bm25_idf, 10, 5)
    checks["snippet"] = call(
        vq.format_untrusted_raw_snippet,
        'raw/a&"b".md',
        "line one\n\tline two\v<bad>",
    )
    checks["extract_path"] = call(
        vq.extract_note_fields,
        vault / "wiki" / "patterns" / "Release Pattern.md",
    )
    checks["extract_path_missing"] = call(
        vq.extract_note_fields,
        vault / "wiki" / "concepts" / "not-there.md",
        "note",
    )
    checks["extract_content"] = call(
        vq.extract_note_fields,
        BIGQUERY,
        "wiki/concepts/BigQuery Table.md",
    )
    checks["iter_wiki"] = call(vq.iter_vault_markdown_files, vault)
    checks["iter_raw"] = call(vq.iter_vault_markdown_files, vault, include_raw=True)
    checks["iter_subdirs"] = call(
        vq.iter_vault_markdown_files,
        vault,
        subdirs=["wiki/concepts"],
    )
    checks["iter_subdirs_raw"] = call(
        vq.iter_vault_markdown_files,
        vault,
        subdirs=["raw"],
        include_raw=True,
    )
    checks["score_release"] = call(vq.score_notes_bm25, vault, "Release Pattern")
    checks["score_cloud"] = call(
        vq.score_notes_bm25,
        vault,
        "Cloud Run",
        include_raw=True,
        limit=3,
    )
    checks["score_subdirs"] = call(
        vq.score_notes_bm25,
        vault,
        "BigQuery Table",
        subdirs=["wiki/concepts"],
        limit=0,
    )
    checks["score_japanese"] = call(vq.score_notes_bm25, vault, "日本語", limit=1)
    checks["score_customers"] = call(vq.score_notes_bm25, vault, "AcmeCorp", limit=5)
    checks["score_k1"] = call(
        vq.score_notes_bm25,
        vault,
        "Cloud Run",
        k1=1.0,
        b=0.5,
        limit=2,
    )
    checks["score_missing"] = call(vq.score_notes_bm25, missing, "Cloud Run")
    checks["score_empty"] = call(vq.score_notes_bm25, empty, "Cloud Run")

    checks["search_path"] = call(vq.search_vault, vault, "Release Pattern", limit=2)
    checks["search_raw"] = call(
        vq.search_vault,
        vault,
        "raw content",
        include_raw=True,
        limit=2,
    )
    checks["search_subdirs"] = call(
        vq.search_vault,
        vault,
        "BigQuery",
        subdirs=["wiki/concepts"],
    )
    checks["search_empty"] = call(vq.search_vault, empty, "Cloud")
    checks["search_missing"] = call(vq.search_vault, missing, "Cloud")
    checks["search_unicode"] = call(vq.search_vault, vault, "日本語 検索", limit=1)
    checks["search_str"] = call(vq.search_vault, str(vault), "Cloud Run", limit=1)

    checks["dup_release"] = call(vq.check_duplicate, vault, "Release Pattern")
    checks["dup_bigquery"] = call(vq.check_duplicate, vault, "ＢＩＧＱＵＥＲＹ　ＴＡＢＬＥ")
    checks["dup_acme"] = call(vq.check_duplicate, vault, "AcmeCorp notes", limit=3)
    checks["dup_new"] = call(vq.check_duplicate, vault, "A completely new topic")
    checks["dup_empty"] = call(vq.check_duplicate, vault, "   ")
    checks["dup_missing"] = call(vq.check_duplicate, missing, "Release")
    checks["dup_empty_vault"] = call(vq.check_duplicate, empty, "Release")
    checks["dup_path_str"] = call(vq.check_duplicate, str(vault), "Release Pattern", limit=1)
    return checks


def run_in_subprocess(side: str, repo: str) -> dict[str, object]:
    proc = subprocess.run(
        [sys.executable, __file__, "--side", side, "--repo", repo],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"{side} failed: {proc.stderr[-4000:]}")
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
