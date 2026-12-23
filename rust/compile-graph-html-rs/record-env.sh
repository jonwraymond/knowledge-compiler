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

# Deterministic environment for `rust-anything record|diff|gate` on
# compile-graph-html-rs.
#
#   . rust/compile-graph-html-rs/record-env.sh
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export CGH_RECORD_HOME="${CGH_RECORD_HOME:-$PARENT/cgh-record-home}"
mkdir -p "$CGH_RECORD_HOME"

: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$CGH_RECORD_HOME"
export TMPDIR="${CGH_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"
export USER="record-user"
export LOGNAME="record-user"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset OBSIDIAN_VAULT_PATH KC_VAULT_PATH PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME OKF_PATTERNS_PATH OKF_PATTERNS_REPO_URL

rm -rf "$CGH_RECORD_HOME/vault" "$CGH_RECORD_HOME/no-wiki" \
    "$CGH_RECORD_HOME/.cache" "$CGH_RECORD_HOME/out" \
    "$CGH_RECORD_HOME/exports" "$CGH_RECORD_HOME/plugin-data"
mkdir -p "$CGH_RECORD_HOME/out" "$CGH_RECORD_HOME/no-wiki" \
    "$CGH_RECORD_HOME/plugin-data"
export PLUGIN_DATA="$CGH_RECORD_HOME/plugin-data"
cp -a "$REPO/examples/starter-vault" "$CGH_RECORD_HOME/vault"

cd "$REPO" || return 1
