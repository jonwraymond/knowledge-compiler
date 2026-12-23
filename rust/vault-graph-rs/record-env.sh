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

# Deterministic environment for `rust-anything record|diff|gate` on vault-graph-rs.
#
#   . rust/vault-graph-rs/record-env.sh
#
# Why it exists: `scripts/vault_graph.py` reads HOME, XDG_*, PLUGIN_DATA,
# VAULT_GRAPH_OWNER_TOKEN, OBSIDIAN_VAULT_PATH and ANTIGRAVITY_SIDECAR_WEB_PORT,
# and importing it creates a data directory under HOME. Recording and replay
# must see the same values, and nothing the original writes may land in the
# real HOME or in /tmp (a small noexec tmpfs on some hosts).
#
# Known limitation: expected strings that embed absolute paths (error messages
# from validate_export_output_path, for example) are tied to this checkout's
# location and current directory. Re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export VG_RECORD_HOME="${VG_RECORD_HOME:-$PARENT/vg-record-home}"
mkdir -p "$VG_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME for the
# plugin data directory.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$VG_RECORD_HOME"

export TMPDIR="${VG_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

# The original's sibling modules import PyYAML when it is installed; the
# project virtualenv carries it. rust-anything runs its driver with the
# `python` it finds first on PATH.
if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

# Deliberately too short (a dummy, not a secret). The recorder runs the whole
# corpus in one environment, so this picks which branch of
# get_or_create_owner_token the corpus exercises: its ValueError guard
# (`VAULT_GRAPH_OWNER_TOKEN must be at least 32 characters long`). The
# accepting branch, the token-file creation and the persistence path are
# proven value-by-value by kc_verify_vault_graph.py, which runs the Python
# original and the built Rust module under identical, fresh environments.
export VAULT_GRAPH_OWNER_TOKEN="VG_RECORD_SHORT_DUMMY"

unset KC_VAULT_PATH OBSIDIAN_VAULT_PATH PLUGIN_DATA XDG_DATA_HOME XDG_CACHE_HOME \
    XDG_STATE_HOME ANTIGRAVITY_SIDECAR_WEB_PORT ANTIGRAVITY_SIDECAR_UI_TOKEN \
    ANTIGRAVITY_EXECUTABLE_DATA_DIR KC_DATA_DIR

# Relative paths in generated inputs resolve against the working directory.
cd "$REPO" || return 1

# Symlink fixtures referenced by gen_inputs.py (validate_export_output_path
# rejects symlink targets and follows symlinked parent directories).
if [ "$VG_RECORD_HOME" = "$PARENT/vg-record-home" ]; then
    _vault="$REPO/examples/starter-vault"
    if [ -d "$_vault" ]; then
        ln -sfn "$_vault/index.md" "$VG_RECORD_HOME/symlink.html"
        ln -sfn "$_vault" "$VG_RECORD_HOME/linkdir"
    fi
fi
