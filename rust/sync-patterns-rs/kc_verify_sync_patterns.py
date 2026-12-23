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

"""Value-level parity checks for sync-patterns-rs.

    python3 rust/sync-patterns-rs/kc_verify_sync_patterns.py

`cases.jsonl` records the string-only behavior plus the `AttributeError` /
`TypeError` contracts for the path-taking functions (a plain string is what the
JSON bridge carries). This script proves the real `Path` behavior side by side:
entity discovery / archetype maps, `sanitize_markdown`, `audit_vault`, the
fail-closed egress checks, `share_pattern` writes, `pull_patterns`, index/log
updates, `init_patterns_repo`, `ensure_patterns_repo` and the dry-run PR plan.

Each side runs in a fresh subprocess with its own throwaway HOME, fixture
vault and git repository; both print one JSON object and every key must agree
exactly after the fixture root is replaced with `$HOME`.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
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


def build_fixture(home: Path) -> None:
    plugin = home / "plugin-data"
    plugin.mkdir(parents=True, exist_ok=True)
    write(
        plugin / "denylist.json",
        '{"customer_archetypes": {"Vandelay Industries": "Import/Export Enterprise"},'
        ' "denylist": ["Soylent Corp", 42]}',
    )
    vault = home / "vault"
    write(vault / "GEMINI.md", "# Vault\n")
    write(
        vault / "tables" / "customers.md",
        "| Customer Account | Industry |\n"
        "| :--- | :--- |\n"
        "| [[wiki/entities/Grand Trunk|Grand Trunk Co]] | Logistics |\n"
        "| [[Cloud Run]] | Cloud |\n"
        "| Plain Customer | /industry/healthcare-provider |\n",
    )
    write(
        vault / "wiki" / "entities" / "Grand Trunk.md",
        "---\ntype: entity\ntags:\n  - entity/customer\ntitle: \"Grand Trunk\"\n"
        "aliases: [GT Freight, \"Grand Trunk Co\"]\n---\n# Grand Trunk\n",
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
        vault / "wiki" / "concepts" / "Customer Mention.md",
        "---\ntype: concept\n---\n# Customer Note\n\n"
        "AcmeCorp uses /home/alice/vault/raw/note.md and links [[wiki/entities/Grand Trunk|GT]].\n",
    )
    write(
        vault / "wiki" / "concepts" / "Blocked Content.md",
        "---\ntype: concept\n---\n# Blocked\n\nThis contains a base salary discussion.\n",
    )
    write(
        vault / "wiki" / "patterns" / "Release Pattern.md",
        "---\ntype: pattern\ntitle: Release Pattern\nupdated: 2026-01-02\n"
        "sources:\n  - raw/note.md\n  - wiki/entities/Grand Trunk.md\n"
        "authors:\n  - human:jdoe\naliases:\n  - RT\n---\n# Release Pattern\n\n"
        "See [[wiki/entities/Grand Trunk]] and [[wiki/sources/Source One|the source]].\n"
        "Also [[Cloud Run]] and [[Missing Public]] plus [[Private Sponsor]].\n"
        "Path /home/bob/project/file.md and /usr/local/google/home/carol/x/y.md.\n"
        "<!-- hidden comment -->\nZero width: a\u200bb.\n",
    )
    write(
        vault / "wiki" / "patterns" / "Clean Pattern.md",
        "---\ntype: pattern\ntitle: Clean Pattern\nsources: []\n---\n"
        "# Clean Pattern\n\nGeneric content with [[Clean Note]].\n",
    )
    write(
        vault / ".knowledge-compiler" / "denylist.json",
        '{"denylist": ["Local Customer"]}',
    )
    write(vault / "raw" / "note.md", "raw\n")

    shared = home / "shared-repo"
    write(shared / "GEMINI.md", "# Shared\n")
    write(
        shared / "index.md",
        "---\nokf_version: \"0.3\"\n---\n# Master Index\n\n"
        "## 🔬 Core Concepts & Frameworks\n- Existing.\n\n"
        "## 🛠 Invariants & Engineering Patterns\n- Existing pattern.\n",
    )
    write(shared / "log.md", "# Operations Log\n\n## 2026-01-01\n- **init** | Repository Initialized.\n")
    write(shared / "wiki" / "concepts" / "Clean Note.md", "---\ntype: concept\n---\n# Existing\n")

    target = home / "share-target"
    write(target / "index.md", "# Target Index\n\n## 🔬 Core Concepts & Frameworks\n")
    write(target / "log.md", "# Target Log\n")
    (target / "wiki" / "concepts").mkdir(parents=True, exist_ok=True)

    write(
        home / "pull-src" / "wiki" / "concepts" / "New Pattern.md",
        "---\ntitle: New Pattern\nupdated: 2026-02-02\n---\n# New Pattern\n",
    )
    write(
        home / "pull-src" / "wiki" / "patterns" / "Fresh Pattern.md",
        "---\ntitle: Fresh Pattern\nupdated: 2026-02-02\n---\n# Fresh Pattern\n",
    )
    write(
        home / "pull-dest" / "wiki" / "concepts" / "New Pattern.md",
        "---\ntitle: New Pattern\nupdated: 2026-01-01\n---\n# Older Local Copy\n",
    )
    write(home / "pull-dest" / "GEMINI.md", "# Vault\n")
    write(
        home / "pull-dest" / "index.md",
        "# Vault Index\n\n## 🔬 Core Concepts & Frameworks\n",
    )
    write(home / "pull-dest" / "log.md", "# Vault Log\n")

    write(home / "empty-vault" / "README.txt", "empty\n")
    (home / "nested" / "a" / "b").mkdir(parents=True, exist_ok=True)

    gitrepo = home / "gitrepo"
    (gitrepo / "wiki" / "concepts").mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["git", "-C", str(gitrepo), "init", "-q"],
        check=True,
        capture_output=True,
    )


def tree_snapshot(root: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if "/.git/" in f"/{rel}" or rel == ".git":
            continue
        if path.is_file():
            out[rel] = path.read_text(encoding="utf-8", errors="replace")
        elif path.is_dir():
            out[rel + "/"] = "<dir>"
    return out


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


def run_side(side: str, repo: str) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    build_fixture(home)
    if side == "python":
        sys.path.insert(0, str(Path(repo) / "scripts"))
        import sync_patterns as sp  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "sync-patterns-rs" / "python"))
        import sync_patterns_rs as sp  # type: ignore

    vault = home / "vault"
    shared = home / "shared-repo"
    target = home / "share-target"
    pull_src = home / "pull-src"
    pull_dest = home / "pull-dest"
    empty_vault = home / "empty-vault"
    nested = home / "nested" / "a" / "b"
    gitrepo = home / "gitrepo"
    new_repo = home / "new-repo"
    sha_map = {
        "exact:" + hashlib.sha256(b"AcmeCorp").hexdigest()[:24]: "Mapped Customer",
    }
    arche = {"AcmeCorp": "Enterprise Commercial Account", "Northwind": "Retail Enterprise"}
    lower = {"acmecorp": "Enterprise Commercial Account", "northwind": "Retail Enterprise"}
    checks: dict[str, object] = {}

    checks["normalize_unicode"] = call(sp.normalize_shadow_view, "a\u200bb<!--x-->c\ufeff")
    checks["sha_lookup"] = call(sp.lookup_sha256_archetype, "AcmeCorp", sha_map)
    checks["sha_scan"] = call(sp.scan_sha256_entities_in_text, "see AcmeCorp wins", sha_map)
    checks["denylist_plugin"] = call(sp.load_custom_denylist)
    checks["denylist_vault"] = call(sp.load_custom_denylist, vault)
    checks["find_root_nested"] = call(sp.find_vault_root, nested)
    checks["find_root_empty"] = call(sp.find_vault_root, empty_vault)
    checks["archetype_map"] = call(sp.build_entity_archetype_map, vault)
    checks["archetype_map_custom"] = call(
        sp.build_entity_archetype_map, vault, {"Custom": "Custom Arch"}
    )
    checks["archetype_map_none"] = call(sp.build_entity_archetype_map)
    checks["discover_customers"] = call(sp.discover_customer_entities, vault)
    checks["collect_egress"] = call(sp.collect_egress_customer_names, vault)
    checks["collect_egress_none"] = call(sp.collect_egress_customer_names)
    checks["private_item_true"] = call(
        sp.is_private_frontmatter_item_block,
        ["- [[Grand Trunk]]"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root=vault,
    )
    checks["private_item_vault_stem"] = call(
        sp.is_private_frontmatter_item_block,
        ["- [[Source One]]"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root=vault,
    )
    checks["private_item_valid_targets"] = call(
        sp.is_private_frontmatter_item_block,
        ["- [[Clean Note]]"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root=vault,
        valid_targets={"Clean Note", "Clean Note.md"},
    )
    checks["private_item_missing_target"] = call(
        sp.is_private_frontmatter_item_block,
        ["- [[Unlisted]]"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root=vault,
        valid_targets={"Clean Note"},
    )
    checks["sanitize_release"] = call(
        sp.sanitize_markdown,
        (vault / "wiki" / "patterns" / "Release Pattern.md").read_text(encoding="utf-8"),
        vault,
        None,
        {"Existing", "Clean Note", "index.md", "index"},
    )
    checks["sanitize_customer"] = call(
        sp.sanitize_markdown,
        (vault / "wiki" / "concepts" / "Customer Mention.md").read_text(encoding="utf-8"),
        vault,
    )
    checks["sanitize_clean"] = call(
        sp.sanitize_markdown,
        (vault / "wiki" / "patterns" / "Clean Pattern.md").read_text(encoding="utf-8"),
        vault,
        None,
        {"Clean Note", "index.md"},
    )
    checks["audit_vault"] = call(sp.audit_vault, vault)
    # The source iterates `customer_names` as a set, so multiple matched names
    # appear in Python hash order; sort the findings so both sides compare.
    verify_release = call(
        sp.verify_pattern_egress_security,
        (vault / "wiki" / "patterns" / "Release Pattern.md").read_text(encoding="utf-8"),
        vault,
        "wiki/patterns/Release Pattern.md",
    )
    if "ok" in verify_release:
        verify_release["ok"] = sorted(verify_release["ok"])
    checks["verify_release"] = verify_release
    checks["verify_clean"] = call(
        sp.verify_pattern_egress_security,
        "generic text",
        vault,
        "wiki/concepts/Clean Note.md",
    )
    checks["verify_path_customer"] = call(
        sp.verify_pattern_egress_security,
        "generic text",
        vault,
        "wiki/entities/Grand Trunk.md",
    )
    checks["verify_path_private"] = call(
        sp.verify_pattern_egress_security,
        "generic text",
        vault,
        "wiki/synthesis/Synthesis One.md",
    )

    checks["share_dry_run"] = call(
        sp.share_pattern,
        vault / "wiki" / "patterns" / "Clean Pattern.md",
        target,
        vault,
        True,
    )
    checks["share_clean"] = call(
        sp.share_pattern,
        vault / "wiki" / "patterns" / "Clean Pattern.md",
        target,
        vault,
        False,
    )
    checks["share_tree"] = tree_snapshot(target)
    checks["share_release_dry"] = call(
        sp.share_pattern,
        vault / "wiki" / "patterns" / "Release Pattern.md",
        target,
        vault,
        True,
    )
    checks["share_outside"] = call(
        sp.share_pattern, home / "outside.md", target, vault, True
    )
    checks["share_not_concept"] = call(
        sp.share_pattern, vault / "wiki" / "entities" / "Grand Trunk.md", target, vault, True
    )

    checks["open_pr_dry"] = call(
        sp.open_pattern_pr,
        vault / "wiki" / "patterns" / "Clean Pattern.md",
        gitrepo,
        vault,
        "docs/share-clean",
        "main",
        "Test title",
        True,
    )
    checks["open_pr_not_git"] = call(
        sp.open_pattern_pr,
        vault / "wiki" / "patterns" / "Clean Pattern.md",
        target,
    )

    checks["pull_dry"] = call(sp.pull_patterns, pull_src, pull_dest, True, False)
    checks["pull_real"] = call(sp.pull_patterns, pull_src, pull_dest, False, False)
    checks["pull_tree"] = tree_snapshot(pull_dest)

    checks["resolve_explicit"] = call(sp.resolve_patterns_repo_dir, shared)
    checks["resolve_missing"] = call(sp.resolve_patterns_repo_dir, home / "nope")
    checks["resolve_none"] = call(sp.resolve_patterns_repo_dir)
    checks["clone_target"] = call(sp.default_patterns_clone_target, home / "clone-here")
    checks["clone_target_default"] = call(sp.default_patterns_clone_target)
    checks["ensure_existing"] = call(
        sp.ensure_patterns_repo, shared, None, None, True, False, False, 30
    )
    checks["ensure_dry_missing"] = call(
        sp.ensure_patterns_repo, None, None, None, True, True, True, 30
    )
    checks["ensure_auto_off"] = call(
        sp.ensure_patterns_repo, None, None, None, False, False, False, 30
    )

    checks["index_update"] = call(
        sp.update_target_index, target, "wiki/concepts/New Idea.md", "New Idea"
    )
    checks["index_dup"] = call(
        sp.update_target_index, target, "wiki/concepts/New Idea.md", "New Idea"
    )
    checks["index_tree"] = tree_snapshot(target)
    checks["log_append"] = call(
        sp.append_target_log, target, "New Idea", "wiki/concepts/New Idea.md"
    )
    checks["pull_log_append"] = call(
        sp.append_pull_log, target, ["wiki/concepts/New Idea.md"]
    )

    checks["init_repo"] = call(sp.init_patterns_repo, new_repo, False)
    checks["init_repo_tree"] = tree_snapshot(new_repo)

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

    work = Path(opts.work or Path(repo).parent / "ss-verify")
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
            "PLUGIN_DATA": str(home / "plugin-data"),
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
