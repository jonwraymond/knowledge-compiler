# Port Ledger — knowledge-compiler (rust/port)

Live, append-only record of every gated unit. One row per unit. Update only after a successful gate + commit + push. Never rewrite history.

| Date (UTC) | Unit | Crate | Commit | Gate | Cases (type / value) | Fallback | Verification commands | Notes |
|------------|------|-------|--------|------|----------------------|----------|-----------------------|-------|
| 2026-12-09 | log_tool_failure | log-tool-failure-rs | `9f8fbfa` | 12/12, 328/328 (type-name), 9/9 (value) | 328 / 9 | 0.0% | `cargo fmt --check`, `cargo check --locked`, `cargo clippy -D warnings`, `cargo test`, `rust-anything gate . --json`, `kc_verify_paths.py` | Path parity proven via direct `kc_verify_paths.py` checks; driver patches non-durable by design |
| — | — | — | — | — | — | — | — | (next row appended after next gated unit) |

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
