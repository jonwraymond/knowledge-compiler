# Rust Migration Decisions

## Python remains canonical until parity

The Python implementation is retained as the behavioral oracle. A Rust unit is not wired into the public front door until its recorded cases, build, diff, and gate pass.

## Isolated recording

`rust-anything` recording, front-door scaffolding, and replay use the `scratch` checkout and repository fixtures only. No production credentials, real databases, production network, or unrelated environment files are part of the migration.

## Hook conversion boundary

`main` in `scripts/hooks/log_tool_failure.py` stays in Python while the five exported helpers are implemented in the PyO3 crate. This keeps the existing hook entry point stable while the public command boundary is migrated separately.

## Path and Python-truthiness compatibility

The port preserves two observable Python behaviors that are not represented by a plain JSON string or Rust boolean:

- falsy payloads become an empty object before harness detection;
- path results cross the generated JSON bridge with an explicit `{"$path": ...}` marker and are reconstructed as `pathlib.Path` values.

The generated `pyconv.rs` contains the corresponding `$path` conversion arm. This is a documented generated-code deviation and must be rechecked if the bridge generator is refreshed.

## Front-door coverage is reported separately from replay

A passing front-door replay with fallback is not a Rust port. The migration report always lists case count, fallback count, gated units, and pure-Rust-lift status separately.

## GitHub scope

Changes are pushed only to `jonwraymond/knowledge-compiler` on `rust/port`. Upstream `GoogleCloudPlatform/knowledge-compiler` and upstream PR #8 are read-only and untouched. No merge or force-push is performed.
