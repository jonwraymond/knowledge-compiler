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

# Deterministic environment for `rust-anything record|diff|gate` on session-sync-rs.
#
#   . rust/session-sync-rs/record-env.sh
#
# Why it exists: `scripts/hooks/session_sync.py` reads HOME, TMPDIR, the vault
# and patterns paths, `KC_AUTO_INIT_VAULT`, `KC_ENABLE_GLOBAL_SYMLINK`,
# `KC_AUTO_REINSTALL_PLUGIN` and `KC_SYNC_COOLDOWN_SECONDS`, and its gate keeps
# timestamped stamps under the plugin data directory. Recording and replay must
# see the same values and the same empty stamp state; the stamps, lock files
# and any auto-initialized vault must not land in the real HOME.
#
# Known limitation: `_ensure_global_scripts_link` and `find_lint_script` resolve
# against this checkout's location, and the recorder driver encodes every
# `Path` result as `{"$repr": "PosixPath"}`. Re-record after moving the
# checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export SS_RECORD_HOME="${SS_RECORD_HOME:-$PARENT/ss-record-home}"
mkdir -p "$SS_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME for the
# plugin data directory.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$SS_RECORD_HOME"

export TMPDIR="${SS_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

# rust-anything runs its driver with the `python` it finds first on PATH.
if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

# Leave the vault/pattern paths unset so the defaults under the synthetic HOME
# are exercised, and keep the optional branches off.
unset PLUGIN_DATA ANTIGRAVITY_EXECUTABLE_DATA_DIR KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME KC_VAULT_PATH OBSIDIAN_VAULT_PATH KC_AUTO_PUSH \
    OKF_PATTERNS_PATH KC_COMPILER_REPO_PATH KC_AUTO_INIT_VAULT \
    KC_ENABLE_GLOBAL_SYMLINK KC_AUTO_REINSTALL_PLUGIN KC_SYNC_COOLDOWN_SECONDS \
    ANTIGRAVITY_SIDECAR_WEB_PORT ANTIGRAVITY_SIDECAR_UI_TOKEN

# The cooldown/debounce stamps carry timestamps and the lock files are state:
# start every recording and replay from the same empty directory.
rm -rf "$HOME/.local/share/knowledge-compiler/stamps" \
    "$HOME/.local/share/knowledge-compiler/locks"

cd "$REPO" || return 1
