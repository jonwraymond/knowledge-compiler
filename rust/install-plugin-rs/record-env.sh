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

# Deterministic environment for `rust-anything record|diff|gate` on install-plugin-rs.
#
#   . rust/install-plugin-rs/record-env.sh
#
# Why it exists: `scripts/install_plugin.py` installs into
# `$HOME/.agent/plugins/knowledge-compiler`, detects harnesses under `$HOME`
# and reads `KC_HOOKS_CONFIG_DIR`; it copies the checkout's `scripts/`,
# `skills/`, `rules/` and `examples/starter-vault/` into that install. Recording
# and replay must see the same HOME and the same pre-installed plugin state, so
# every run rebuilds the fixture home.
#
# Known limitation: `repo_root=None` and `home_dir=None` resolve through
# `Path(__file__).resolve().parent.parent` and `Path.home()`, so the recorded
# paths are tied to this checkout and this fixture home. Re-record after
# moving either.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export IP_RECORD_HOME="${IP_RECORD_HOME:-$PARENT/ip-record-home}"
mkdir -p "$IP_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME for the
# fixture install target.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$IP_RECORD_HOME"
export TMPDIR="${IP_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

# rust-anything runs its driver with the `python` it finds first on PATH.
if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset KC_HOOKS_CONFIG_DIR KC_PLUGIN_DIR KC_VAULT_PATH OBSIDIAN_VAULT_PATH PLUGIN_DATA \
    KC_DATA_DIR XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME

FIX="$HOME"
rm -rf "$FIX/.gemini" "$FIX/.agents" "$FIX/.agent" "$FIX/.antigravitycli" \
    "$FIX/.local"

# Harness markers `detect_installed_harnesses` looks for.
mkdir -p "$FIX/.gemini/antigravity_cli" "$FIX/.gemini/antigravity"
: > "$FIX/.antigravitycli"
mkdir -p "$FIX/.local/bin"
: > "$FIX/.local/bin/agy"

# A user hook file and a stale legacy sidecar copy.
mkdir -p "$FIX/.gemini/config"
printf '{"unrelated": {"enabled": true}}\n' > "$FIX/.gemini/config/hooks.json"
mkdir -p "$FIX/.gemini/config/sidecars/vault_graph"
: > "$FIX/.gemini/config/sidecars/vault_graph/stale.txt"

# A previous install whose enabled flags must survive `preserve_existing_hooks`.
mkdir -p "$FIX/.agent/plugins/knowledge-compiler"
cat > "$FIX/.agent/plugins/knowledge-compiler/hooks.json" <<'JSON'
{
  "vault-session-start": {
    "enabled": true
  },
  "other-hook": {
    "enabled": false
  }
}
JSON

cd "$REPO" || return 1
