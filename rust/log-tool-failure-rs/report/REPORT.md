## `log-tool-failure-rs` in Rust

![log-tool-failure-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `scripts/hooks/log_tool_failure.py` (Python) |
| Recorded cases matched | 328 / 328 |
| Speedup, call included | 3.6x (geometric mean) |
| Fallback to the original | 0.0% (0 of 328 cases) |
| Switched on | off |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `detect_harness` | 11 | 13.3 µs | 2.8 µs | 4.7x |
| `get_plugin_data_dir` | 1 | 8.2 µs | 1.7 µs | 4.8x |
| `resolve_default_trace_file` | 11 | 10.6 µs | 2.0 µs | 5.3x |
| `redact_secrets` | 223 | 6.3 µs | 1.3 µs | 4.9x |
| `process_hook` | 82 | 672 ns | 676 ns | 1.0x |

Measured with `rust-anything report` on 13th Gen Intel(R) Core(TM) i9-13900H, 4 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
