# Rust Porting Playbook — knowledge-compiler

**Goal**: Migrate the Python codebase to Rust with per-unit parity evidence, frequent commits, direct pushes to the fork, and honest reporting. Python remains canonical until whole-app replay reaches 0% fallback.

**Scope rules**
- One engineer session per repository.
- Work in a local scratch checkout; keep unrelated paths untouched.
- Never merge, approve, close, force-push, or push to another person's PR branch.
- Direct push to the fork only (`jonwraymond/knowledge-compiler:rust/port`).
- Never touch PR #8.

**Disk guard**
- Refuse work if `/` > 80% used.
- Never build/run under `/tmp` (noexec 512 MiB tmpfs).

**Environment**
- Toolchain: rustc 1.100.0, cargo 1.100.0, rust-anything 3.3.0, Python 3.13.16.
- Branch: `rust/port`.
- Working tree root: `/home/hermes-exec/workspace/rust-anything-work/knowledge-compiler/scratch`.

## Per-Unit Proof Procedure

For every unit:

1. **Analyze** — run `rust-anything analyze` (or the `analyze` step from the MCP) to locate the unit and its imports/exports.
2. **Bridge** — `rust-anything bridge <unit>` (generates `rust/<crate>/src/port.rs` skeleton + bindings). Never hand-edit generated files except `src/port.rs`.
3. **Record** — `rust-anything record <unit>` on a clean copy (never production data). Record only against test data / localhost / mock servers. Preserve fixture whitespace and deliberate dummy secret-shaped strings.
4. **Implement** — edit ONLY `src/port.rs`. After every signature change run `rust-anything refresh <unit>`. Run `cargo check --locked` immediately.
5. **Prove** — 
   - `cargo fmt -- --check`
   - `cargo check --locked`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
   - `rust-anything diff <unit>` (must reach N/N)
   - `rust-anything gate <unit>` (12/12 checks, including 0 unsafe, no `unwrap`/`expect`/`panic!` in error paths, size ≤ 3× original)
6. **Commit** — commit only the crate, oracle/fixture, and map entries belonging to this unit. Write a commit message containing literal backticks or `$(...)` via `git commit -F <file>`. Push with `git push origin HEAD:refs/heads/rust/port`.
7. **Ledger** — record the exact commit SHA, gate output, case counts, and verification commands in the port ledger (below) and in the owning Todoist task.

**Value-level vs type-name-level evidence**
- Gate `behavior 328/328` is type-name level for `Path` results (the recorder driver falls back to `{"$repr": type(v).__name__}` on every run).
- Direct value-level proof lives in `rust/log-tool-failure-rs/tests/path_values.rs` (9/9 exact matches, including real `pathlib.Path` `cwd` arguments).
- Report both numbers honestly; never claim value-level parity from gate output alone.

**Known-diffs**
- Document any intended behavioural difference in `known-diffs.jsonl` (unit, case id, reason). A gate failure that is listed here is acceptable.

**Cleanup**
- After a unit is gated and committed, remove the disposable work copy and any generated crates that are not part of the final tree.
- Never leave `refresh-probe*` or other scratch directories.

## Port Ledger (live)

| Unit | Crate | Status | Commit | Gate | Cases | Notes |
|------|-------|--------|--------|------|-------|-------|
| `log_tool_failure` | `log-tool-failure-rs` | gated | `9f8fbfa` | 12/12, 328/328 (type), 9/9 value | 328 | Path parity proven via `rust/log-tool-failure-rs/tests/path_values.rs`; driver patches non-durable |
| (next) | — | pending | — | — | — | — |

**Whole-app status**
- 526/526 cases at 100% fallback (not yet lifted).
- Front door: 12 commands, `units: []`.

**CI status (repo own checks)**
- ruff: excluded recorded fixture trees (`rust/app-cases/`, `.rust-anything/`) — clean after exclusion.
- OSS compliance: 14 violations remain (missing headers on generated/recorded files + deliberate dummy secret-shaped literals).
- Unit tests: 2 pre-existing EROFS failures on root.
- Direct push only; no PR opened.

**Next wave plan**
- Wave 0 (leaf): `auto_sync_vault`, `session_sync`, sidecar server, `compile_graph_html`, `wikiskill_eval`, `analyze_trace`, `vault_hooks`, `init_vault`, `install_plugin`, `federation_provider`.
- Wave 1: `sanitize_check`, `vault_query`, `vault_correct`, `extract_source` + `skills/ingest`, `sync_patterns`, `vault_lint`, `okf`, `vault_graph`.

**Evidence sources (never guess)**
- Gate output, `rust/log-tool-failure-rs/tests/path_values.rs` 9/9, `rust-anything report`, commit SHAs, `git ls-remote`, CI job logs.
- All numbers above were produced by the commands listed in the per-unit procedure and verified on the live tree at the stated commit.

**Safety reminders**
- Never run against production, real credentials, or the homelab.
- Never delete `netseer/target` or `pipedream/target` without explicit OK.
- Never rewrite published history.
- Report only what the last tool output actually printed.
