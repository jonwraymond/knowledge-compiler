#!/usr/bin/env python3
"""Emit rust-anything app-record inputs for the knowledge-compiler console scripts.

One line per case: {"name", "args", "stdin"?, "env"?, "files"?}. Every case runs
`kc_run.py <script> ...` (see rust/tools/kc_run.py), so `args[0]` is the console
script name exactly as pip installs it. Fixtures are small, self-contained, and
either lift the repo's own example vault (`examples/starter-vault`) or inline
content adapted from the repo's tests (tests/test_v11_features.py,
tests/test_compiler_suite.py).

Regenerate with:  python3 rust/tools/kc_inputs.py > rust/tools/kc-inputs.jsonl
"""
from __future__ import annotations

import json
import sys

ENV = {"PYTHONHASHSEED": "0", "TZ": "Etc/UTC"}

# --- inline fixtures ---------------------------------------------------------
INIT_VAULT_INDEX = "---\nokf_version: \"0.3\"\ntitle: \"Knowledge Vault Index\"\ndescription: \"Master vault index.\"\n---\n\n# Index\n"
CUSTOM_INDEX = "---\nokf_version: \"0.3\"\ntitle: \"Custom Index\"\n---\n\n# Custom hand-written index\n"

TRANSCRIPT = "\n".join(
    json.dumps(row)
    for row in [
        {"type": "USER_INPUT", "content": "Deploy to Cloud Run"},
        {"type": "PLANNER_RESPONSE", "status": "ERROR", "content": "Encountered error in tool execution"},
        {"type": "USER_INPUT", "content": "That failed, use gcloud run deploy instead"},
    ]
) + "\n"

SECRET_TRANSCRIPT = "\n".join(
    json.dumps(row)
    for row in [
        {
            "type": "TOOL_RESULT",
            "status": "ERROR",
            "content": "Permission error with AIzaSyDummySecretToken12345678901234567 and Bearer eyJhbG...ummy",
            "tool_calls": [{"name": "run_command", "arguments": {"CommandLine": "curl -H 'ghp_1234567890abcdef1234567890abcdef'"}}],
        },
        {
            "type": "TOOL_RESULT",
            "status": "ERROR",
            "content": "Permission error again with AIzaSyDummySecretToken12345678901234567",
            "tool_calls": [{"name": "run_command", "arguments": {}}],
        },
        {
            "type": "USER_INPUT",
            "source": "USER_EXPLICIT",
            "content": "No, always use `--json` flag instead of plain text parsing.",
        },
    ]
) + "\n"

BASE_SKILL = (
    "---\nname: sample-skill\ndescription: Baseline test skill.\n---\n"
    "# Sample Skill\n\nStep 1: Run vault_lint --fix.\n"
)
CAND_ACCEPT = (
    "---\nname: sample-skill\ndescription: Improved test skill.\n---\n"
    "# Sample Skill\n\nStep 1: Run vault_lint --fix.\nStep 2: Pass --json for structured checks.\n"
)
CAND_REGRESS = (
    "---\nname: sample-skill\ndescription: Regressed test skill.\n---\n"
    "# Sample Skill\n\nStep 1: Pass --json for structured checks.\n"
)
EVAL_SUITE = json.dumps(
    {
        "cases": [
            {"id": "c1", "required_patterns": ["vault_lint --fix"], "forbidden_patterns": []},
            {"id": "c2", "required_patterns": ["--json"], "forbidden_patterns": []},
        ]
    }
)

# vault-lint --fix fixture: a concept note whose table cell holds unescaped pipes.
LINT_FIX_VAULT = {
    "fix-vault/index.md": INIT_VAULT_INDEX,
    "fix-vault/log.md": "# Log\n\n## 2026-01-01\n- **init** | created\n",
    "fix-vault/purpose.md": "---\ntitle: purpose\ntype: meta\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n\n# Purpose\n",
    "fix-vault/wiki/concepts/Pipe Table.md": (
        "---\ntitle: \"Pipe Table\"\ntype: concept\ndescription: \"A table that needs escaping.\"\nstatus: stable\n---\n\n"
        "# Pipe Table\n\n| Name | Meaning |\n| :--- | :--- |\n| a | b || c |\n"
    ),
    "fix-vault/wiki/concepts/Broken Link.md": (
        "---\ntitle: \"Broken Link\"\ntype: concept\ndescription: \"Links to a missing note.\"\nstatus: stable\n---\n\n"
        "# Broken Link\n\nSee [[Missing Note]].\n"
    ),
}

# vault-lint --migrate-v03 fixture: a minimal OKF v0.2 vault.
LEGACY_VAULT = {
    "legacy-vault/index.md": (
        "---\nokf_version: \"0.2\"\ntitle: \"Legacy Vault\"\n---\n\n# Legacy Index\n\n| Concept | Domain |\n| :--- | :--- |\n| [Legacy Note](wiki/concepts/Legacy Note.md) | data |\n"
    ),
    "legacy-vault/log.md": (
        "---\ntitle: \"Legacy Log\"\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n\n## 2026-01-01\n- **init** | created\n"
    ),
    "legacy-vault/wiki/concepts/Legacy Note.md": (
        "---\ntitle: \"Legacy Note\"\ntype: concept\nstatus: stable\nsources:\n  - \"raw/legacy-brief.md\"\nsuperseded_by: \"wiki/concepts/Replacement.md\"\n---\n\n# Legacy Note\n\nOld-style note with string sources.\n"
    ),
}

# vault-correct fixture: stale claim present in one concept note.
CORRECT_VAULT = {
    "correct-vault/index.md": INIT_VAULT_INDEX,
    "correct-vault/log.md": "# Log\n\n## 2026-01-01\n- **init** | created\n",
    "correct-vault/purpose.md": "---\ntitle: purpose\ntype: meta\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n\n# Purpose\n",
    "correct-vault/wiki/concepts/BigQuery.md": (
        "---\ntitle: \"BigQuery\"\ntype: entity\ndescription: \"Serverless analytics.\"\nstatus: stable\n---\n\n"
        "# BigQuery\n\nPartition pruning reduces scanned bytes in queries. The partition pruning habit keeps costs down.\n"
    ),
}

# vault-sync-patterns sanitize fixture.
SANITIZE_INPUT = (
    "---\ntitle: \"Sanitize Me\"\ntype: pattern\nstatus: stable\n---\n\n"
    "# Sanitize Me\n\nContact me at alice@example.com or +1 (555) 010-1234; token = ghp_1234567890abcdef1234567890abcdef.\n"
)


def case(name: str, args: list[str], files: dict[str, str] | None = None, env: dict[str, str] | None = None, stdin: str | None = None) -> dict:
    row = {"name": name, "args": args}
    if files:
        row["files"] = files
    row["env"] = {**ENV, **(env or {})}
    if stdin is not None:
        row["stdin"] = stdin
    return row


CASES: list[dict] = [
    # vault-init
    case("init-help", ["vault-init", "--help"]),
    case("init-usage-error", ["vault-init", "--nope"]),
    case("init-cwd", ["vault-init"]),
    case("init-target", ["vault-init", "--target", "demo-vault"]),
    case("init-target-json", ["vault-init", "--target", "demo-vault", "--json"]),
    case("init-short-flags", ["vault-init", "-t", "short-vault", "-f"]),
    case("init-unicode-target", ["vault-init", "--target", "démö-vault 🗄"]),
    case("init-target-is-file", ["vault-init", "--target", "pyproject.toml"]),
    case("init-existing-no-force", ["vault-init", "--target", "existing-vault"], files={"existing-vault/index.md": CUSTOM_INDEX}),
    case("init-existing-force", ["vault-init", "--target", "existing-vault", "--force"], files={"existing-vault/index.md": CUSTOM_INDEX}),
    # vault-lint
    case("lint-help", ["vault-lint", "--help"]),
    case("lint-usage-error", ["vault-lint", "--nope"]),
    case("lint-starter", ["vault-lint", "examples/starter-vault"]),
    case("lint-starter-json", ["vault-lint", "examples/starter-vault", "--json"]),
    case("lint-starter-strict", ["vault-lint", "examples/starter-vault", "--strict"]),
    case("lint-starter-mentions", ["vault-lint", "examples/starter-vault", "--mentions"]),
    case("lint-starter-dedup-manifest", ["vault-lint", "examples/starter-vault", "--dedup-manifest", "manifest.json"]),
    case("lint-missing-vault", ["vault-lint", "does-not-exist"]),
    case("lint-fix-fixture", ["vault-lint", "fix-vault", "--fix"], files=LINT_FIX_VAULT),
    case("lint-fix-fixture-json", ["vault-lint", "fix-vault", "--fix", "--json"], files=LINT_FIX_VAULT),
    case("lint-migrate-v03", ["vault-lint", "legacy-vault", "--fix", "--migrate-v03"], files=LEGACY_VAULT),
    # vault-correct
    case("correct-help", ["vault-correct", "--help"]),
    case("correct-usage-error", ["vault-correct", "--nope"]),
    case("correct-missing-stale", ["vault-correct", "BigQuery partitioning", "--stale", "missing phrase", "--vault-path", "examples/starter-vault"]),
    case("correct-dry-run", ["vault-correct", "BigQuery partition pruning reduces scanned bytes", "--stale", "partition pruning", "--vault-path", "examples/starter-vault"]),
    case("correct-dry-run-json", ["vault-correct", "BigQuery partition pruning reduces scanned bytes", "--stale", "partition pruning", "--vault-path", "examples/starter-vault", "--json"]),
    case("correct-apply", ["vault-correct", "Partition pruning keeps costs down", "--stale", "partition pruning habit", "--vault-path", "correct-vault", "--apply", "--reason", "routine correction"], files=CORRECT_VAULT),
    case("correct-apply-json", ["vault-correct", "Partition pruning keeps costs down", "--stale", "partition pruning habit", "--vault-path", "correct-vault", "--apply", "--json"], files=CORRECT_VAULT),
    # vault-query
    case("query-help", ["vault-query", "--help"]),
    case("query-usage-error", ["vault-query", "--nope"]),
    case("query-plain", ["vault-query", "bigquery partitioning", "--vault", "examples/starter-vault"]),
    case("query-json", ["vault-query", "bigquery partitioning", "--vault", "examples/starter-vault", "--json"]),
    case("query-check-duplicate", ["vault-query", "BigQuery", "--vault", "examples/starter-vault", "--check-duplicate"]),
    case("query-include-raw-limit", ["vault-query", "BigQuery", "--vault", "examples/starter-vault", "--include-raw", "--limit", "2"]),
    case("query-no-matches", ["vault-query", "zzzznotfoundzzz", "--vault", "examples/starter-vault"]),
    case("query-no-query-arg", ["vault-query", "--vault", "examples/starter-vault"]),
    case("query-unicode", ["vault-query", "BigQuery 🗄 café", "--vault", "examples/starter-vault"]),
    case("query-missing-vault", ["vault-query", "BigQuery", "--vault", "does-not-exist"]),
    # vault-extract
    case("extract-help", ["vault-extract", "--help"]),
    case("extract-usage-error", ["vault-extract", "--nope"]),
    case("extract-raw", ["vault-extract", "raw", "--vault", "examples/starter-vault"]),
    case("extract-raw-rebuild-cache", ["vault-extract", "raw", "--vault", "examples/starter-vault", "--rebuild-cache"]),
    case("extract-missing-target", ["vault-extract", "nope.md", "--vault", "examples/starter-vault"]),
    case("extract-plain-file", ["vault-extract", "examples/starter-vault/raw/bigquery-governance-notes.md", "--vault", "examples/starter-vault"]),
    # vault-sync-patterns
    case("sync-help", ["vault-sync-patterns", "--help"]),
    case("sync-audit-help", ["vault-sync-patterns", "audit", "--help"]),
    case("sync-sanitize-help", ["vault-sync-patterns", "sanitize", "--help"]),
    case("sync-share-help", ["vault-sync-patterns", "share", "--help"]),
    case("sync-pull-help", ["vault-sync-patterns", "pull", "--help"]),
    case("sync-init-repo-help", ["vault-sync-patterns", "init-repo", "--help"]),
    case("sync-usage-error", ["vault-sync-patterns", "--nope"]),
    case("sync-audit-starter", ["vault-sync-patterns", "audit", "--vault", "examples/starter-vault"]),
    case("sync-audit-starter-json", ["vault-sync-patterns", "audit", "--vault", "examples/starter-vault", "--json"]),
    case("sync-init-repo", ["vault-sync-patterns", "init-repo", "demo-patterns-repo", "--no-git"]),
    case("sync-sanitize-stdout", ["vault-sync-patterns", "sanitize", "dirty-note.md"], files={"dirty-note.md": SANITIZE_INPUT}),
    case("sync-sanitize-output", ["vault-sync-patterns", "sanitize", "dirty-note.md", "--output", "clean-note.md"], files={"dirty-note.md": SANITIZE_INPUT}),
    case("sync-share-dry-run", ["vault-sync-patterns", "share", "wiki/concepts/BigQuery Partitioning and Clustering.md", "--vault", "examples/starter-vault", "--repo-dir", "patterns-repo", "--dry-run"], files={"patterns-repo/notes.md": "# notes\n"}),
    # vault-sanitize-check
    case("sanitize-check-help", ["vault-sanitize-check", "--help"]),
    case("sanitize-check-usage-error", ["vault-sanitize-check", "--nope"]),
    case("sanitize-check-starter", ["vault-sanitize-check", "examples/starter-vault"]),
    case("sanitize-check-starter-json", ["vault-sanitize-check", "examples/starter-vault", "--json"]),
    case("sanitize-check-starter-strict", ["vault-sanitize-check", "examples/starter-vault", "--strict"]),
    case("sanitize-check-missing", ["vault-sanitize-check", "does-not-exist"]),
    # vault-analyze-trace
    case("analyze-help", ["vault-analyze-trace", "--help"]),
    case("analyze-usage-error", ["vault-analyze-trace", "--nope"]),
    case("analyze-missing-file", ["vault-analyze-trace", "nope.jsonl"]),
    case("analyze-transcript", ["vault-analyze-trace", "transcript.jsonl"], files={"transcript.jsonl": TRANSCRIPT}),
    case("analyze-transcript-json", ["vault-analyze-trace", "transcript.jsonl", "--json"], files={"transcript.jsonl": TRANSCRIPT}),
    case("analyze-propose", ["vault-analyze-trace", "transcript.jsonl", "--propose", "--proposal-dir", "proposals"], files={"transcript.jsonl": TRANSCRIPT}),
    case("analyze-secret-redaction", ["vault-analyze-trace", "secret-transcript.jsonl", "--propose", "--proposal-dir", "proposals"], files={"secret-transcript.jsonl": SECRET_TRANSCRIPT}),
    # vault-wikiskill-eval
    case("wikiskill-help", ["vault-wikiskill-eval", "--help"]),
    case("wikiskill-usage-error", ["vault-wikiskill-eval", "--nope"]),
    case("wikiskill-accept", ["vault-wikiskill-eval", "--baseline-skill", "base_SKILL.md", "--candidate-skill", "cand_accept_SKILL.md", "--eval-suite", "eval_suite.json", "--json"],
         files={"base_SKILL.md": BASE_SKILL, "cand_accept_SKILL.md": CAND_ACCEPT, "eval_suite.json": EVAL_SUITE}),
    case("wikiskill-regress", ["vault-wikiskill-eval", "--baseline-skill", "base_SKILL.md", "--candidate-skill", "cand_regress_SKILL.md", "--eval-suite", "eval_suite.json", "--json"],
         files={"base_SKILL.md": BASE_SKILL, "cand_regress_SKILL.md": CAND_REGRESS, "eval_suite.json": EVAL_SUITE}),
    # vault-hooks
    case("hooks-help", ["vault-hooks", "--help"]),
    case("hooks-status-help", ["vault-hooks", "status", "--help"]),
    case("hooks-usage-error", ["vault-hooks", "--nope"]),
    case("hooks-status", ["vault-hooks", "status"]),
    case("hooks-status-json", ["vault-hooks", "status", "--json"]),
    case("hooks-status-scope-config", ["vault-hooks", "status", "--scope", "workspace", "--config-dir", "demo-cfg"]),
    case("hooks-enable-workspace", ["vault-hooks", "enable", "--scope", "workspace", "--vault", "examples/starter-vault", "--config-dir", "demo-cfg", "--json"]),
    case("hooks-disable-workspace", ["vault-hooks", "disable", "--scope", "workspace", "--vault", "examples/starter-vault", "--config-dir", "demo-cfg", "--json"]),
    case("hooks-bad-action", ["vault-hooks", "explode"]),
    case("hooks-bad-vault", ["vault-hooks", "enable", "--scope", "workspace", "--vault", "missing-vault", "--json"]),
    # kc-install-plugin
    case("install-plugin-help", ["kc-install-plugin", "--help"]),
    case("install-plugin-usage-error", ["kc-install-plugin", "--nope"]),
    case("install-plugin-target-dir", ["kc-install-plugin", "--target-dir", "demo-target"]),
    # vault-graph
    case("graph-help", ["vault-graph", "--help"]),
    case("graph-usage-error", ["vault-graph", "--nope"]),
    case("graph-summary", ["vault-graph", "examples/starter-vault"]),
    case("graph-json", ["vault-graph", "examples/starter-vault", "--json"]),
    case("graph-export", ["vault-graph", "examples/starter-vault", "--export", "graph.html"]),
    case("graph-missing-vault", ["vault-graph", "does-not-exist"]),
]

for row in CASES:
    sys.stdout.write(json.dumps(row, ensure_ascii=False) + "\n")
