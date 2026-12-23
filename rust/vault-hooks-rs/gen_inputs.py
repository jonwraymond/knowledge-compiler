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

"""Curated inputs for `rust-anything record` on vault-hooks-rs.

    . rust/vault-hooks-rs/record-env.sh
    python3 rust/vault-hooks-rs/gen_inputs.py > rust/vault-hooks-rs/inputs.jsonl
    rust-anything record rust/vault-hooks-rs --count 0 --inputs rust/vault-hooks-rs/inputs.jsonl

The recorder passes decoded JSON arguments, so `Path` parameters arrive as
plain strings there. `vault_hooks` calls `Path(value)` on every one of them,
so the strings exercise the real resolution paths. The order of the cases is
the order `record-env.sh`'s fixture tree is mutated in: replay rebuilds the
same tree and walks the same sequence.

Deterministic (no randomness). The synthetic HOME path is baked into the
corpus; re-record after moving the checkout.
"""

from __future__ import annotations

import argparse
import json
import os
import sys

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def resolve_plugin_dir() -> None:
    add("resolve_plugin_dir")
    add("resolve_plugin_dir", None)
    add("resolve_plugin_dir", "~/plugin-ok")
    add("resolve_plugin_dir", "~/plugin-ok/")
    add("resolve_plugin_dir", "")
    add("resolve_plugin_dir", "  spaced  ")
    add("resolve_plugin_dir", "/tmp/x/../y")
    add("resolve_plugin_dir", "~")
    add("resolve_plugin_dir", 5)
    add("resolve_plugin_dir", True)
    add("resolve_plugin_dir", ["~/plugin-ok"])
    add("resolve_plugin_dir", {"a": 1})


def resolve_user_config_dir() -> None:
    add("resolve_user_config_dir")
    add("resolve_user_config_dir", None, None)
    add("resolve_user_config_dir", "~/user-cfg")
    add("resolve_user_config_dir", "~/user-cfg", "~/home-no-gemini")
    add("resolve_user_config_dir", None, "~/home-no-gemini")
    add("resolve_user_config_dir", None, "~/home-gemini")
    add("resolve_user_config_dir", None, "~/home-gemini-symlink")
    add("resolve_user_config_dir", None, "~/home-with-agents")
    add("resolve_user_config_dir", None, "~/does-not-exist")
    add("resolve_user_config_dir", None, "~")
    add("resolve_user_config_dir", "")
    add("resolve_user_config_dir", "~/user-cfg/../user-cfg")
    add("resolve_user_config_dir", None, 5)
    add("resolve_user_config_dir", 5)
    add("resolve_user_config_dir", "~/user-cfg", 5)
    add("resolve_user_config_dir", False)


def get_hooks_status() -> None:
    add("get_hooks_status")
    add("get_hooks_status", plugin_dir="~/plugin-ok")
    add("get_hooks_status", plugin_dir="~/plugin-ok", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-empty", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-missing", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-json-array", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-empty-file", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-link", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-ok", config_dir="~/user-array")
    add("get_hooks_status", plugin_dir="~/plugin-ok", config_dir="~/user-symlink")
    add("get_hooks_status", plugin_dir="~/plugin-ok", vault_dir="~/vault-ws")
    add("get_hooks_status", plugin_dir="~/plugin-ok", vault_dir="~/vault-ws-empty")
    add("get_hooks_status", plugin_dir="~/plugin-ok", vault_dir="~/vault-missing")
    add(
        "get_hooks_status",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
        home_dir="~/home-no-gemini",
        vault_dir="~/vault-ws",
    )
    add("get_hooks_status", plugin_dir=5)
    add("get_hooks_status", config_dir=5)
    add("get_hooks_status", home_dir=5)
    add("get_hooks_status", vault_dir=5)


def set_hooks_state() -> None:
    # Argument validation, before any fixture is touched.
    add("set_hooks_state", "bogus")
    add("set_hooks_state", "enable", hooks_group="bogus")
    add("set_hooks_state", "enable", scope="bogus")
    add("set_hooks_state", "enable", scope="workspace")
    add("set_hooks_state", "enable", scope="workspace", vault_dir="~/vault-missing")
    add("set_hooks_state", "enable", scope="workspace", vault_dir="~/vault-file")
    add("set_hooks_state", "enable", scope="workspace", vault_dir="~/vault-symlink")
    add("set_hooks_state", "enable", scope="workspace", vault_dir=5)
    add(
        "set_hooks_state",
        "enable",
        scope="plugin",
        plugin_dir="~/plugin-missing",
        config_dir="~/user-cfg",
    )

    # Plugin scope: the plugin's hooks.json is written and user mirrors removed.
    add(
        "set_hooks_state",
        "enable",
        scope="plugin",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "disable",
        hooks_group="sync",
        scope="plugin",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "enable",
        hooks_group="sync",
        scope="plugin",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "enable",
        hooks_group="wikiskill",
        scope="plugin",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )

    # Automatic scope picks the plugin, so the user file is untouched.
    add(
        "set_hooks_state",
        "enable",
        scope="auto",
        plugin_dir="~/plugin-empty",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "disable",
        scope="auto",
        plugin_dir="~/plugin-empty",
        config_dir="~/user-cfg",
    )

    # Automatic scope falls back to the user file when the plugin is read-only.
    add(
        "set_hooks_state",
        "enable",
        scope="auto",
        plugin_dir="~/plugin-missing",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "disable",
        hooks_group="wikiskill",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "enable",
        hooks_group="wikiskill",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "disable",
        hooks_group="all",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )

    # A missing user hooks.json is created even when nothing changed.
    add(
        "set_hooks_state",
        "disable",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg-absent",
    )

    # Symlinked and non-object user files are refused.
    add(
        "set_hooks_state",
        "enable",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-symlink",
    )
    add(
        "set_hooks_state",
        "enable",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-array",
    )
    add(
        "set_hooks_state",
        "enable",
        scope="user",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-symlink",
    )

    # Workspace scope writes the vault's own .agents/hooks.json.
    add(
        "set_hooks_state",
        "enable",
        scope="workspace",
        vault_dir="~/vault-ws",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "enable",
        hooks_group="wikiskill",
        scope="workspace",
        vault_dir="~/vault-ws",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "disable",
        scope="workspace",
        vault_dir="~/vault-ws-empty",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )
    add(
        "set_hooks_state",
        "enable",
        hooks_group="all",
        scope="workspace",
        vault_dir="~/vault-ws",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
    )

    # A status read after the writes sees the state they left behind.
    add("get_hooks_status", plugin_dir="~/plugin-ok", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-empty", config_dir="~/user-cfg")
    add("get_hooks_status", plugin_dir="~/plugin-empty", config_dir="~/user-cfg-absent")
    add(
        "get_hooks_status",
        plugin_dir="~/plugin-ok",
        config_dir="~/user-cfg",
        vault_dir="~/vault-ws",
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--record-home", default=None)
    opts = parser.parse_args()
    if opts.record_home is None and "VH_RECORD_HOME" not in os.environ:
        sys.stderr.write("run inside `. rust/vault-hooks-rs/record-env.sh`\n")
        return 2

    resolve_plugin_dir()
    resolve_user_config_dir()
    get_hooks_status()
    set_hooks_state()

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
