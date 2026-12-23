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

# Deterministic environment for `rust-anything record|diff|gate` on vault-hooks-rs.
#
#   . rust/vault-hooks-rs/record-env.sh
#
# Why it exists: `scripts/vault_hooks.py` reads HOME, KC_PLUGIN_DIR and
# KC_HOOKS_CONFIG_DIR, resolves hook paths against the plugin directory and
# rewrites `hooks.json` in the plugin, user and workspace scopes. Recording
# and replay must see the same fixture bytes: `set_hooks_state` mutates the
# files, so every run rebuilds the fixture tree from scratch.
#
# Known limitation: `resolve_plugin_dir(None)` embeds this checkout's location
# (`Path(__file__).resolve().parent.parent`), so the recorded paths are tied to
# the checkout. Re-record after moving it.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export VH_RECORD_HOME="${VH_RECORD_HOME:-$PARENT/vh-record-home}"
mkdir -p "$VH_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME for the
# fixture tree.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$VH_RECORD_HOME"
export TMPDIR="${VH_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

# rust-anything runs its driver with the `python` it finds first on PATH.
if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset KC_PLUGIN_DIR KC_HOOKS_CONFIG_DIR KC_VAULT_PATH OBSIDIAN_VAULT_PATH PLUGIN_DATA \
    KC_DATA_DIR XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME

FIX="$HOME"
rm -rf "$FIX/.gemini" "$FIX/.agents" "$FIX"/plugin-* "$FIX"/user-* "$FIX"/vault-* \
    "$FIX"/home-*

# --- plugin directories ------------------------------------------------------
for name in plugin-ok plugin-empty plugin-json-array plugin-empty-file plugin-link; do
    mkdir -p "$FIX/$name/scripts/hooks"
    : > "$FIX/$name/scripts/hooks/session_sync.py"
    : > "$FIX/$name/scripts/hooks/auto_sync_vault.py"
    : > "$FIX/$name/scripts/hooks/log_tool_failure.py"
done

cat > "$FIX/plugin-ok/hooks.json" <<'JSON'
{
  "vault-session-start": {
    "enabled": true,
    "SessionStart": [
      {
        "type": "command",
        "command": "python3 -X utf8 -B scripts/hooks/session_sync.py || exit 0",
        "timeout": 15
      }
    ]
  },
  "wikiskill-error-recorder": {
    "enabled": false
  },
  "other-hook": {
    "enabled": true
  }
}
JSON

printf '[1, 2]\n' > "$FIX/plugin-json-array/hooks.json"
printf '  \n' > "$FIX/plugin-empty-file/hooks.json"
ln -sfn "$FIX/plugin-ok/hooks.json" "$FIX/plugin-link/hooks.json"

# --- user configuration directories -----------------------------------------
mkdir -p "$FIX/user-cfg"
cat > "$FIX/user-cfg/hooks.json" <<'JSON'
{
  "kc-user-stop-hook": {
    "enabled": true
  },
  "unrelated": {
    "enabled": true
  }
}
JSON

mkdir -p "$FIX/user-symlink"
ln -sfn "$FIX/user-cfg/hooks.json" "$FIX/user-symlink/hooks.json"
mkdir -p "$FIX/user-array"
printf '[1, 2]\n' > "$FIX/user-array/hooks.json"
mkdir -p "$FIX/user-cfg-absent"

mkdir -p "$FIX/.gemini/config"
printf '{"kc-user-session-start": {"enabled": false}}\n' \
    > "$FIX/.gemini/config/hooks.json"
mkdir -p "$FIX/.agents"

# --- candidate homes for `resolve_user_config_dir(home_dir=...)` -------------
mkdir -p "$FIX/home-no-gemini/.agents"
mkdir -p "$FIX/home-gemini/.gemini/config"
mkdir -p "$FIX/home-gemini-symlink/.gemini"
ln -sfn "$FIX/user-cfg" "$FIX/home-gemini-symlink/.gemini/config"
mkdir -p "$FIX/home-with-agents/.agents"
printf '{"kc-user-session-start": {"enabled": true}}\n' \
    > "$FIX/home-with-agents/.agents/hooks.json"

# --- vault workspaces --------------------------------------------------------
mkdir -p "$FIX/vault-ws/.agents"
cat > "$FIX/vault-ws/.agents/hooks.json" <<'JSON'
{
  "vault-stop-hook": {
    "enabled": true
  }
}
JSON
mkdir -p "$FIX/vault-ws-empty"
ln -sfn "$FIX/vault-ws" "$FIX/vault-symlink"
printf 'not a directory\n' > "$FIX/vault-file"

cd "$REPO" || return 1
