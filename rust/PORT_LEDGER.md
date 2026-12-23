# Port Ledger — knowledge-compiler (rust/port)

Live, append-only record of every gated unit. One row per unit. Update only after a successful gate + commit + push. Never rewrite history.

| Date (UTC) | Unit | Crate | Commit | Gate | Cases (type / value) | Fallback | Verification commands | Notes |
|------------|------|-------|--------|------|----------------------|----------|-----------------------|-------|
| 2026-12-09 | log_tool_failure | log-tool-failure-rs | `9f8fbfa` | 12/12, 328/328 (type-name), 9/9 (value) | 328 / 9 | 0.0% | `cargo fmt --check`, `cargo check --locked`, `cargo clippy -D warnings`, `cargo test`, `rust-anything gate . --json`, `kc_verify_paths.py` | Path parity proven via direct `kc_verify_paths.py` checks; driver patches non-durable by design |
| 2026-12-22 | scripts/vault_graph.py | vault-graph-rs | `9219df1` | 12/12, 3459/3459 (behavior) | 3459 / 0 | 0.0% | `source rust/vault-graph-rs/record-env.sh && rust-anything gate rust/vault-graph-rs --json` | Sidecar server imports this module; env script preserves RUSTUP_HOME/CARGO_HOME while overriding HOME |
| 2026-12-23 | scripts/hooks/session_sync.py | session-sync-rs | `1c37cef` | 12/12, 121/121 (behavior), 488/488 (value) | 121 / 488 | 0.0% | `. rust/session-sync-rs/record-env.sh && rust-anything gate rust/session-sync-rs --json`, `python3 rust/session-sync-rs/kc_verify_session_sync.py` | Helpers shared with `auto-sync-vault-rs` now live in plain crate `rust/kc-vault-shared` (2285 port lines + 509 generated/template lines standing for 1142 source lines across both units); env script clears stamp/lock state so cooldown cases replay deterministically |
| 2026-12-23 | skills/wikiskill/scripts/analyze_trace.py | analyze-trace-rs | `1336c14` | 12/12, 37/37 (behavior), 147/147 (value) | 37 / 147 | 0.0% | `. rust/analyze-trace-rs/record-env.sh && rust-anything gate rust/analyze-trace-rs --json`, `python3 rust/analyze-trace-rs/kc_verify_analyze_trace.py` | `analyze_transcript` takes str/Path; only error_log_path and proposal_dir call `expanduser` (a `~/...` transcript is a SystemExit(1) case); hook redactor is re-resolved from the caller `sys.path` per call (source caches at import); 147 value checks cover proposal file bytes/0600/0700, default error-log discovery (XDG_STATE_HOME, PLUGIN_DATA, KC_DATA_DIR, `~/.gemini` mtime scan), env vault + symlink guards, CRLF/invalid UTF-8, SystemExit(1); `main` stays Python |
| 2026-12-23 | skills/ingest/scripts/extract_source.py | extract-source-rs | `38f0569` | 12/12, 172/172 (behavior), 15/15 sections + 64/64 files (value) | 172 / 79 | 0.0% | `. rust/extract-source-rs/record-env.sh && rust-anything gate rust/extract-source-rs --json`, `python3 rust/extract-source-rs/kc_verify_extract_source.py` | Path parameters arrive as strings in the corpus, so the Path-taking extractors record their TypeError/AttributeError contract; `process_target` coerces `Path(...)` and covers PPTX/DOCX/XLSX/CSV/PDF/text extraction end-to-end. Ported ZIP safety checks, XML/HTML/CSV/PDF parsers and the library-shaped PPTX/DOCX/XLSX emulations in `src/port/{zipread,xml,html,ooxml,pdf,csv,util}.rs`; `record-env.sh` resets fixture vault copies and the synthetic HOME. Value checks use real `pathlib.Path` args through the shim and compare 15 result sections + 64 output files, normalizing wall-clock `extracted_at`/`mtime` and `rebuild_cache` digests of generated Markdown; PDF text layout for complex fonts is approximate (the empty-page fixture matches exactly). Re-apply `rust/tools/kc_generated.py` plus `src/lib.rs` OS-error mappings after `refresh`; `main` stays Python |
| 2026-12-23 | scripts/hooks/auto_sync_vault.py | auto-sync-vault-rs | `2e64f28` | 12/12, 1065/1065 (behavior), 442/442 (value) | 1065 / 442 | 0.0% | `. rust/auto-sync-vault-rs/record-env.sh && rust-anything gate rust/auto-sync-vault-rs --json`, `python3 rust/auto-sync-vault-rs/kc_verify_auto_sync.py` | Corrected row (the earlier row for 5968058 claimed 12/12, but size failed at 3.2x, 2241/706); fixed by importing pypath/pystr/pytext/proc/merge/gitops from `rust/kc-vault-shared` instead of carrying duplicates (now 0.9x, 607 lines); value evidence from `kc_verify_auto_sync.py` throwaway repos/subprocesses |
| 2026-12-23 | scripts/vault_hooks.py | vault-hooks-rs | `873af33` | 12/12, 77/77 (behavior), 96/96 (value) | 77 / 96 | 0.0% | `. rust/vault-hooks-rs/record-env.sh && rust-anything gate rust/vault-hooks-rs --json`, `python3 rust/vault-hooks-rs/kc_verify_vault_hooks.py` | Self-contained scripts/ module (no sibling imports); `record-env.sh` rebuilds the fixture `hooks.json` tree under a synthetic HOME every run because `set_hooks_state` rewrites those files, and preserves RUSTUP_HOME/CARGO_HOME; the 96 value checks compare `resolve_plugin_dir`/`resolve_user_config_dir` path strings, every status dict, the written `hooks.json` bytes and modes, symlink/array/read-only refusals, and ~user RuntimeError; `main` stays Python |
| 2026-12-23 | scripts/install_plugin.py | install-plugin-rs | `145b93e` | 12/12, 22/22 (behavior), 32/32 (value) | 22 / 32 | 0.0% | `. rust/install-plugin-rs/record-env.sh && rust-anything gate rust/install-plugin-rs --json`, `python3 rust/install-plugin-rs/kc_verify_install_plugin.py` | `Path` parameters are called directly by the source, so the recorded corpus carries their `AttributeError` strings plus `detect_installed_harnesses`'s real detection; `kc_verify_install_plugin.py` passes real `Path` objects into two miniature fixture checkouts and compares returned dicts, every installed file's bytes and modes, the legacy sidecar removal, hook toggles and the marketplace bundle; `record-env.sh` rebuilds the fixture HOME (harness markers, prior `hooks.json`, stale sidecar); hook helpers duplicated from `vault-hooks-rs` because two PyO3 crates cannot link each other; `main` stays Python |
| — | — | — | — | — | — | — | — | — | (next row appended after next gated unit) |

**Whole-app replay**  
526/526 cases, 100.0% fallback (not lifted). Command: `rust-anything app replay . --build rust/app/target/debug/knowledge-compiler`.

**CI exclusions (committed)**  
`pyproject.toml` `[tool.ruff] exclude = ["rust/app-cases", "rust/log-tool-failure-rs/.rust-anything"]` — recorded fixture trees contain syntax placeholders and are not maintained source.

**Known limitations (documented, not bugs)**  
- Corpus Path results remain `{"$repr":"PosixPath"}` (recorder driver regeneration). Value evidence is the 9 direct checks.  
- 14 OSS compliance violations remain on generated/recorded files + deliberate dummy secret-shaped literals (intentional test data).  
- 2 pre-existing EROFS test failures on root (baseline).

**Next planned**  
Wave 0 leaf modules listed in `PORTING.md`.

**Blocked attempt (not a gated row)**
| Date (UTC) | Unit | Command | Exit | Pass counts | Why stopped |
|------------|------|---------|------|-------------|-------------|
| 2026-12-20 | `sidecars/vault_graph/` | `rust-anything bridge . 'sidecars/vault_graph/' -o rust/vault-graph-sidecar-rs --name vault-graph-sidecar-rs` | 2 | no crate, no record, no diff, no gate | `server.py` has no `def`/`class`. rust-anything: `unit sidecars/vault_graph/ exports no functions; bridge a unit with an exported function API`. No files written. |

**Next leaf the analysis names**
- Wave-0 `scripts/hooks/` is complete: `log_tool_failure.py`, `auto_sync_vault.py`, `session_sync.py` are gated (`__init__.py` exports no functions).
- Start-here #1 `skills/wikiskill/scripts/` is complete: `analyze_trace.py` is gated.
- Blocked: `rust/kc-vault-shared` gate fails only `size` (2285 Rust vs 436 Python lines, 5.2x). It is the shared plain library holding the hook helpers for two PyO3 crates plus the `init_vault.py` templates, but its size is measured against `scripts/init_vault.py`. It needs a split (init/template crate vs helpers crate) or a rust-anything generated-file allowance before it can show 12/12.
- Wave-0 `skills/ingest/scripts/extract_source.py` is gated (`extract-source-rs`).
- Open unit: `scripts/` (wave 1, 26854 lines across 16 files, readiness 0 including class inheritance and 11 PyPI dependencies).
