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

# Deterministic environment for `rust-anything record|diff|gate` on init-vault-rs.
#
#   . rust/init-vault-rs/record-env.sh
#
# Why it exists: `scripts/init_vault.py` resolves the target path it is given,
# writes its vault there and runs `git init` in it; the fixture targets live
# under a synthetic HOME so nothing touches the checkout or the real home.
# Every recording/replay run deletes and rebuilds those fixture targets
# first, so the "already exists" and "force" cases see the same tree.
#
# The absolute fixture paths are baked into `inputs.jsonl`, tying the
# recording to this checkout's location: re-record after moving it.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export IV_RECORD_HOME="${IV_RECORD_HOME:-$PARENT/iv-record-home}"
mkdir -p "$IV_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$IV_RECORD_HOME"
export TMPDIR="${IV_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME \
    OBSIDIAN_VAULT_PATH KC_VAULT_PATH KC_AUTO_PUSH

# Fresh fixture targets for every run.
rm -rf "$HOME"/kv-* "$HOME"/blocked* "$HOME"/link-vault
mkdir -p "$HOME"

# A vault that already has one starter file: `force=False` keeps it,
# `force=True` rewrites it.
mkdir -p "$HOME/kv-existing/wiki"
printf 'custom index\n' > "$HOME/kv-existing/index.md"

# A vault whose `purpose.md` path is a directory: `force=True` raises
# IsADirectoryError there.
mkdir -p "$HOME/kv-dir-blocked/purpose.md"

# A file where the vault directory should be: mkdir raises NotADirectoryError.
printf 'not a vault\n' > "$HOME/blocked"

# A symlinked vault root (`resolve()` follows it).
mkdir -p "$HOME/kv-real"
ln -sfn "$HOME/kv-real" "$HOME/link-vault"

cd "$REPO" || return 1
