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

"""Curated deterministic inputs for `rust-anything record` on sync-patterns-rs.

    . rust/sync-patterns-rs/record-env.sh
    python3 rust/sync-patterns-rs/gen_inputs.py > rust/sync-patterns-rs/inputs.jsonl
    rust-anything record rust/sync-patterns-rs --count 0 --inputs rust/sync-patterns-rs/inputs.jsonl

`Path` arguments cross the JSON bridge as plain strings, so the corpus records
the real `AttributeError` / `TypeError` contracts for path-taking functions
(plus the string-only functions' full behavior). Value-level `Path` parity for
`build_entity_archetype_map`, `discover_customer_entities`, `sanitize_markdown`,
`audit_vault`, `collect_egress_customer_names`, `verify_pattern_egress_security`,
`share_pattern`, `open_pattern_pr`, `pull_patterns`, `update_target_index`,
`append_target_log`, `append_pull_log` and `init_patterns_repo` lives in
`kc_verify_sync_patterns.py`.
"""

from __future__ import annotations

import datetime
import hashlib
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


def sha24(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:24]


def main() -> int:
    home = Path(os.path.abspath(os.environ.get("SS_RECORD_HOME", str(Path(__file__).resolve().parents[2] / "ss-record-home"))))
    vault = str(home / "vault")
    shared = str(home / "shared-repo")
    share_target = str(home / "share-target")
    pull_src = str(home / "pull-src")
    pull_dest = str(home / "pull-dest")
    new_repo = str(home / "new-repo")
    empty_vault = str(home / "empty-vault")
    nested = str(home / "nested" / "a" / "b")
    gitrepo = str(home / "gitrepo")

    # get_plugin_data_dir
    add("get_plugin_data_dir")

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

    # lookup_sha256_archetype
    exact_acme = "exact:" + sha24("AcmeCorp")
    exact_spaced = "exact:" + sha24("Acme Corp")
    lower_acme = sha24("acme")
    add("lookup_sha256_archetype", "AcmeCorp")
    add("lookup_sha256_archetype", "AcmeCorp", {})
    add("lookup_sha256_archetype", "AcmeCorp", {exact_acme: "Mapped Customer"})
    add("lookup_sha256_archetype", "  Acme   Corp ", {exact_spaced: "Spaced"})
    add("lookup_sha256_archetype", "ACME", {lower_acme: "Lower Acme"})
    add("lookup_sha256_archetype", "   ")
    add("lookup_sha256_archetype", "AB", {"exact:" + sha24("AB"): "Short"})
    add("lookup_sha256_archetype", 5)

    # scan_sha256_entities_in_text
    spans_map = {
        exact_acme: "Mapped Customer",
        "exact:" + sha24("Acme Corp"): "Multi Word",
        "exact:" + sha24("Acme"):
            "Lower Acme" if False else "Short Acme",
    }
    add("scan_sha256_entities_in_text", "AcmeCorp wins", spans_map)
    add("scan_sha256_entities_in_text", "see Acme Corp today", spans_map)
    add("scan_sha256_entities_in_text", "AcmeCorp\nAcme Corp", spans_map)
    add("scan_sha256_entities_in_text", "Acme Corp", spans_map, 1)
    add("scan_sha256_entities_in_text", "AcmeCorp", {})
    add("scan_sha256_entities_in_text", "nothing here", spans_map)
    add("scan_sha256_entities_in_text", "Acme-Corp", spans_map)
    add("scan_sha256_entities_in_text", "Acme Corpx", spans_map)

    # load_custom_denylist
    add("load_custom_denylist")
    add("load_custom_denylist", "")
    add("load_custom_denylist", {})
    add("load_custom_denylist", "/no/such/vault")
    add("load_custom_denylist", 5)

    # find_vault_root (no None/"" cases: those read the recorder's cwd)
    add("find_vault_root", "/no/such/path")
    add("find_vault_root", 5)
    add("find_vault_root", [])

    # build_entity_archetype_map
    add("build_entity_archetype_map")
    add("build_entity_archetype_map", "")
    add("build_entity_archetype_map", {})
    add("build_entity_archetype_map", None, {"Foo": "Bar", "AcmeCorp": "Override"})
    add("build_entity_archetype_map", "/no/such/vault")
    add("build_entity_archetype_map", 5)

    # discover_customer_entities
    add("discover_customer_entities", "/no/such/vault")
    add("discover_customer_entities", {})
    add("discover_customer_entities", None)
    add("discover_customer_entities", 5)

    # is_path_blocked
    for rel in [
        "raw/note.md",
        "raw/assets/img.png",
        "/wiki/entities/AcmeCorp.md",
        "wiki/synthesis/weekly-resume-notes.md",
        "wiki/synthesis/1-1-notes.md",
        "wiki/synthesis/comp-plan.md",
        "wiki/synthesis/performance.md",
        "wiki/concepts/clean.md",
        "RAW/secret.md",
        "wiki/rawish.md",
        "",
    ]:
        add("is_path_blocked", rel)

    # check_content_security
    for content in [
        "nothing sensitive",
        "performance rating is high",
        "This has a Base Salary and promo packet",
        "total  compensation details",
        "Performance & Business Impact",
        "peer bonus and discretionary bonus",
        "base salary ranges",
    ]:
        add("check_content_security", content)

    # is_private_frontmatter_item_block
    arche = {"AcmeCorp": "Enterprise Commercial Account", "Northwind": "Retail Enterprise"}
    lower = {"acmecorp": "Enterprise Commercial Account", "northwind": "Retail Enterprise"}
    for lines in [
        ["- raw/secret.md"],
        ["- wiki/entities/AcmeCorp.md"],
        ["- [[AcmeCorp]]"],
        ["- [[Cloud Run]]"],
        ["- wiki/sources/source.md"],
        ["- /home/alice/file.md"],
        ["- [x](wiki/sources/a.md)"],
        ["- '/wiki/entities/unknown.md'"],
        ["- keep this note"],
        ["- 100%20encoded"],
        ["- wiki/synthesis/comp.md"],
        ["- x"],
        ["- custom"],
    ]:
        add(
            "is_private_frontmatter_item_block",
            lines,
            archetypes=arche,
            lower_archetypes=lower,
        )
    add(
        "is_private_frontmatter_item_block",
        ["- custom"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root="/no/such/vault",
    )
    add(
        "is_private_frontmatter_item_block",
        ["- custom"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root="",
    )
    add(
        "is_private_frontmatter_item_block",
        ["- raw/secret.md"],
        archetypes=arche,
        lower_archetypes=lower,
        vault_root="/no/such/vault",
    )
    add(
        "is_private_frontmatter_item_block",
        ["- custom"],
        archetypes={},
        lower_archetypes={},
        vault_root=5,
    )

    # sanitize_markdown (string-only behavior)
    md_cases = [
        "plain text",
        "visible <!-- hidden --> text",
        "zero\u200bwidth\u00adtext",
        "See [[AcmeCorp]] today",
        "See [[wiki/entities/AcmeCorp]] today",
        "See [[wiki/entities/Unknown Entity]] today",
        "See [[wiki/sources/Source One|my source]] today",
        "See [[wiki/synthesis/plan]] now",
        "See [[raw/note]] now",
        "See [[Cloud Run]] here",
        "See `[[AcmeCorp]]` in code",
        "```\n[[AcmeCorp]]\n```",
        "path /home/alice/vault/note.md here",
        "path /usr/local/google/home/bob/project/file.md here",
        "path /Users/carol/proj/file.txt here",
        "path /home/user here",
        "escaped [[AcmeCorp\\|Alias]] link",
        "prefix [[Northwind|NW]] suffix",
        "---\ntitle: Demo\nsources:\n  - raw/note.md\n  - wiki/concepts/keep.md\nauthors:\n  - human:jdoe\n---\nBody",
        "---\nauthors: [jdoe, Jane Doe]\n---\nBody",
        "---\nauthors:\n  - jdoe\n  - name: Jane Doe\n---\nBody",
        "---\nby: human:jdoe\n---\nBody",
        "---\nauthor: John Smith\n---\nBody",
        "---\nby: agent:other-agent\n---\nBody",
        "---\nsources: [raw/a.md, wiki/concepts/b.md]\n---\nBody",
        "---\nsources: [raw/a.md]\n---\nBody",
        "---\nsources: []\n---\nBody",
        "---\naliases:\n  - AcmeCorp\n---\nBody",
        "---\nx-kc-extends:\n  - /home/alice/note.md\n  - wiki/patterns/ok.md\n---\nBody",
        "---\ntitle: x\n---",
    ]
    for md in md_cases:
        add("sanitize_markdown", md)
    add("sanitize_markdown", "body", "x")
    add("sanitize_markdown", "[[AcmeCorp]]", None, {"Custom": "Custom Archetype"})
    add("sanitize_markdown", "[[AcmeCorp]]", None, None, [])

    # audit_vault
    add("audit_vault", "/no/such/vault")
    add("audit_vault", {})
    add("audit_vault", None)

    # collect_egress_customer_names
    add("collect_egress_customer_names")
    add("collect_egress_customer_names", "")
    add("collect_egress_customer_names", {})
    add("collect_egress_customer_names", "/no/such/vault")
    add("collect_egress_customer_names", 5)

    # verify_pattern_egress_security
    vg_cases = [
        "",
        "nothing sensitive here",
        "Contact alice@example.com for details",
        "Contact bob@example.org and carol@sub.example.com",
        "Contact alice@real.org now",
        "AcmeCorp appears here",
        "Northwind appears here",
        "token AIzaSyA1234567890abcdefghij",
        "token ya29.abcdefg",
        "token ghp_abcdefghijklmnopqrstuvwxyz0123",
        "token github_pat_abcdefghijklmnopqrstuvwxyz",
        "AKIAABCDEFGHIJKLMNOP",
        "-----BEGIN RSA PRIVATE KEY-----",
        "gs://my-bucket/path",
        "bug b/1234567 filed",
        "cl/7654321 reviewed",
        "see go/my-link and go/no-go",
        "path /home/alice/project/file.txt here",
        "amount $1,234.56 billed",
        "amount $1234.56 billed",
        "amount $12.50 not flagged",
        "author human:jdoe",
        "author human:cloud-ce ok",
        "human:cloud-ce and human:ce-name",
        "'''text'''",
        "'''\" ; stripped",
    ]
    for content in vg_cases:
        add("verify_pattern_egress_security", content)
    add("verify_pattern_egress_security", "AcmeCorp", None, "wiki/entities/AcmeCorp.md")
    add("verify_pattern_egress_security", "plain", None, "wiki/concepts/Clean.md")
    add("verify_pattern_egress_security", "plain", None, "/home/alice/file.md")
    add("verify_pattern_egress_security", "plain", None, "wiki/entities/a b.md")
    add("verify_pattern_egress_security", "plain", None, "go/feature-blueprint")
    add("verify_pattern_egress_security", "plain", None, "$9,999.00/report")
    add("verify_pattern_egress_security", "---\ntitle: AcmeCorp\ntags:\n  - AcmeCorp\n---\nbody")
    add("verify_pattern_egress_security", "---\naliases:\n  - AcmeCorp\n---\nbody")
    add("verify_pattern_egress_security", "body", "x")
    add("verify_pattern_egress_security", "body", "", "")

    # share_pattern (string inputs record the AttributeError contract)
    add("share_pattern", "wiki/concepts/x.md", share_target)
    add("share_pattern", "wiki/concepts/x.md", share_target, None, True)
    add("share_pattern", "wiki/concepts/x.md", share_target, "vault", True)
    add("share_pattern", 5, share_target, None, True)
    add("share_pattern", "wiki/concepts/x.md", share_target, None)

    # open_pattern_pr (string target is accepted; Path(pattern_file) is built)
    add("open_pattern_pr", "x.md", str(home / "vault"))
    add("open_pattern_pr", "x.md", str(home / "does-not-exist"))
    add("open_pattern_pr", "x.md", gitrepo, None, "-bad")
    add("open_pattern_pr", "x.md", gitrepo, None, "bad name")
    add("open_pattern_pr", "x.md", gitrepo, None, "ok-branch", "-bad-base")
    add("open_pattern_pr", "x.md", gitrepo, None, "ok-branch", "main", None, True)
    add("open_pattern_pr", "x.md", 5)
    add("open_pattern_pr", "x.md")

    # resolve_patterns_repo_dir
    add("resolve_patterns_repo_dir")
    add("resolve_patterns_repo_dir", "")
    add("resolve_patterns_repo_dir", vault)
    add("resolve_patterns_repo_dir", str(home / "does-not-exist"))
    add("resolve_patterns_repo_dir", None, "/no/such/vault")
    add("resolve_patterns_repo_dir", None, 5)
    add("resolve_patterns_repo_dir", 5)
    add("resolve_patterns_repo_dir", shared)

    # default_patterns_clone_target
    add("default_patterns_clone_target")
    add("default_patterns_clone_target", "")
    add("default_patterns_clone_target", "/tmp/custom-patterns")
    add("default_patterns_clone_target", 5)

    # ensure_patterns_repo
    add("ensure_patterns_repo")
    add("ensure_patterns_repo", None, None, None, False, False, True)
    add("ensure_patterns_repo", None, None, None, False, True, False)
    add("ensure_patterns_repo", None, None, None, True, False, False)
    add("ensure_patterns_repo", None, "ftp://bad", None, True, False, False)
    add("ensure_patterns_repo", "/no/such/repo", None, None, False, False, True)
    add("ensure_patterns_repo", shared, None, None, False, False, True)
    add("ensure_patterns_repo", shared, None, None, False, True, True)
    add("ensure_patterns_repo", share_target, None, None, False, False, False)
    add("ensure_patterns_repo", share_target, None, "/no/such/vault", False, False, False)

    # pull_patterns
    add("pull_patterns", pull_src, pull_dest, True)
    add("pull_patterns", pull_src, pull_dest, True, True)
    add("pull_patterns", "/no/such/source")
    add("pull_patterns", pull_src, 5, True)
    add("pull_patterns", 5)

    # update_target_index
    add("update_target_index", "/no/such/target", "wiki/concepts/x.md", "X")
    add("update_target_index", {}, "wiki/concepts/x.md", "X")
    add("update_target_index", None, "wiki/concepts/x.md", "X")

    # append_target_log
    add("append_target_log", "/no/such/target", "X", "wiki/concepts/x.md")
    add("append_target_log", {}, "X", "wiki/concepts/x.md")

    # append_pull_log
    add("append_pull_log", "/no/such/target", ["wiki/concepts/x.md"])
    add("append_pull_log", {}, [])

    # init_patterns_repo
    add("init_patterns_repo", "/no/such/new-repo-abs", False)
    add("init_patterns_repo", 5)
    add("init_patterns_repo", {})

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
