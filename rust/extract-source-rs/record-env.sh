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

# Deterministic environment for `rust-anything record|diff|gate` on extract-source-rs.
#
#   . rust/extract-source-rs/record-env.sh
#
# Why it exists: `skills/ingest/scripts/extract_source.py` reads HOME,
# TMPDIR and OBSIDIAN_VAULT_PATH in `find_vault_root`, writes raw Markdown,
# assets and `.ingest_cache.json` under the vault root, and its optional
# extractors import python-pptx, pypdf, python-docx and openpyxl when they
# are installed. Recording and replay must see the same HOME, the same
# fixture vaults and the same libraries.
#
# Known limitation: the recorder driver encodes every `Path` result as
# `{"$repr": "PosixPath"}`, and the absolute fixture paths are baked into the
# corpus. Re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"
CRATE="$REPO/rust/extract-source-rs"

export ES_RECORD_HOME="${ES_RECORD_HOME:-$PARENT/es-record-home}"
mkdir -p "$ES_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$ES_RECORD_HOME"

export TMPDIR="${ES_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

# rust-anything runs its driver with the `python` it finds first on PATH.
# The project virtualenv carries the optional extractors (python-pptx, pypdf,
# python-docx, openpyxl), which the source imports first.
if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

# Leave the vault path environment variable unset: find_vault_root then
# exercises the default `~/ObsidianVault` branch under the synthetic HOME.
unset PLUGIN_DATA ANTIGRAVITY_EXECUTABLE_DATA_DIR KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME OBSIDIAN_VAULT_PATH KC_VAULT_PATH KC_AUTO_PUSH \
    ANTIGRAVITY_SIDECAR_WEB_PORT ANTIGRAVITY_SIDECAR_UI_TOKEN

# Fresh copies of the fixture vaults and of the default Obsidian vault, so
# recording and replay start from identical state (raw outputs, unpacked
# assets and `.ingest_cache.json` are all written by the corpus).
rm -rf "$HOME/vault-basic" "$HOME/vault-find" "$HOME/vault-empty" \
    "$HOME/vault-plain" "$HOME/ObsidianVault"
cp -a "$CRATE/fixtures/vault-basic" "$HOME/vault-basic"
cp -a "$CRATE/fixtures/vault-find" "$HOME/vault-find"
cp -a "$CRATE/fixtures/vault-empty" "$HOME/vault-empty"
cp -a "$CRATE/fixtures/vault-plain" "$HOME/vault-plain"
cp -a "$CRATE/fixtures/ObsidianVault" "$HOME/ObsidianVault"

cd "$REPO" || return 1
