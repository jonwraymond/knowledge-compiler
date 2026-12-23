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

# Deterministic environment for `rust-anything record|diff|gate` on analyze-trace-rs.
#
#   . rust/analyze-trace-rs/record-env.sh
#
# Why it exists: `skills/wikiskill/scripts/analyze_trace.py` reads HOME,
# XDG_STATE_HOME, PLUGIN_DATA, KC_DATA_DIR and the vault path variables, scans
# `~/.gemini`, and writes proposal files. Recording and replay must see the
# same values, the same fixture symlinks, and fresh proposal output dirs.
#
# The fixture symlinks and the fake vault/proposal paths keep the corpus
# deterministic. The absolute fixture paths embedded in `inputs.jsonl` tie the
# recording to this checkout's location: re-record after moving it.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export AT_RECORD_HOME="${AT_RECORD_HOME:-$PARENT/at-record-home}"
mkdir -p "$AT_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$AT_RECORD_HOME"

export TMPDIR="${AT_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset PLUGIN_DATA ANTIGRAVITY_EXECUTABLE_DATA_DIR KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME OBSIDIAN_VAULT_PATH KC_VAULT_PATH KC_AUTO_PUSH \
    ANTIGRAVITY_SIDECAR_WEB_PORT ANTIGRAVITY_SIDECAR_UI_TOKEN

# Fresh output/state directories and no default error log.
rm -rf "$HOME/.gemini" "$HOME/.local" "$HOME/.local/state" \
    "$HOME/props-ok" "$HOME/props-many" "$HOME/props-many2" \
    "$HOME/props-nested" "$HOME/real-props" "$HOME/symlink-props" \
    "$HOME/real-parent" "$HOME/symlink-parent" "$HOME/fake-vault" \
    "$HOME/props-linked" "$HOME/linked-target.json"
mkdir -p "$HOME" "$HOME/real-props" "$HOME/real-parent" "$HOME/fake-vault/wiki" "$HOME/props-linked"
: > "$HOME/fake-vault/index.md"

FIXTURES="$REPO/rust/analyze-trace-rs/fixtures"
ln -sfn "$FIXTURES/transcript_basic.jsonl" "$HOME/at-transcript.jsonl"
ln -sfn "$FIXTURES/error_traces_basic.jsonl" "$HOME/at-error.jsonl"
ln -sfn "$HOME/real-props" "$HOME/symlink-props"
ln -sfn "$HOME/real-parent" "$HOME/symlink-parent"
ln -sfn "$HOME/linked-target.json" "$HOME/props-linked/latest_proposals.json"

cd "$REPO" || return 1
