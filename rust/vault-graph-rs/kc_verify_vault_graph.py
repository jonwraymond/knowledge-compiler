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

"""Value-level parity checks for the filesystem-backed exports of vault-graph-rs.

    . rust/vault-graph-rs/record-env.sh      # only for PATH (venv) and TMPDIR
    python3 rust/vault-graph-rs/kc_verify_vault_graph.py

The recorded corpus can only carry one environment, and it uses it to exercise
`get_or_create_owner_token`'s ValueError guard. Everything that depends on
which environment a call sees is proven here instead, value by value: the
Python original and the built Rust module each run in a fresh subprocess with
an identical, throwaway HOME, and their outputs are compared exactly (path
strings, exception messages, token shape, file modes).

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

LONG_TOKEN = "VG_VERIFY_" + "t" * 40  # a dummy, not a secret


def call(fn, *args):
    try:
        return {"ok": fn(*args)}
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


def run_side(mod) -> dict:
    """Every scenario, as plain JSON-able data. Shared by both sides."""
    home = os.environ["HOME"]
    env = os.environ
    R: dict = {}

    # ---- get_or_create_owner_token ----------------------------------------
    env.pop("VAULT_GRAPH_OWNER_TOKEN", None)
    for key in ("PLUGIN_DATA", "ANTIGRAVITY_EXECUTABLE_DATA_DIR", "KC_DATA_DIR", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
        env.pop(key, None)
    data_dir = Path(home) / ".local" / "share" / "knowledge-compiler"
    token_file = data_dir / ".vault_graph_token"

    env["VAULT_GRAPH_OWNER_TOKEN"] = "x" * 32
    R["tok_env_len32"] = norm(call(mod.get_or_create_owner_token), home)
    env["VAULT_GRAPH_OWNER_TOKEN"] = "x" * 31
    R["tok_env_len31"] = norm(call(mod.get_or_create_owner_token), home)
    env["VAULT_GRAPH_OWNER_TOKEN"] = "  " + "y" * 33 + "\u00a0"
    R["tok_env_stripped"] = norm(call(mod.get_or_create_owner_token, 8765), home)
    env.pop("VAULT_GRAPH_OWNER_TOKEN")

    # Python creates the data directory when the module is imported; the Rust
    # library creates it on the first call. Compared after the first call.
    R["tok_data_dir_at_import"] = data_dir.is_dir()
    first = call(mod.get_or_create_owner_token)
    R["tok_data_dir_mode"] = mode(data_dir)
    R["tok_create_shape"] = {
        "len": len(first["ok"]) if "ok" in first else None,
        "urlsafe_alphabet": bool(first.get("ok")) and all(c.isalnum() or c in "-_" for c in first["ok"]),
    }
    R["tok_create_file"] = {
        "exists": token_file.exists(),
        "mode": mode(token_file),
        "content_is_token_newline": token_file.exists() and token_file.read_text() == first.get("ok", "") + "\n",
    }
    second = call(mod.get_or_create_owner_token)
    R["tok_persisted"] = {"same": second == first}

    # An insecure (0644) token file is ignored and replaced.
    os.chmod(token_file, 0o644)
    third = call(mod.get_or_create_owner_token)
    R["tok_insecure_replaced"] = {
        "changed": third.get("ok") != first.get("ok"),
        "mode": mode(token_file),
        "content_matches": token_file.read_text() == third.get("ok", "") + "\n",
    }

    # A secure file with a too-short token is replaced too.
    token_file.write_text("short\n")
    os.chmod(token_file, 0o600)
    fourth = call(mod.get_or_create_owner_token)
    R["tok_short_replaced"] = {
        "changed": fourth.get("ok") != third.get("ok"),
        "len": len(fourth.get("ok", "")),
        "mode": mode(token_file),
    }

    # PLUGIN_DATA relocates the data directory (and disables the legacy fallback).
    plugin_data = Path(home) / "plugin-data"
    env["PLUGIN_DATA"] = str(plugin_data)
    fifth = call(mod.get_or_create_owner_token)
    R["tok_plugin_data"] = {
        "file": norm(plugin_data / ".vault_graph_token", home),
        "exists": (plugin_data / ".vault_graph_token").exists(),
        "mode": mode(plugin_data / ".vault_graph_token"),
        "len": len(fifth.get("ok", "")),
    }
    env.pop("PLUGIN_DATA")

    # An unwritable data directory: ephemeral token plus one stderr line.
    env["PLUGIN_DATA"] = "/proc/vg-verify-not-writable"
    # Both sides write to fd 2 (Python through sys.stderr, Rust directly):
    # capture the descriptor itself so neither bypasses the check.
    sys.stderr.flush()
    saved_fd = os.dup(2)
    read_fd, write_fd = os.pipe()
    os.dup2(write_fd, 2)
    os.close(write_fd)
    try:
        sixth = call(mod.get_or_create_owner_token, 9999)
        sys.stderr.flush()
    finally:
        os.dup2(saved_fd, 2)
        os.close(saved_fd)
    with os.fdopen(read_fd, "r") as pipe:
        line = pipe.read().strip()
    R["tok_ephemeral"] = {
        "len": len(sixth.get("ok", "")),
        "stderr_prefix": line.split("Token file persistence unavailable")[0] if line else None,
        "stderr_has_url": "Unlock URL: http://127.0.0.1:9999/?token=" + sixth.get("ok", "") in line,
        "stderr_errno": "Errno" in line,
    }

    # ---- resolve_default_export_html_path ----------------------------------
    for key in ("XDG_CACHE_HOME",):
        env.pop(key, None)
    for name in ["graph.html", "", "/", "a/b.html", "../../x.html", "é.html", "~x.html"]:
        R[f"export_default[{name!r}]"] = norm(call(mod.resolve_default_export_html_path, name), home)
    exports_dir = Path(home) / ".cache" / "knowledge-compiler" / "exports"
    R["export_default_modes"] = [mode(exports_dir.parent), mode(exports_dir)]
    env["XDG_CACHE_HOME"] = str(Path(home) / "xdg-abs")
    R["export_xdg_abs"] = norm(call(mod.resolve_default_export_html_path, "g.html"), home)
    R["export_xdg_abs_modes"] = [mode(Path(home) / "xdg-abs" / "knowledge-compiler" / "exports")]
    env["XDG_CACHE_HOME"] = "relative-xdg"
    R["export_xdg_relative_ignored"] = norm(call(mod.resolve_default_export_html_path, "g.html"), home)
    env.pop("XDG_CACHE_HOME")

    # ---- sample vault locators ---------------------------------------------
    R["sample_root"] = norm(call(mod.resolve_sample_vault_root), home)
    R["sample_bundle"] = norm(call(mod.resolve_sample_vault_bundle), home)

    # ---- validate_export_output_path -----------------------------------------
    repo = os.environ["VG_REPO"]
    vault = f"{repo}/examples/starter-vault"
    link_home = os.environ.get("VG_LINK_HOME", home)
    pairs = [
        (vault, f"{repo}/out/x.html"),
        (vault, f"{vault}/x.html"),
        (vault, f"{vault}/wiki/x.html"),
        (vault, vault),
        (vault + "/wiki", f"{repo}/out/y.html"),
        (f"{repo}/no/such/vault", f"{repo}/no/such/vault/a.html"),
        (vault, None),
        (vault, 5),
        (None, f"{repo}/out/x.html"),
        (5, f"{repo}/out/x.html"),
        (vault, f"{link_home}/symlink.html"),
        (vault, f"{repo}/examples"),
        (vault, f"{link_home}/linkdir/x.html"),
        (vault, f"{link_home}/linkdir"),
        (f"{link_home}/linkdir", f"{vault}/x.html"),
        (f"{repo}/rust", f"{repo}/rust/out.html"),
        (f"{repo}/rust/vault-graph-rs/src", f"{repo}/rust/vault-graph-rs/x.html"),
        (vault, f"{repo}/out/\x00x.html"),
        ("~", f"{repo}/out/tilde.html"),
        (f"{repo}/out/../examples/starter-vault/../z.html", f"{repo}/out/z.html"),
    ]
    for i, (vr, out) in enumerate(pairs):
        R[f"validate[{i}]"] = norm(call(mod.validate_export_output_path, vr, out), home)
    return R


def python_side() -> dict:
    sys.path.insert(0, os.environ["VG_REPO"] + "/scripts")
    import vault_graph  # noqa: E402

    return run_side(vault_graph)


def rust_side() -> dict:
    sys.path.insert(0, os.environ["VG_RUST_PKG"])
    import vault_graph_rs  # noqa: E402

    return run_side(vault_graph_rs)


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
        json.dump(run_side_python_or_rust(opts.side), sys.stdout, ensure_ascii=True, sort_keys=True)
        return 0

    work = Path(opts.work or Path(repo).parent / "vg-verify")
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for side in ("python", "rust"):
        home = work / f"home_{side}"
        if home.exists():
            subprocess.run(["rm", "-rf", str(home)], check=True)
        home.mkdir(parents=True)
        # Symlink fixtures live in a shared, side-specific directory that the
        # other scenarios never write to.
        link_home = work / f"links_{side}"
        if link_home.exists():
            subprocess.run(["rm", "-rf", str(link_home)], check=True)
        link_home.mkdir(parents=True)
        vault = Path(repo) / "examples" / "starter-vault"
        os.symlink(vault / "index.md", link_home / "symlink.html")
        os.symlink(vault, link_home / "linkdir")
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "TMPDIR": os.environ.get("TMPDIR", str(work)),
            "VG_REPO": repo,
            "VG_LINK_HOME": str(link_home),
            "VG_RUST_PKG": str(Path(repo) / "rust" / "vault-graph-rs" / "python"),
        }
        out = subprocess.run(
            [sys.executable, __file__, "--side", side, "--repo", repo],
            env=env, capture_output=True, text=True, check=False,
        )
        if out.returncode != 0:
            print(f"{side} side failed:\n{out.stderr}", file=sys.stderr)
            return 2
        results[side] = json.loads(out.stdout)
        results[side] = json.loads(json.dumps(results[side]).replace(str(link_home), "$LINKS"))
        results[side] = json.loads(json.dumps(results[side]).replace(str(home), "$HOME"))

    # Documented, deliberate differences: (python value, rust value). They are
    # asserted, so a change on either side is noticed, but they do not fail
    # the run.
    known = {
        # Python creates the plugin data directory when the module is imported
        # (`OWNER_TOKEN_PATH = get_plugin_data_dir() / ...`); the Rust library
        # has no import hook and creates it on the first call instead.
        "tok_data_dir_at_import": (True, False),
    }
    keys = sorted(set(results["python"]) | set(results["rust"]))
    failed = [
        k for k in keys
        if results["python"].get(k) != results["rust"].get(k)
        and known.get(k) != (results["python"].get(k), results["rust"].get(k))
    ]
    for key in keys:
        status = "FAIL" if key in failed else ("KNOWN" if key in known else "PASS")
        print(f"{status}  {key}")
        if key in failed:
            print(f"      python: {json.dumps(results['python'].get(key), ensure_ascii=True)}")
            print(f"      rust:   {json.dumps(results['rust'].get(key), ensure_ascii=True)}")
    agreed = len(keys) - len(failed) - sum(1 for k in known if k in keys)
    print(f"\n{agreed}/{len(keys)} checks agree; {len(known)} documented difference(s); {len(failed)} failed")
    return 1 if failed else 0


def run_side_python_or_rust(side: str) -> dict:
    return python_side() if side == "python" else rust_side()


if __name__ == "__main__":
    raise SystemExit(main())
