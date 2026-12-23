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

"""Value-level parity checks for vault-hooks-rs.

    python3 rust/vault-hooks-rs/kc_verify_vault_hooks.py

The recorded corpus passes paths as strings, and the recorder driver encodes
every `Path` result as `{"$repr": "PosixPath"}`, so it cannot show which
directory `resolve_plugin_dir` / `resolve_user_config_dir` picked, what
`hooks.json` bytes `set_hooks_state` wrote, or how the file modes came out.
Those are proven here value by value: the Python original and the built Rust
module each run in a fresh subprocess with an identical throwaway HOME and
fixture tree, and every result and every file byte is compared exactly.

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import json
import os
import stat
import subprocess
import sys
from pathlib import Path


def call(fn, *args, **kwargs):
    try:
        return {"ok": fn(*args, **kwargs)}
    except Exception as exc:  # noqa: BLE001 - the error text is the evidence
        return {"error": f"{type(exc).__name__}: {exc}"}


def norm(value, home: str):
    if isinstance(value, dict):
        return {k: norm(v, home) for k, v in value.items()}
    if isinstance(value, list):
        return [norm(v, home) for v in value]
    if isinstance(value, Path):
        return str(value).replace(home, "$HOME")
    if isinstance(value, str):
        return value.replace(home, "$HOME")
    return value


def mode(path: Path) -> str | None:
    try:
        return oct(stat.S_IMODE(os.lstat(path).st_mode))
    except OSError:
        return None


def snapshot(root: Path, home: str) -> dict:
    """Every hooks.json under the fixture tree, byte for byte."""
    out = {}
    for path in sorted(root.rglob("hooks.json")):
        key = str(path).replace(home, "$HOME")
        rel = path.relative_to(root)
        if path.is_symlink():
            out[key] = {"symlink": str(os.readlink(path)).replace(home, "$HOME")}
            continue
        out[key] = {
            "content": path.read_text(encoding="utf-8").replace(home, "$HOME"),
            "mode": mode(path),
            "siblings": sorted(
                p.name
                for p in path.parent.iterdir()
                if p.name != "hooks.json" and not p.is_dir()
            ),
        }
        del rel
    return out


PLUGIN_HOOKS = """{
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
"""

USER_HOOKS = """{
  "kc-user-stop-hook": {
    "enabled": true
  },
  "unrelated": {
    "enabled": true
  }
}
"""

WORKSPACE_HOOKS = """{
  "vault-stop-hook": {
    "enabled": true
  }
}
"""


def build_fixtures(home: Path) -> None:
    for name in ("plugin-ok", "plugin-empty", "plugin-json-array", "plugin-link"):
        hooks = home / name / "scripts" / "hooks"
        hooks.mkdir(parents=True)
        for script in ("session_sync.py", "auto_sync_vault.py", "log_tool_failure.py"):
            (hooks / script).write_text("")
    (home / "plugin-ok" / "hooks.json").write_text(PLUGIN_HOOKS, encoding="utf-8")
    (home / "plugin-json-array" / "hooks.json").write_text("[1, 2]\n", encoding="utf-8")
    (home / "plugin-empty-file").mkdir()
    (home / "plugin-empty-file" / "hooks.json").write_text("  \n", encoding="utf-8")
    os.symlink(
        str(home / "plugin-ok" / "hooks.json"), str(home / "plugin-link" / "hooks.json")
    )

    (home / "user-cfg").mkdir()
    (home / "user-cfg" / "hooks.json").write_text(USER_HOOKS, encoding="utf-8")
    (home / "user-symlink").mkdir()
    os.symlink(str(home / "user-cfg" / "hooks.json"), str(home / "user-symlink" / "hooks.json"))
    (home / "user-array").mkdir()
    (home / "user-array" / "hooks.json").write_text("[1, 2]\n", encoding="utf-8")
    (home / "user-cfg-absent").mkdir()

    (home / ".gemini" / "config").mkdir(parents=True)
    (home / ".gemini" / "config" / "hooks.json").write_text(
        '{"kc-user-session-start": {"enabled": false}}\n', encoding="utf-8"
    )
    (home / ".agents").mkdir()

    (home / "home-no-gemini" / ".agents").mkdir(parents=True)
    (home / "home-gemini" / ".gemini" / "config").mkdir(parents=True)
    (home / "home-gemini-symlink" / ".gemini").mkdir(parents=True)
    os.symlink(str(home / "user-cfg"), str(home / "home-gemini-symlink" / ".gemini" / "config"))
    (home / "home-with-agents" / ".agents").mkdir(parents=True)
    (home / "home-with-agents" / ".agents" / "hooks.json").write_text(
        '{"kc-user-session-start": {"enabled": true}}\n', encoding="utf-8"
    )

    (home / "vault-ws" / ".agents").mkdir(parents=True)
    (home / "vault-ws" / ".agents" / "hooks.json").write_text(WORKSPACE_HOOKS, encoding="utf-8")
    (home / "vault-ws-empty").mkdir()
    os.symlink(str(home / "vault-ws"), str(home / "vault-symlink"))
    (home / "vault-file").write_text("not a directory\n", encoding="utf-8")

    # A plugin directory at a fixed place, plus a hooks.json whose parent is a
    # regular file: `_is_writable_hooks_target` fails on both.
    (home / "plugin-file").write_text("x\n", encoding="utf-8")


def run_side(mod) -> dict:
    home = Path(os.environ["HOME"])
    env = os.environ
    R: dict = {}
    for key in ("KC_PLUGIN_DIR", "KC_HOOKS_CONFIG_DIR"):
        env.pop(key, None)

    # ---- resolve_plugin_dir -------------------------------------------------
    for name, value in [
        ("default", None),
        ("ok", "~/plugin-ok"),
        ("ok_slash", "~/plugin-ok/"),
        ("empty", ""),
        ("spaced", "  spaced  "),
        ("tilde", "~"),
        ("dots", "/tmp/x/../y"),
        ("missing", "~/nope"),
        ("home_user", "~no-such-user-xyz/x"),
        ("int", 5),
    ]:
        if name == "default":
            R[f"plugin_dir[{name}]"] = norm(call(mod.resolve_plugin_dir), str(home))
        else:
            R[f"plugin_dir[{name}]"] = norm(call(mod.resolve_plugin_dir, value), str(home))
    env["KC_PLUGIN_DIR"] = "  ~/plugin-ok  "
    R["plugin_dir[env]"] = norm(call(mod.resolve_plugin_dir), str(home))
    env["KC_PLUGIN_DIR"] = "   "
    R["plugin_dir[env_blank]"] = norm(call(mod.resolve_plugin_dir), str(home))
    env.pop("KC_PLUGIN_DIR")

    # ---- resolve_user_config_dir -------------------------------------------
    for name, args in [
        ("default", ()),
        ("cfg", ("~/user-cfg",)),
        ("home_no_gemini", (None, "~/home-no-gemini")),
        ("home_gemini", (None, "~/home-gemini")),
        ("home_gemini_symlink", (None, "~/home-gemini-symlink")),
        ("home_agents", (None, "~/home-with-agents")),
        ("home_missing", (None, "~/does-not-exist")),
        ("home_tilde", (None, "~")),
        ("cfg_wins", ("~/user-cfg", "~/home-no-gemini")),
        ("cfg_ignores_home", ("~/user-cfg", 5)),
        ("int_home", (None, 5)),
        ("int_cfg", (5,)),
    ]:
        R[f"user_cfg[{name}]"] = norm(call(mod.resolve_user_config_dir, *args), str(home))
    env["KC_HOOKS_CONFIG_DIR"] = "~/user-cfg"
    R["user_cfg[env]"] = norm(call(mod.resolve_user_config_dir), str(home))
    env.pop("KC_HOOKS_CONFIG_DIR")

    # ---- get_hooks_status ---------------------------------------------------
    R["status[default]"] = norm(call(mod.get_hooks_status), str(home))
    for name, kwargs in [
        ("ok", {"plugin_dir": "~/plugin-ok"}),
        ("ok_user", {"plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"}),
        ("empty", {"plugin_dir": "~/plugin-empty", "config_dir": "~/user-cfg"}),
        ("missing", {"plugin_dir": "~/plugin-missing", "config_dir": "~/user-cfg"}),
        ("array", {"plugin_dir": "~/plugin-json-array", "config_dir": "~/user-cfg"}),
        ("empty_file", {"plugin_dir": "~/plugin-empty-file", "config_dir": "~/user-cfg"}),
        ("link", {"plugin_dir": "~/plugin-link", "config_dir": "~/user-cfg"}),
        ("user_array", {"plugin_dir": "~/plugin-ok", "config_dir": "~/user-array"}),
        ("user_symlink", {"plugin_dir": "~/plugin-ok", "config_dir": "~/user-symlink"}),
        ("file_plugin", {"plugin_dir": "~/plugin-file", "config_dir": "~/user-cfg"}),
        ("ws", {"plugin_dir": "~/plugin-ok", "vault_dir": "~/vault-ws"}),
        ("ws_empty", {"plugin_dir": "~/plugin-ok", "vault_dir": "~/vault-ws-empty"}),
        ("ws_missing", {"plugin_dir": "~/plugin-ok", "vault_dir": "~/vault-missing"}),
        (
            "ws_agents",
            {
                "plugin_dir": "~/plugin-ok",
                "config_dir": "~/user-cfg",
                "home_dir": "~/home-no-gemini",
                "vault_dir": "~/vault-ws",
            },
        ),
        ("int_plugin", {"plugin_dir": 5}),
        ("int_vault", {"plugin_dir": "~/plugin-ok", "vault_dir": 5}),
    ]:
        R[f"status[{name}]"] = norm(call(mod.get_hooks_status, **kwargs), str(home))

    # ---- set_hooks_state: validation ---------------------------------------
    for name, args, kwargs in [
        ("bad_action", ("bogus",), {}),
        ("bad_group", ("enable",), {"hooks_group": "bogus"}),
        ("bad_scope", ("enable",), {"scope": "bogus"}),
        ("ws_no_vault", ("enable",), {"scope": "workspace"}),
        ("ws_missing", ("enable",), {"scope": "workspace", "vault_dir": "~/vault-missing"}),
        ("ws_file", ("enable",), {"scope": "workspace", "vault_dir": "~/vault-file"}),
        ("ws_symlink", ("enable",), {"scope": "workspace", "vault_dir": "~/vault-symlink"}),
        ("ws_int", ("enable",), {"scope": "workspace", "vault_dir": 5}),
        (
            "plugin_readonly",
            ("enable",),
            {"scope": "plugin", "plugin_dir": "~/plugin-missing", "config_dir": "~/user-cfg"},
        ),
        (
            "plugin_file_parent",
            ("enable",),
            {"scope": "plugin", "plugin_dir": "~/plugin-file", "config_dir": "~/user-cfg"},
        ),
    ]:
        R[f"set[{name}]"] = norm(call(mod.set_hooks_state, *args, **kwargs), str(home))
    R["files[after_validation]"] = snapshot(home, str(home))

    # ---- set_hooks_state: plugin scope -------------------------------------
    for name, args, kwargs in [
        (
            "plugin_enable_all",
            ("enable",),
            {"scope": "plugin", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "plugin_disable_sync",
            ("disable",),
            {"hooks_group": "sync", "scope": "plugin", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "plugin_enable_sync",
            ("enable",),
            {"hooks_group": "sync", "scope": "plugin", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "plugin_enable_wikiskill",
            ("enable",),
            {"hooks_group": "wikiskill", "scope": "plugin", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "plugin_array_file",
            ("enable",),
            {"scope": "plugin", "plugin_dir": "~/plugin-json-array", "config_dir": "~/user-cfg"},
        ),
        (
            "plugin_empty_file",
            ("enable",),
            {"scope": "plugin", "plugin_dir": "~/plugin-empty-file", "config_dir": "~/user-cfg"},
        ),
    ]:
        R[f"set[{name}]"] = norm(call(mod.set_hooks_state, *args, **kwargs), str(home))
        R[f"files[{name}]"] = snapshot(home, str(home))

    # ---- set_hooks_state: automatic scope ----------------------------------
    for name, args, kwargs in [
        (
            "auto_plugin",
            ("enable",),
            {"scope": "auto", "plugin_dir": "~/plugin-empty", "config_dir": "~/user-cfg"},
        ),
        (
            "auto_plugin_disable",
            ("disable",),
            {"scope": "auto", "plugin_dir": "~/plugin-empty", "config_dir": "~/user-cfg"},
        ),
        (
            "auto_user",
            ("enable",),
            {"scope": "auto", "plugin_dir": "~/plugin-missing", "config_dir": "~/user-cfg"},
        ),
    ]:
        R[f"set[{name}]"] = norm(call(mod.set_hooks_state, *args, **kwargs), str(home))
        R[f"files[{name}]"] = snapshot(home, str(home))

    # ---- set_hooks_state: user scope ---------------------------------------
    for name, args, kwargs in [
        (
            "user_disable_wikiskill",
            ("disable",),
            {"hooks_group": "wikiskill", "scope": "user", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "user_enable_wikiskill",
            ("enable",),
            {"hooks_group": "wikiskill", "scope": "user", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "user_disable_all",
            ("disable",),
            {"hooks_group": "all", "scope": "user", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "user_no_file",
            ("disable",),
            {"scope": "user", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg-absent"},
        ),
        (
            "user_symlink_file",
            ("enable",),
            {"scope": "user", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-symlink"},
        ),
        (
            "user_array_file",
            ("enable",),
            {"scope": "user", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-array"},
        ),
        (
            "user_gemini_config",
            ("enable",),
            {"hooks_group": "sync", "scope": "user", "plugin_dir": "~/plugin-ok"},
        ),
        (
            "user_home_arg",
            ("enable",),
            {"scope": "user", "plugin_dir": "~/plugin-ok", "home_dir": "~/home-no-gemini"},
        ),
    ]:
        R[f"set[{name}]"] = norm(call(mod.set_hooks_state, *args, **kwargs), str(home))
        R[f"files[{name}]"] = snapshot(home, str(home))

    # ---- set_hooks_state: workspace scope ----------------------------------
    for name, args, kwargs in [
        (
            "ws_enable",
            ("enable",),
            {"scope": "workspace", "vault_dir": "~/vault-ws", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "ws_enable_wikiskill",
            ("enable",),
            {"hooks_group": "wikiskill", "scope": "workspace", "vault_dir": "~/vault-ws", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
        (
            "ws_empty",
            ("disable",),
            {"scope": "workspace", "vault_dir": "~/vault-ws-empty", "plugin_dir": "~/plugin-ok", "config_dir": "~/user-cfg"},
        ),
    ]:
        R[f"set[{name}]"] = norm(call(mod.set_hooks_state, *args, **kwargs), str(home))
        R[f"files[{name}]"] = snapshot(home, str(home))

    # ---- status after the writes -------------------------------------------
    R["status[after_ok]"] = norm(
        call(mod.get_hooks_status, plugin_dir="~/plugin-ok", config_dir="~/user-cfg"), str(home)
    )
    R["status[after_ws]"] = norm(
        call(
            mod.get_hooks_status,
            plugin_dir="~/plugin-ok",
            config_dir="~/user-cfg",
            vault_dir="~/vault-ws",
        ),
        str(home),
    )
    R["files[final]"] = snapshot(home, str(home))
    return R


def python_side() -> dict:
    sys.path.insert(0, os.environ["VH_REPO"] + "/scripts")
    import vault_hooks  # noqa: E402

    return run_side(vault_hooks)


def rust_side() -> dict:
    sys.path.insert(0, os.environ["VH_RUST_PKG"])
    import vault_hooks_rs  # noqa: E402

    return run_side(vault_hooks_rs)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--side", choices=["python", "rust"], help="run one side and print JSON")
    parser.add_argument("--repo", default=None, help="checkout root (default: git toplevel)")
    parser.add_argument("--work", default=None, help="directory for the throwaway HOMEs")
    opts = parser.parse_args()

    if opts.repo is None:
        opts.repo = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    repo = os.path.abspath(opts.repo)

    if opts.side:
        json.dump(run_side_entry(opts.side), sys.stdout, ensure_ascii=True, sort_keys=True)
        return 0

    work = Path(opts.work or Path(repo).parent / "vh-verify")
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for side in ("python", "rust"):
        home = work / f"home_{side}"
        if home.exists():
            subprocess.run(["rm", "-rf", str(home)], check=True)
        home.mkdir(parents=True)
        build_fixtures(home)
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "TMPDIR": os.environ.get("TMPDIR", str(work)),
            "VH_REPO": repo,
            "VH_RUST_PKG": str(Path(repo) / "rust" / "vault-hooks-rs" / "python"),
        }
        out = subprocess.run(
            [sys.executable, __file__, "--side", side, "--repo", repo],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        if out.returncode != 0:
            print(f"{side} side failed:\n{out.stderr}", file=sys.stderr)
            return 2
        results[side] = json.loads(out.stdout)

    known: dict = {}
    keys = sorted(set(results["python"]) | set(results["rust"]))
    failed = [
        key
        for key in keys
        if results["python"].get(key) != results["rust"].get(key)
        and known.get(key) != (results["python"].get(key), results["rust"].get(key))
    ]
    for key in keys:
        status = "FAIL" if key in failed else ("KNOWN" if key in known else "PASS")
        print(f"{status}  {key}")
        if key in failed:
            print(f"      python: {json.dumps(results['python'].get(key), ensure_ascii=True)}")
            print(f"      rust:   {json.dumps(results['rust'].get(key), ensure_ascii=True)}")
    agreed = len(keys) - len(failed) - sum(1 for key in known if key in keys)
    print(f"\n{agreed}/{len(keys)} checks agree; {len(known)} documented difference(s); {len(failed)} failed")
    return 1 if failed else 0


def run_side_entry(side: str) -> dict:
    return python_side() if side == "python" else rust_side()


if __name__ == "__main__":
    raise SystemExit(main())
