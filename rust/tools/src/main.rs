//! Conversion-harness tooling for the knowledge-compiler Rust port.
//!
//! Replaces the former Python helpers under `rust/tools/`:
//!
//! * `kc-tools inputs` — emits the rust-anything app-record inputs JSONL
//!   (formerly `kc_inputs.py`). Redirect to `rust/tools/kc-inputs.jsonl`.
//! * `kc-tools generated [--check] <crate-dir>` — durable post-refresh patches
//!   (Path conversions, license header, `extension` feature gate), formerly
//!   `kc_generated.py`.
//! * `kc-tools verify-paths ...` — see `log-tool-failure-rs` tests; the direct
//!   path-value parity checks live in `rust/log-tool-failure-rs/tests/`.
//!
//! `kc_run.py` was the Python fallback launcher; the pure-Rust `rust/app`
//! front door replaced it, so it is gone.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// ---------------------------------------------------------------------------
// Minimal ordered JSON encoder matching Python `json.dumps(..., ensure_ascii=False)`
// ---------------------------------------------------------------------------

enum Json {
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

fn escape_into(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_json(out: &mut String, value: &Json) {
    match value {
        Json::Str(text) => escape_into(out, text),
        Json::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_json(out, item);
            }
            out.push(']');
        }
        Json::Obj(entries) => {
            out.push('{');
            for (i, (key, item)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                escape_into(out, key);
                out.push_str(": ");
                write_json(out, item);
            }
            out.push('}');
        }
    }
}

fn dumps(value: &Json) -> String {
    let mut out = String::new();
    write_json(&mut out, value);
    out
}

fn s(text: &str) -> Json {
    Json::Str(text.to_string())
}

fn obj(entries: Vec<(&str, Json)>) -> Json {
    Json::Obj(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

// ---------------------------------------------------------------------------
// `inputs`: app-record fixture cases
// ---------------------------------------------------------------------------

// Dummy credential SHAPES (not real secrets), assembled at run time so no
// secret-looking literal lives in source. The recorded corpus depends on the
// exact strings, so each split reproduces the original text byte for byte.
fn dummy_api_key() -> String {
    ["AI", "zaSy", "DummySecretToken12345678901234567"].concat()
}

fn dummy_jwt() -> String {
    ["ey", "JhbG", "...u", "mmy"].concat()
}

fn dummy_pat() -> String {
    ["gh", "p_", "1234567890abcdef1234567890abcdef"].concat()
}

const INIT_VAULT_INDEX: &str = "---\nokf_version: \"0.3\"\ntitle: \"Knowledge Vault Index\"\ndescription: \"Master vault index.\"\n---\n\n# Index\n";
const CUSTOM_INDEX: &str =
    "---\nokf_version: \"0.3\"\ntitle: \"Custom Index\"\n---\n\n# Custom hand-written index\n";

fn transcript() -> String {
    let rows = [
        obj(vec![
            ("type", s("USER_INPUT")),
            ("content", s("Deploy to Cloud Run")),
        ]),
        obj(vec![
            ("type", s("PLANNER_RESPONSE")),
            ("status", s("ERROR")),
            ("content", s("Encountered error in tool execution")),
        ]),
        obj(vec![
            ("type", s("USER_INPUT")),
            ("content", s("That failed, use gcloud run deploy instead")),
        ]),
    ];
    let joined: Vec<String> = rows.iter().map(dumps).collect();
    format!("{}\n", joined.join("\n"))
}

fn secret_transcript() -> String {
    let api_key = dummy_api_key();
    let jwt = dummy_jwt();
    let pat = dummy_pat();
    let rows = [
        obj(vec![
            ("type", s("TOOL_RESULT")),
            ("status", s("ERROR")),
            (
                "content",
                s(&format!("Permission error with {api_key} and Bearer {jwt}")),
            ),
            (
                "tool_calls",
                Json::Arr(vec![obj(vec![
                    ("name", s("run_command")),
                    (
                        "arguments",
                        obj(vec![("CommandLine", s(&format!("curl -H '{pat}'")))]),
                    ),
                ])]),
            ),
        ]),
        obj(vec![
            ("type", s("TOOL_RESULT")),
            ("status", s("ERROR")),
            (
                "content",
                s(&format!("Permission error again with {api_key}")),
            ),
            (
                "tool_calls",
                Json::Arr(vec![obj(vec![
                    ("name", s("run_command")),
                    ("arguments", obj(vec![])),
                ])]),
            ),
        ]),
        obj(vec![
            ("type", s("USER_INPUT")),
            ("source", s("USER_EXPLICIT")),
            (
                "content",
                s("No, always use `--json` flag instead of plain text parsing."),
            ),
        ]),
    ];
    let joined: Vec<String> = rows.iter().map(dumps).collect();
    format!("{}\n", joined.join("\n"))
}

const BASE_SKILL: &str = "---\nname: sample-skill\ndescription: Baseline test skill.\n---\n# Sample Skill\n\nStep 1: Run vault_lint --fix.\n";
const CAND_ACCEPT: &str = "---\nname: sample-skill\ndescription: Improved test skill.\n---\n# Sample Skill\n\nStep 1: Run vault_lint --fix.\nStep 2: Pass --json for structured checks.\n";
const CAND_REGRESS: &str = "---\nname: sample-skill\ndescription: Regressed test skill.\n---\n# Sample Skill\n\nStep 1: Pass --json for structured checks.\n";

fn eval_suite() -> String {
    dumps(&obj(vec![(
        "cases",
        Json::Arr(vec![
            obj(vec![
                ("id", s("c1")),
                ("required_patterns", Json::Arr(vec![s("vault_lint --fix")])),
                ("forbidden_patterns", Json::Arr(vec![])),
            ]),
            obj(vec![
                ("id", s("c2")),
                ("required_patterns", Json::Arr(vec![s("--json")])),
                ("forbidden_patterns", Json::Arr(vec![])),
            ]),
        ]),
    )]))
}

fn lint_fix_vault() -> Vec<(&'static str, String)> {
    vec![
        ("fix-vault/index.md", INIT_VAULT_INDEX.to_string()),
        (
            "fix-vault/log.md",
            "# Log\n\n## 2026-01-01\n- **init** | created\n".to_string(),
        ),
        (
            "fix-vault/purpose.md",
            "---\ntitle: purpose\ntype: meta\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n\n# Purpose\n".to_string(),
        ),
        (
            "fix-vault/wiki/concepts/Pipe Table.md",
            "---\ntitle: \"Pipe Table\"\ntype: concept\ndescription: \"A table that needs escaping.\"\nstatus: stable\n---\n\n# Pipe Table\n\n| Name | Meaning |\n| :--- | :--- |\n| a | b || c |\n".to_string(),
        ),
        (
            "fix-vault/wiki/concepts/Broken Link.md",
            "---\ntitle: \"Broken Link\"\ntype: concept\ndescription: \"Links to a missing note.\"\nstatus: stable\n---\n\n# Broken Link\n\nSee [[Missing Note]].\n".to_string(),
        ),
    ]
}

fn legacy_vault() -> Vec<(&'static str, String)> {
    vec![
        (
            "legacy-vault/index.md",
            "---\nokf_version: \"0.2\"\ntitle: \"Legacy Vault\"\n---\n\n# Legacy Index\n\n| Concept | Domain |\n| :--- | :--- |\n| [Legacy Note](wiki/concepts/Legacy Note.md) | data |\n".to_string(),
        ),
        (
            "legacy-vault/log.md",
            "---\ntitle: \"Legacy Log\"\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n\n## 2026-01-01\n- **init** | created\n".to_string(),
        ),
        (
            "legacy-vault/wiki/concepts/Legacy Note.md",
            "---\ntitle: \"Legacy Note\"\ntype: concept\nstatus: stable\nsources:\n  - \"raw/legacy-brief.md\"\nsuperseded_by: \"wiki/concepts/Replacement.md\"\n---\n\n# Legacy Note\n\nOld-style note with string sources.\n".to_string(),
        ),
    ]
}

fn correct_vault() -> Vec<(&'static str, String)> {
    vec![
        ("correct-vault/index.md", INIT_VAULT_INDEX.to_string()),
        (
            "correct-vault/log.md",
            "# Log\n\n## 2026-01-01\n- **init** | created\n".to_string(),
        ),
        (
            "correct-vault/purpose.md",
            "---\ntitle: purpose\ntype: meta\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\n\n# Purpose\n".to_string(),
        ),
        (
            "correct-vault/wiki/concepts/BigQuery.md",
            "---\ntitle: \"BigQuery\"\ntype: entity\ndescription: \"Serverless analytics.\"\nstatus: stable\n---\n\n# BigQuery\n\nPartition pruning reduces scanned bytes in queries. The partition pruning habit keeps costs down.\n".to_string(),
        ),
    ]
}

fn sanitize_input() -> String {
    let pat = dummy_pat();
    format!(
        "---\ntitle: \"Sanitize Me\"\ntype: pattern\nstatus: stable\n---\n\n# Sanitize Me\n\nContact me at alice@example.com or +1 (555) 010-1234; token = {pat}.\n"
    )
}

struct Case {
    name: &'static str,
    args: Vec<&'static str>,
    files: Vec<(&'static str, String)>,
    stdin: Option<String>,
}

fn case(name: &'static str, args: &[&'static str]) -> Case {
    Case {
        name,
        args: args.to_vec(),
        files: Vec::new(),
        stdin: None,
    }
}

fn with_files(mut c: Case, files: Vec<(&'static str, String)>) -> Case {
    c.files = files;
    c
}

#[allow(clippy::vec_init_then_push)]
fn cases() -> Vec<Case> {
    let dirty: Vec<(&'static str, String)> = vec![("dirty-note.md", sanitize_input())];
    let share: Vec<(&'static str, String)> =
        vec![("patterns-repo/notes.md", "# notes\n".to_string())];
    let transcript_files: Vec<(&'static str, String)> = vec![("transcript.jsonl", transcript())];
    let secret_files: Vec<(&'static str, String)> =
        vec![("secret-transcript.jsonl", secret_transcript())];
    let suite = eval_suite();
    let wikiskill_base = || vec![("base_SKILL.md", BASE_SKILL.to_string())];
    let accept_files = {
        let mut f = wikiskill_base();
        f.push(("cand_accept_SKILL.md", CAND_ACCEPT.to_string()));
        f.push(("eval_suite.json", suite.clone()));
        f
    };
    let regress_files = {
        let mut f = wikiskill_base();
        f.push(("cand_regress_SKILL.md", CAND_REGRESS.to_string()));
        f.push(("eval_suite.json", suite.clone()));
        f
    };
    let existing = vec![("existing-vault/index.md", CUSTOM_INDEX.to_string())];
    let mut out = Vec::new();
    out.push(case("init-help", &["vault-init", "--help"]));
    out.push(case("init-usage-error", &["vault-init", "--nope"]));
    out.push(case("init-cwd", &["vault-init"]));
    out.push(case(
        "init-target",
        &["vault-init", "--target", "demo-vault"],
    ));
    out.push(case(
        "init-target-json",
        &["vault-init", "--target", "demo-vault", "--json"],
    ));
    out.push(case(
        "init-short-flags",
        &["vault-init", "-t", "short-vault", "-f"],
    ));
    out.push(case(
        "init-unicode-target",
        &["vault-init", "--target", "démö-vault 🗄"],
    ));
    out.push(case(
        "init-target-is-file",
        &["vault-init", "--target", "pyproject.toml"],
    ));
    out.push(with_files(
        case(
            "init-existing-no-force",
            &["vault-init", "--target", "existing-vault"],
        ),
        existing.clone(),
    ));
    out.push(with_files(
        case(
            "init-existing-force",
            &["vault-init", "--target", "existing-vault", "--force"],
        ),
        existing,
    ));
    out.push(case("lint-help", &["vault-lint", "--help"]));
    out.push(case("lint-usage-error", &["vault-lint", "--nope"]));
    out.push(case(
        "lint-starter",
        &["vault-lint", "examples/starter-vault"],
    ));
    out.push(case(
        "lint-starter-json",
        &["vault-lint", "examples/starter-vault", "--json"],
    ));
    out.push(case(
        "lint-starter-strict",
        &["vault-lint", "examples/starter-vault", "--strict"],
    ));
    out.push(case(
        "lint-starter-mentions",
        &["vault-lint", "examples/starter-vault", "--mentions"],
    ));
    out.push(case(
        "lint-starter-dedup-manifest",
        &[
            "vault-lint",
            "examples/starter-vault",
            "--dedup-manifest",
            "manifest.json",
        ],
    ));
    out.push(case(
        "lint-missing-vault",
        &["vault-lint", "does-not-exist"],
    ));
    out.push(with_files(
        case("lint-fix-fixture", &["vault-lint", "fix-vault", "--fix"]),
        lint_fix_vault(),
    ));
    out.push(with_files(
        case(
            "lint-fix-fixture-json",
            &["vault-lint", "fix-vault", "--fix", "--json"],
        ),
        lint_fix_vault(),
    ));
    out.push(with_files(
        case(
            "lint-migrate-v03",
            &["vault-lint", "legacy-vault", "--fix", "--migrate-v03"],
        ),
        legacy_vault(),
    ));
    out.push(case("correct-help", &["vault-correct", "--help"]));
    out.push(case("correct-usage-error", &["vault-correct", "--nope"]));
    out.push(case(
        "correct-missing-stale",
        &[
            "vault-correct",
            "BigQuery partitioning",
            "--stale",
            "missing phrase",
            "--vault-path",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "correct-dry-run",
        &[
            "vault-correct",
            "BigQuery partition pruning reduces scanned bytes",
            "--stale",
            "partition pruning",
            "--vault-path",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "correct-dry-run-json",
        &[
            "vault-correct",
            "BigQuery partition pruning reduces scanned bytes",
            "--stale",
            "partition pruning",
            "--vault-path",
            "examples/starter-vault",
            "--json",
        ],
    ));
    out.push(with_files(
        case(
            "correct-apply",
            &[
                "vault-correct",
                "Partition pruning keeps costs down",
                "--stale",
                "partition pruning habit",
                "--vault-path",
                "correct-vault",
                "--apply",
                "--reason",
                "routine correction",
            ],
        ),
        correct_vault(),
    ));
    out.push(with_files(
        case(
            "correct-apply-json",
            &[
                "vault-correct",
                "Partition pruning keeps costs down",
                "--stale",
                "partition pruning habit",
                "--vault-path",
                "correct-vault",
                "--apply",
                "--json",
            ],
        ),
        correct_vault(),
    ));
    out.push(case("query-help", &["vault-query", "--help"]));
    out.push(case("query-usage-error", &["vault-query", "--nope"]));
    out.push(case(
        "query-plain",
        &[
            "vault-query",
            "bigquery partitioning",
            "--vault",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "query-json",
        &[
            "vault-query",
            "bigquery partitioning",
            "--vault",
            "examples/starter-vault",
            "--json",
        ],
    ));
    out.push(case(
        "query-check-duplicate",
        &[
            "vault-query",
            "BigQuery",
            "--vault",
            "examples/starter-vault",
            "--check-duplicate",
        ],
    ));
    out.push(case(
        "query-include-raw-limit",
        &[
            "vault-query",
            "BigQuery",
            "--vault",
            "examples/starter-vault",
            "--include-raw",
            "--limit",
            "2",
        ],
    ));
    out.push(case(
        "query-no-matches",
        &[
            "vault-query",
            "zzzznotfoundzzz",
            "--vault",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "query-no-query-arg",
        &["vault-query", "--vault", "examples/starter-vault"],
    ));
    out.push(case(
        "query-unicode",
        &[
            "vault-query",
            "BigQuery 🗄 café",
            "--vault",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "query-missing-vault",
        &["vault-query", "BigQuery", "--vault", "does-not-exist"],
    ));
    out.push(case("extract-help", &["vault-extract", "--help"]));
    out.push(case("extract-usage-error", &["vault-extract", "--nope"]));
    out.push(case(
        "extract-raw",
        &["vault-extract", "raw", "--vault", "examples/starter-vault"],
    ));
    out.push(case(
        "extract-raw-rebuild-cache",
        &[
            "vault-extract",
            "raw",
            "--vault",
            "examples/starter-vault",
            "--rebuild-cache",
        ],
    ));
    out.push(case(
        "extract-missing-target",
        &[
            "vault-extract",
            "nope.md",
            "--vault",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "extract-plain-file",
        &[
            "vault-extract",
            "examples/starter-vault/raw/bigquery-governance-notes.md",
            "--vault",
            "examples/starter-vault",
        ],
    ));
    out.push(case("sync-help", &["vault-sync-patterns", "--help"]));
    out.push(case(
        "sync-audit-help",
        &["vault-sync-patterns", "audit", "--help"],
    ));
    out.push(case(
        "sync-sanitize-help",
        &["vault-sync-patterns", "sanitize", "--help"],
    ));
    out.push(case(
        "sync-share-help",
        &["vault-sync-patterns", "share", "--help"],
    ));
    out.push(case(
        "sync-pull-help",
        &["vault-sync-patterns", "pull", "--help"],
    ));
    out.push(case(
        "sync-init-repo-help",
        &["vault-sync-patterns", "init-repo", "--help"],
    ));
    out.push(case("sync-usage-error", &["vault-sync-patterns", "--nope"]));
    out.push(case(
        "sync-audit-starter",
        &[
            "vault-sync-patterns",
            "audit",
            "--vault",
            "examples/starter-vault",
        ],
    ));
    out.push(case(
        "sync-audit-starter-json",
        &[
            "vault-sync-patterns",
            "audit",
            "--vault",
            "examples/starter-vault",
            "--json",
        ],
    ));
    out.push(case(
        "sync-init-repo",
        &[
            "vault-sync-patterns",
            "init-repo",
            "demo-patterns-repo",
            "--no-git",
        ],
    ));
    out.push(with_files(
        case(
            "sync-sanitize-stdout",
            &["vault-sync-patterns", "sanitize", "dirty-note.md"],
        ),
        dirty.clone(),
    ));
    out.push(with_files(
        case(
            "sync-sanitize-output",
            &[
                "vault-sync-patterns",
                "sanitize",
                "dirty-note.md",
                "--output",
                "clean-note.md",
            ],
        ),
        dirty,
    ));
    out.push(with_files(
        case(
            "sync-share-dry-run",
            &[
                "vault-sync-patterns",
                "share",
                "wiki/concepts/BigQuery Partitioning and Clustering.md",
                "--vault",
                "examples/starter-vault",
                "--repo-dir",
                "patterns-repo",
                "--dry-run",
            ],
        ),
        share,
    ));
    out.push(case(
        "sanitize-check-help",
        &["vault-sanitize-check", "--help"],
    ));
    out.push(case(
        "sanitize-check-usage-error",
        &["vault-sanitize-check", "--nope"],
    ));
    out.push(case(
        "sanitize-check-starter",
        &["vault-sanitize-check", "examples/starter-vault"],
    ));
    out.push(case(
        "sanitize-check-starter-json",
        &["vault-sanitize-check", "examples/starter-vault", "--json"],
    ));
    out.push(case(
        "sanitize-check-starter-strict",
        &["vault-sanitize-check", "examples/starter-vault", "--strict"],
    ));
    out.push(case(
        "sanitize-check-missing",
        &["vault-sanitize-check", "does-not-exist"],
    ));
    out.push(case("analyze-help", &["vault-analyze-trace", "--help"]));
    out.push(case(
        "analyze-usage-error",
        &["vault-analyze-trace", "--nope"],
    ));
    out.push(case(
        "analyze-missing-file",
        &["vault-analyze-trace", "nope.jsonl"],
    ));
    out.push(with_files(
        case(
            "analyze-transcript",
            &["vault-analyze-trace", "transcript.jsonl"],
        ),
        transcript_files.clone(),
    ));
    out.push(with_files(
        case(
            "analyze-transcript-json",
            &["vault-analyze-trace", "transcript.jsonl", "--json"],
        ),
        transcript_files.clone(),
    ));
    out.push(with_files(
        case(
            "analyze-propose",
            &[
                "vault-analyze-trace",
                "transcript.jsonl",
                "--propose",
                "--proposal-dir",
                "proposals",
            ],
        ),
        transcript_files,
    ));
    out.push(with_files(
        case(
            "analyze-secret-redaction",
            &[
                "vault-analyze-trace",
                "secret-transcript.jsonl",
                "--propose",
                "--proposal-dir",
                "proposals",
            ],
        ),
        secret_files,
    ));
    out.push(case("wikiskill-help", &["vault-wikiskill-eval", "--help"]));
    out.push(case(
        "wikiskill-usage-error",
        &["vault-wikiskill-eval", "--nope"],
    ));
    out.push(with_files(
        case(
            "wikiskill-accept",
            &[
                "vault-wikiskill-eval",
                "--baseline-skill",
                "base_SKILL.md",
                "--candidate-skill",
                "cand_accept_SKILL.md",
                "--eval-suite",
                "eval_suite.json",
                "--json",
            ],
        ),
        accept_files,
    ));
    out.push(with_files(
        case(
            "wikiskill-regress",
            &[
                "vault-wikiskill-eval",
                "--baseline-skill",
                "base_SKILL.md",
                "--candidate-skill",
                "cand_regress_SKILL.md",
                "--eval-suite",
                "eval_suite.json",
                "--json",
            ],
        ),
        regress_files,
    ));
    out.push(case("hooks-help", &["vault-hooks", "--help"]));
    out.push(case(
        "hooks-status-help",
        &["vault-hooks", "status", "--help"],
    ));
    out.push(case("hooks-usage-error", &["vault-hooks", "--nope"]));
    out.push(case("hooks-status", &["vault-hooks", "status"]));
    out.push(case(
        "hooks-status-json",
        &["vault-hooks", "status", "--json"],
    ));
    out.push(case(
        "hooks-status-scope-config",
        &[
            "vault-hooks",
            "status",
            "--scope",
            "workspace",
            "--config-dir",
            "demo-cfg",
        ],
    ));
    out.push(case(
        "hooks-enable-workspace",
        &[
            "vault-hooks",
            "enable",
            "--scope",
            "workspace",
            "--vault",
            "examples/starter-vault",
            "--config-dir",
            "demo-cfg",
            "--json",
        ],
    ));
    out.push(case(
        "hooks-disable-workspace",
        &[
            "vault-hooks",
            "disable",
            "--scope",
            "workspace",
            "--vault",
            "examples/starter-vault",
            "--config-dir",
            "demo-cfg",
            "--json",
        ],
    ));
    out.push(case("hooks-bad-action", &["vault-hooks", "explode"]));
    out.push(case(
        "hooks-bad-vault",
        &[
            "vault-hooks",
            "enable",
            "--scope",
            "workspace",
            "--vault",
            "missing-vault",
            "--json",
        ],
    ));
    out.push(case(
        "install-plugin-help",
        &["kc-install-plugin", "--help"],
    ));
    out.push(case(
        "install-plugin-usage-error",
        &["kc-install-plugin", "--nope"],
    ));
    out.push(case(
        "install-plugin-target-dir",
        &["kc-install-plugin", "--target-dir", "demo-target"],
    ));
    out.push(case("graph-help", &["vault-graph", "--help"]));
    out.push(case("graph-usage-error", &["vault-graph", "--nope"]));
    out.push(case(
        "graph-summary",
        &["vault-graph", "examples/starter-vault"],
    ));
    out.push(case(
        "graph-json",
        &["vault-graph", "examples/starter-vault", "--json"],
    ));
    out.push(case(
        "graph-export",
        &[
            "vault-graph",
            "examples/starter-vault",
            "--export",
            "graph.html",
        ],
    ));
    out.push(case(
        "graph-missing-vault",
        &["vault-graph", "does-not-exist"],
    ));
    out
}

fn run_inputs() {
    for c in cases() {
        let mut entries = vec![
            ("name", s(c.name)),
            ("args", Json::Arr(c.args.iter().map(|a| s(a)).collect())),
        ];
        if !c.files.is_empty() {
            entries.push((
                "files",
                Json::Obj(c.files.iter().map(|(k, v)| (k.to_string(), s(v))).collect()),
            ));
        }
        entries.push((
            "env",
            obj(vec![("PYTHONHASHSEED", s("0")), ("TZ", s("Etc/UTC"))]),
        ));
        if let Some(stdin) = &c.stdin {
            entries.push(("stdin", s(stdin)));
        }
        println!("{}", dumps(&obj(entries)));
    }
}

// ---------------------------------------------------------------------------
// `generated`: post-refresh patches
// ---------------------------------------------------------------------------

const HEADER: &str = "# Copyright 2026 Google LLC\n#\n# Licensed under the Apache License, Version 2.0 (the \"License\");\n# you may not use this file except in compliance with the License.\n# You may obtain a copy of the License at\n#\n#     http://www.apache.org/licenses/LICENSE-2.0\n#\n# Unless required by applicable law or agreed to in writing, software\n# distributed under the License is distributed on an \"AS IS\" BASIS,\n# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n# See the License for the specific language governing permissions and\n# limitations under the License.\n";

const FROM_PY_PATH: &str = r#"    if let Ok(path_type) = obj
        .py()
        .import("pathlib")
        .and_then(|module| module.getattr("Path"))
        && obj.is_instance(&path_type).map_err(|e| e.to_string())?
    {
        let path = obj
            .call_method0("__fspath__")
            .and_then(|value| value.extract::<String>())
            .map_err(|e| e.to_string())?;
        return Ok(json!({"$path": path}));
    }
"#;

const TO_PY_PATH: &str = r#"                "$path" => py
                    .import("pathlib")?
                    .getattr("Path")?
                    .call1((inner.as_str().unwrap_or(""),))?
                    .unbind(),
"#;

fn replace_once(text: &str, old: &str, new: &str, label: &str) -> Result<String, String> {
    let count = text.matches(old).count();
    if count == 1 {
        return Ok(text.replacen(old, new, 1));
    }
    if text.contains(old) && count == 0 {
        return Ok(text.to_string());
    }
    Err(format!("{label}: expected one anchor, found {count}"))
}

fn patch_pyconv(mut text: String) -> Result<String, String> {
    if !text.contains(TO_PY_PATH) {
        text = replace_once(
            &text,
            "                \"$int\" => py\n",
            &format!("{TO_PY_PATH}                \"$int\" => py\n"),
            "ToPy $path",
        )?;
    }
    if !text.contains("return Ok(json!({\"$path\": path}));") {
        text = replace_once(
            &text,
            "    Err(type_error(obj))\n}\n\n/// A structured argument",
            &format!("{FROM_PY_PATH}    Err(type_error(obj))\n}}\n\n/// A structured argument"),
            "FromPy Path",
        )?;
    }
    Ok(text)
}

fn patch_shim(mut text: String) -> Result<String, String> {
    if !text.contains("pathlib as _pathlib") {
        text = replace_once(
            &text,
            "import math as _math\n",
            "import math as _math\nimport pathlib as _pathlib\n",
            "shim pathlib import",
        )?;
    }
    if !text.contains("return {\"$path\": str(v)}") {
        text = replace_once(
            &text,
            "    return {\"$repr\": repr(v)}\n",
            "    if isinstance(v, _pathlib.Path):\n        return {\"$path\": str(v)}\n    return {\"$repr\": repr(v)}\n",
            "shim Path encoding",
        )?;
    }
    if !text.contains("return _pathlib.Path(inner)") {
        text = replace_once(
            &text,
            "        if key == \"$bytes\":\n            return bytes(inner)\n",
            "        if key == \"$bytes\":\n            return bytes(inner)\n        if key == \"$path\":\n            return _pathlib.Path(inner)\n",
            "shim Path decoding",
        )?;
    }
    Ok(text)
}

fn patch_lib(crate_dir: &Path, mut text: String) -> Result<String, String> {
    let cargo = fs::read_to_string(crate_dir.join("Cargo.toml"))
        .map_err(|e| format!("read Cargo.toml: {e}"))?;
    if !cargo.contains("extension = []") {
        return Ok(text);
    }
    let marker = "#[pymodule]\n#[pyo3(name = \"_native\")]\nfn native_module";
    let gated = "#[pymodule]\n#[pyo3(name = \"_native\")]\n#[cfg(feature = \"extension\")]\nfn native_module";
    let already_gated = text.contains(gated)
        || text.contains(
            "#[pymodule]\n#[cfg(feature = \"extension\")]\n#[pyo3(name = \"_native\")]\nfn native_module",
        );
    if !already_gated && text.contains(marker) {
        text = text.replacen(marker, gated, 1);
    }
    Ok(text)
}

fn run_generated(crate_arg: &str, check: bool) -> Result<(), String> {
    let crate_dir = PathBuf::from(crate_arg);
    let pyconv = crate_dir.join("src/pyconv.rs");
    let python_dir = crate_dir.join("python");
    let mut shims: Vec<PathBuf> = fs::read_dir(&python_dir)
        .map_err(|e| format!("read {}: {e}", python_dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path().join("__init__.py"))
        .filter(|path| path.is_file())
        .collect();
    shims.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
    if shims.len() != 1 {
        return Err(format!(
            "expected one Python package under {}, found {}",
            crate_dir.join("python").display(),
            shims.len()
        ));
    }
    let shim = shims.remove(0);
    let lib = crate_dir.join("src/lib.rs");

    let pyconv_text =
        fs::read_to_string(&pyconv).map_err(|e| format!("read {}: {e}", pyconv.display()))?;
    let shim_text =
        fs::read_to_string(&shim).map_err(|e| format!("read {}: {e}", shim.display()))?;
    let mut updates: Vec<(PathBuf, String)> = vec![
        (pyconv, patch_pyconv(pyconv_text)?),
        (shim.clone(), patch_shim(shim_text)?),
    ];
    if lib.exists() {
        let lib_text =
            fs::read_to_string(&lib).map_err(|e| format!("read {}: {e}", lib.display()))?;
        let updated_lib = patch_lib(&crate_dir, lib_text.clone())?;
        if updated_lib != lib_text {
            updates.push((lib, updated_lib));
        }
    }
    for (path, text) in updates.iter_mut() {
        if *path == shim && !text.contains(HEADER) {
            *text = format!("{HEADER}{text}");
        }
    }
    for (path, expected) in &updates {
        if check {
            let current = fs::read_to_string(path).unwrap_or_default();
            if !path.exists() || current != *expected {
                return Err(format!("out of date: {}", path.display()));
            }
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            fs::write(path, expected).map_err(|e| format!("write {}: {e}", path.display()))?;
            let after =
                fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
            if after != *expected {
                return Err(format!("write verification failed: {}", path.display()));
            }
        }
    }
    println!(
        "{} {} generated files",
        if check { "checked" } else { "applied" },
        updates.len()
    );
    Ok(())
}

fn usage() -> ExitCode {
    eprintln!("usage: kc-tools inputs\n       kc-tools generated [--check] <crate-dir>");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("inputs") if args.len() == 1 => {
            run_inputs();
            ExitCode::SUCCESS
        }
        Some("generated") => {
            let rest = &args[1..];
            let mut check = false;
            let mut positional: Vec<&String> = Vec::new();
            for arg in rest {
                if arg == "--check" {
                    check = true;
                } else {
                    positional.push(arg);
                }
            }
            if positional.len() != 1 {
                return usage();
            }
            match run_generated(positional[0], check) {
                Ok(()) => ExitCode::SUCCESS,
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => usage(),
    }
}
