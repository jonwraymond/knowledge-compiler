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

# Deterministic environment for `rust-anything record|diff|gate` on auto-sync-vault-rs.
#
#   . rust/auto-sync-vault-rs/record-env.sh
#
# Why it exists: `scripts/hooks/auto_sync_vault.py` reads HOME, TMPDIR,
# PLUGIN_DATA, KC_DATA_DIR, XDG_STATE_HOME, KC_VAULT_PATH, OBSIDIAN_VAULT_PATH
# and KC_AUTO_PUSH, and its `detect_harness` reads cwd; `find_lint_script`
# resolves against `__file__` (the checkout). Recording and replay must see the
# same values, and the debounce stamps / lock files the sync writes must not
# land in the real HOME or in /tmp (a small noexec tmpfs on some hosts).
#
# Known limitation: `find_lint_script`'s path result is tied to this checkout's
# location, and the recorder driver encodes every `Path` result as
# `{"$repr": "PosixPath"}`. Re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export ASV_RECORD_HOME="${ASV_RECORD_HOME:-$PARENT/asv-record-home}"
mkdir -p "$ASV_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME for the
# plugin data directory.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$ASV_RECORD_HOME"

export TMPDIR="${ASV_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

# rust-anything runs its driver with the `python` it finds first on PATH.
if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

# The module picks the data directory from the first non-empty of these, so
# leave them unset to exercise the `~/.local/share/knowledge-compiler` branch.
# Leave the vault path variables unset too: `get_default_vault_path` then
# checks `~/knowledge-vault` and `~/ObsidianVault` under the synthetic HOME.
unset PLUGIN_DATA ANTIGRAVITY_EXECUTABLE_DATA_DIR KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME KC_VAULT_PATH OBSIDIAN_VAULT_PATH KC_AUTO_PUSH \
    ANTIGRAVITY_SIDECAR_WEB_PORT ANTIGRAVITY_SIDECAR_UI_TOKEN

# Relative paths in generated inputs resolve against the working directory,
# which is also where `find_lint_script`'s `__file__` resolves.
cd "$REPO" || return 1
