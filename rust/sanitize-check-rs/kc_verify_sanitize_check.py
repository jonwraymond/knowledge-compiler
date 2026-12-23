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

"""Value-level parity checks for sanitize-check-rs.

    python3 rust/sanitize-check-rs/kc_verify_sanitize_check.py

`cases.jsonl` records the string-only behavior plus the `AttributeError`
contracts for the path-taking functions (a plain string is what the JSON
bridge carries). This script proves the real `Path` behavior side by side:
repo link targets, private entity wikilink detection and rewriting, scanning
with real files, and `run_sanitize_check` with and without `--fix`.

Each side runs in a fresh subprocess with its own throwaway HOME and fixture
vault/shared repositories; both print one JSON object and every key must agree
exactly after the fixture root is replaced with `$HOME`.
"""

from __future__ import annotations

import argparse
import json
import os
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


RELEASE_PATTERN = (
    "---\ntype: pattern\ntitle: Release Pattern\nupdated: 2026-01-02\n"
    "sources:\n  - raw/note.md\n  - wiki/entities/Grand Trunk.md\n"
    "authors:\n  - human:jdoe\naliases:\n  - RT\n---\n# Release Pattern\n\n"
    "See [[wiki/entities/Grand Trunk]] and [[wiki/sources/Source One|the source]].\n"
    "Also [[Cloud Run]] and [[Missing Public]] plus [[Private Sponsor]].\n"
    "Bare [[Grand Trunk]] and [[Source One]] and [[Synthesis One]].\n"
    "Table | [[wiki/entities/Grand Trunk\\|GT]] | x |\n"
    "Path /home/bob/project/file.md and /usr/local/google/home/carol/x/y.md.\n"
    "Code `[[wiki/entities/Grand Trunk]]` and\n```\n[[wiki/entities/Cloud Run]]\n```\n"
    "<!-- hidden comment -->\nZero width: a\u200bb.\n"
)


def build_fixture(home: Path) -> None:
    vault = home / "vault"
    write(vault / "GEMINI.md", "# Vault\n")
    write(
        vault / "tables" / "customers.md",
        "| Customer Account | Industry |\n| :--- | :--- |\n"
        "| [[wiki/entities/Grand Trunk|Grand Trunk Co]] | Logistics |\n"
        "| [[Cloud Run]] | Cloud |\n"
        "| Plain Customer | /industry/healthcare-provider |\n",
    )
    write(
        vault / "wiki" / "entities" / "Grand Trunk.md",
        "---\ntype: entity\ntags:\n  - entity/customer\n  - customer\n"
        "title: \"Grand Trunk\"\naliases: [GT Freight, \"Grand Trunk Co\"]\n---\n# Grand Trunk\n",
    )
    write(
        vault / "wiki" / "entities" / "Cloud Run.md",
        "---\ntype: entity\ntags:\n  - entity/public\ntitle: \"Cloud Run\"\n---\n# Cloud Run\n",
    )
    write(
        vault / "wiki" / "entities" / "Private Sponsor.md",
        "---\ntype: entity\ntags:\n  - private-equity\ntitle: \"Private Sponsor\"\n---\n# Sponsor\n",
    )
    write(
        vault / "wiki" / "entities" / "Industry Note.md",
        "---\ntype: entity\ntags:\n  - industry/saas-platform\ntitle: \"Industry Note\"\n---\n# SaaS\n",
    )
    write(
        vault / "wiki" / "entities" / "Other Team.md",
        "---\ntype: entity\ntitle: \"Other Team\"\n---\n# Internal team\n",
    )
    write(
        vault / "wiki" / "entities" / "Hidden.md",
        "---\ntags: [\"entity/customer\", \"other\"]\ntitle: \"Hidden\"\n---\n# Hidden\n",
    )
    write(vault / "wiki" / "sources" / "Source One.md", "---\ntype: source\n---\n# Source One\n")
    write(
        vault / "wiki" / "synthesis" / "Synthesis One.md",
        "---\ntype: synthesis\n---\n# Synthesis One\n",
    )
    write(
        vault / "wiki" / "concepts" / "Clean Note.md",
        "---\ntype: concept\ntags:\n  - architecture\n---\n# Clean Note\n\nGeneric pattern.\n",
    )
    write(
        vault / "wiki" / "patterns" / "Release Pattern.md",
        RELEASE_PATTERN,
    )
    write(
        vault / ".knowledge-compiler" / "denylist.json",
        '{"denylist": ["Local Customer"]}',
    )
    write(vault / "raw" / "note.md", "raw\n")

    shared = home / "shared-repo"
    write(shared / "GEMINI.md", "# Shared\n")
    write(shared / "README.md", "# Readme\n")
    write(
        shared / "index.md",
        "---\nokf_version: \"0.3\"\n---\n# Master Index\n\n"
        "## 🔬 Core Concepts & Frameworks\n- [[Clean Note]].\n\n"
        "## 🛠 Invariants & Engineering Patterns\n- [[Release Pattern]].\n"
        "Private: [[wiki/entities/Grand Trunk]] and [[raw/note]] and [[Missing Thing]].\n",
    )
    write(shared / "log.md", "# Operations Log\n\n## 2026-01-01\n- **init** | Repository Initialized.\n")
    write(
        shared / "wiki" / "concepts" / "Clean Note.md",
        "---\ntitle: \"Clean Note\"\ntype: concept\nstatus: stable\ntags:\n  - architecture\n"
        "created: 2026-01-01\nupdated: 2026-01-02\n---\n# Existing\n",
    )
    write(shared / "wiki" / "patterns" / "Release Pattern.md", RELEASE_PATTERN)
    write(
        shared / "wiki" / "entities" / "Grand Trunk.md",
        "---\ntitle: \"Grand Trunk\"\ntype: entity\nstatus: stable\ntags:\n  - customer\n"
        "created: 2026-01-01\nupdated: 2026-01-02\n---\n# Grand Trunk\n",
    )
    write(
        shared / "wiki" / "patterns" / "Broken Frontmatter.md",
        "---\ntitle: \"Broken\"\ntype: pattern\nstatus: weird\ntags: scalar\n---\n"
        "# Broken\n\nSee [[Clean Note]] and [[Nope]] and [[wiki/entities/Grand Trunk]].\n",
    )
    write(
        shared / "wiki" / "patterns" / "Obfuscated.md",
        "---\ntitle: \"Obfuscated\"\ntype: pattern\nstatus: stable\ntags:\n  - x\n"
        "created: 2026-01-01\nupdated: 2026-01-02\n---\n# Obfuscated\n\n"
        "Acme<!-- hidden -->Corp and a\u200cb\u00adc.\n"
        "Account 123456789012 and docs.google.com/document/d/abcdefghijklmnopqrstuvwxyz012345.\n"
        "See base salary and human:jdoe here.\n",
    )

    scan = home / "scan-repo"
    for rel, text in {
        "GEMINI.md": "# Scan\n",
        "index.md": (shared / "index.md").read_text(encoding="utf-8"),
        "wiki/patterns/Release Pattern.md": RELEASE_PATTERN,
        "wiki/patterns/Broken Frontmatter.md": (
            shared / "wiki" / "patterns" / "Broken Frontmatter.md"
        ).read_text(encoding="utf-8"),
        "wiki/patterns/Obfuscated.md": (
            shared / "wiki" / "patterns" / "Obfuscated.md"
        ).read_text(encoding="utf-8"),
        "wiki/concepts/Clean Note.md": (
            shared / "wiki" / "concepts" / "Clean Note.md"
        ).read_text(encoding="utf-8"),
    }.items():
        write(scan / rel, text)

    fix = home / "fix-repo"
    for rel in ["GEMINI.md", "index.md", "wiki/patterns/Release Pattern.md"]:
        text = (scan / rel).read_text(encoding="utf-8")
        write(fix / rel, text)


def tree_snapshot(root: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if path.is_file():
            out[rel] = path.read_text(encoding="utf-8", errors="replace")
        elif path.is_dir():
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
        import sanitize_check as sc  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "sanitize-check-rs" / "python"))
        import sanitize_check_rs as sc  # type: ignore

    vault = home / "vault"
    shared = home / "shared-repo"
    scan = home / "scan-repo"
    fix = home / "fix-repo"
    checks: dict[str, object] = {}

    release = (shared / "wiki" / "patterns" / "Release Pattern.md").read_text(encoding="utf-8")
    checks["normalize_unicode"] = call(
        sc.normalize_shadow_view, "a\u200bb<!--x-->c\ufeff\uff21"
    )
    checks["collect_targets"] = call(sc.collect_repo_link_targets, shared)
    checks["collect_targets_none"] = call(sc.collect_repo_link_targets, home / "missing-repo")
    checks["collect_targets_vault"] = call(sc.collect_repo_link_targets, vault)

    checks["detect_release"] = call(
        sc.detect_private_entity_wikilinks,
        release,
        vault_root=vault,
        valid_targets={"Clean Note", "Release Pattern"},
    )
    checks["detect_release_no_vault"] = call(
        sc.detect_private_entity_wikilinks, release
    )
    checks["detect_release_valid_list"] = call(
        sc.detect_private_entity_wikilinks,
        release,
        vault,
        ["Release Pattern", "Cloud Run"],
    )

    checks["rewrite_release"] = call(
        sc.rewrite_private_entity_wikilinks,
        release,
        vault_root=vault,
        valid_targets={"Clean Note", "Release Pattern", "index.md"},
    )
    checks["rewrite_release_no_vault"] = call(
        sc.rewrite_private_entity_wikilinks, release
    )

    crlf = (
        "---\r\ntype: pattern\r\ntitle: R\r\nsources:\r\n  - raw/note.md\r\n"
        "  - Clean Note.md\r\nx-kc-corroborates:\r\n  - wiki/entities/Grand Trunk.md\r\n"
        "  - Clean Note.md\r\nauthors:\r\n  - human:jdoe\r\n  - human:cloud-ce\r\n"
        "aliases:\r\n  - RT\r\n---\r\nBody [[wiki/entities/Grand Trunk|GT]]\r\n"
    )
    checks["rewrite_crlf"] = call(
        sc.rewrite_private_entity_wikilinks, crlf, vault_root=vault
    )
    flow = (
        "---\ntype: pattern\nsources: [raw/note.md, Clean Note.md]\n"
        "x-kc-corroborates: [wiki/entities/Grand Trunk.md, Clean Note] # c\n"
        "x-kc-complements:\n  - 'human:other'\n---\nBody\n"
    )
    checks["rewrite_flow"] = call(sc.rewrite_private_entity_wikilinks, flow, vault_root=vault)
    checks["rewrite_escaped_table"] = call(
        sc.rewrite_private_entity_wikilinks,
        "---\ntype: pattern\nsources: []\n---\n"
        "Table | [[wiki/entities/Grand Trunk\\|GT]] | [[wiki/entities/Grand Trunk]] |\n",
        vault,
    )
    checks["rewrite_code_and_public"] = call(
        sc.rewrite_private_entity_wikilinks,
        "---\ntype: pattern\n---\nCode `[[wiki/entities/Grand Trunk]]` stays.\n"
        "```\n[[wiki/entities/Cloud Run]]\n```\n"
        "Real [[wiki/entities/Grand Trunk#frag|GT]] and [[Cloud Run]] and [[Missing Public]]\n"
        "[[wiki/entities/Cloud Run]] and [[wiki/entities/Unknown Co]]\n"
        "HTTP [[https://example.com]] [[file:///tmp/a]]\n",
        vault,
        {"Cloud Run", "Release Pattern"},
    )
    checks["rewrite_human_and_names"] = call(
        sc.rewrite_private_entity_wikilinks,
        "---\ntype: pattern\n---\n"
        "Human human:jdoe and \"human:other\" and 'human:third' and human:cloud-ce\n"
        "AcmeCorp and acmecorp and Northwind and Contoso and Fabrikam\n"
        "Names: Acme Corp, Grand Trunk, Cloud Run\n",
        vault,
    )
    checks["rewrite_bare_private"] = call(
        sc.rewrite_private_entity_wikilinks,
        "---\ntype: pattern\n---\n"
        "Private [[raw/note]] and [[wiki/sources/Source One|src]] "
        "and [[wiki/synthesis/Synthesis One]]\n"
        "Bare [[Grand Trunk]] and [[Source One]] and [[Private Sponsor]]\n"
        "[[Synthesis One]] and [[wiki/skill-impact]] and [[sources/x]]\n",
        vault,
    )

    shared_targets = sc.collect_repo_link_targets(shared)
    checks["scan_release"] = call(
        sc.scan_markdown_file,
        shared / "wiki" / "patterns" / "Release Pattern.md",
        shared,
        shared_targets,
        None,
        vault,
        True,
    )
    checks["scan_index"] = call(
        sc.scan_markdown_file,
        shared / "index.md",
        shared,
        shared_targets,
        {"Local Customer"},
        vault,
        True,
    )
    checks["scan_broken"] = call(
        sc.scan_markdown_file,
        shared / "wiki" / "patterns" / "Broken Frontmatter.md",
        shared,
        shared_targets,
        None,
        vault,
        False,
    )
    checks["scan_obfuscated"] = call(
        sc.scan_markdown_file,
        shared / "wiki" / "patterns" / "Obfuscated.md",
        shared,
        shared_targets,
        None,
        vault,
        True,
    )
    checks["scan_clean"] = call(
        sc.scan_markdown_file,
        shared / "wiki" / "concepts" / "Clean Note.md",
        shared,
        shared_targets,
        None,
        vault,
        True,
    )
    checks["run_scan"] = call(
        sc.run_sanitize_check,
        [scan],
        scan,
        vault,
        True,
        False,
    )
    checks["run_scan_lax"] = call(
        sc.run_sanitize_check,
        [scan],
        scan,
        vault,
        False,
        False,
    )
    checks["run_fix"] = call(
        sc.run_sanitize_check,
        [fix],
        fix,
        vault,
        True,
        True,
    )
    checks["run_fixed_release"] = (fix / "wiki" / "patterns" / "Release Pattern.md").read_text(
        encoding="utf-8"
    )
    checks["run_fixed_index"] = (fix / "index.md").read_text(encoding="utf-8")
    checks["run_missing"] = call(
        sc.run_sanitize_check,
        [home / "not-there"],
        None,
        None,
        True,
        False,
    )
    checks["run_empty"] = call(sc.run_sanitize_check, [])
    checks["tree_fix"] = tree_snapshot(fix)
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
        result = norm(run_side(args.side, args.repo), home)
        print(json.dumps(result, indent=2, ensure_ascii=False))
        return 0

    repo = args.repo
    results = {}
    for side in ("python", "rust"):
        home = Path(os.environ["HOME"])
        # The side runs in its own fresh HOME: this process only clears it.
        home.mkdir(parents=True, exist_ok=True)
        for child in list(home.iterdir()):
            if child.is_dir():
                import shutil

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
