# Knowledge Compiler Rust Migration Map

## Snapshot

- **Branch:** `rust/port`
- **Base:** fork `main` at `8d6e9e017b32` (`v1.3.2`)
- **Canonical implementation:** Python remains authoritative until each Rust unit passes replay parity.
- **Safety boundary:** recording and whole-app scaffolding were run in the isolated `scratch` checkout with repository fixtures and test data only.

## Ported and gated

| Source unit | Rust crate | Exports in Rust | Cases | Result |
| --- | --- | ---: | ---: | --- |
| `scripts/hooks/log_tool_failure.py` | `rust/log-tool-failure-rs` (PyO3) | 5 | 328 | `rust-anything gate`: PASS; `diff`: 328/328 |

Ported exports:

- `detect_harness`
- `get_plugin_data_dir`
- `resolve_default_trace_file`
- `redact_secrets`
- `process_hook`

The command-line `main` remains Python for this unit. The generated whole-app front door is the future command boundary.

## Whole-app front door

The generated `rust/app` front door currently records 12 CLI routes and delegates them to the original Python implementation. The complete recorded corpus contains 526 cases.

- Replay: **526/526 pass**
- Fallback: **100.0% (526/526)**
- Rust units wired into the front door: **0**

Therefore the pass count is compatibility evidence for the scaffold, not evidence of Rust coverage.

## Not yet ported

`rust-anything map` reports these areas as remaining:

- `scripts/` — approximately 26,854 LOC, 167 exports, readiness 0
- `skills/ingest/scripts/` — approximately 1,614 LOC, 23 exports, readiness 0
- `skills/wikiskill/scripts/` — approximately 568 LOC, 2 exports, readiness 41
- `sidecars/vault_graph/` — approximately 33 LOC, no exports, readiness 100
- `rust/tools/` — recorder/replay support code, not an application unit

## Acceptance status

The hook unit is complete and reproducible. The whole application is **not yet** at the requested pure-Rust finish line: the front door still has 100% fallback, and `app lift` must remain blocked until every routed unit is gated and replay fallback reaches 0%.
