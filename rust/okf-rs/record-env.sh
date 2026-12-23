#!/usr/bin/env bash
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

# Deterministic environment for `rust-anything record|diff|gate` on okf-rs.
#
#   . rust/okf-rs/record-env.sh
#
# Why it exists: `scripts/okf.py` reads no environment variables and writes
# nothing, but `resolve_okf_path` checks real files under the bundle root the
# caller passes. The cases use a fixed fixture bundle under the synthetic HOME,
# so every run rebuilds that tree. The absolute fixture paths are baked into
# `inputs.jsonl`; re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export OKF_RECORD_HOME="${OKF_RECORD_HOME:-$PARENT/okf-record-home}"
mkdir -p "$OKF_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME for the
# fixture bundle.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$OKF_RECORD_HOME"
export TMPDIR="${OKF_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
export RUST_ANYTHING_NOW_MS=1700000000000
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset KC_HOOKS_CONFIG_DIR KC_PLUGIN_DIR KC_VAULT_PATH OBSIDIAN_VAULT_PATH \
    PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME \
    KC_AUTO_PUSH

# Fresh fixture bundle read by the `resolve_okf_path` cases.
FIX="$HOME/okf-fixtures"
rm -rf "$FIX"
mkdir -p "$FIX/bundle/notes/sub" "$FIX/bundle/sub" "$FIX/bundle/shared" "$FIX/bundle/notes/shared"
printf '# Index\n' > "$FIX/bundle/index.md"
printf '# A\n' > "$FIX/bundle/notes/a.md"
printf '# B\n' > "$FIX/bundle/notes/sub/b.md"
printf '# S\n' > "$FIX/bundle/s.md"
printf '# Shared\n' > "$FIX/bundle/shared/s.md"
printf '# Notes shared\n' > "$FIX/bundle/notes/shared/s.md"
printf '# X\n' > "$FIX/bundle/sub/x.md"
printf '# Empty\n' > "$FIX/bundle/notes/empty.md"
printf '# Space\n' > "$FIX/bundle/hello world.md"
printf '# Outside\n' > "$FIX/outside.md"
ln -s notes/a.md "$FIX/bundle/link.md"

cd "$REPO" || return 1
