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

"""Value-level parity checks for install-plugin-rs.

    python3 rust/install-plugin-rs/kc_verify_install_plugin.py

The recorded corpus passes `Path` parameters as plain strings, so it records
the `AttributeError` contract and `detect_installed_harnesses`'s real
detection, but it cannot show what `install_global_plugin` and
`sync_repo_marketplace_bundle` write. Those are proven here, value by value:
each side runs in a fresh subprocess with its own throwaway fixture checkout
and HOME, and the returned dicts plus every installed file (path, mode,
bytes) are compared exactly.

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import hashlib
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


def norm(value, roots: list[str]):
    if isinstance(value, dict):
        return {k: norm(v, roots) for k, v in value.items()}
    if isinstance(value, list):
        return [norm(v, roots) for v in value]
    if isinstance(value, Path):
        return replace_roots(str(value), roots)
    if isinstance(value, str):
        return replace_roots(value, roots)
    return value


def replace_roots(text: str, roots: list[str]) -> str:
    for index, root in enumerate(roots):
        text = text.replace(root, f"$ROOT{index}")
    return text


def mode(path: Path) -> str | None:
    try:
        return oct(stat.S_IMODE(os.lstat(path).st_mode))
    except OSError:
        return None


def tree_snapshot(root: Path, roots: list[str]) -> dict:
    out = {}
    if not root.exists():
        return {"<missing>": True}
    for path in sorted(root.rglob("*")):
        rel = replace_roots(str(path), roots)
        if path.is_symlink():
            out[rel] = {"symlink": replace_roots(os.readlink(path), roots)}
        elif path.is_dir():
            out[rel] = {"dir": True, "mode": mode(path)}
        else:
            data = path.read_bytes()
            out[rel] = {
                "mode": mode(path),
                "sha256": hashlib.sha256(data).hexdigest(),
                "size": len(data),
            }
    return out


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def build_repo(root: Path, variant: str) -> None:
    """A miniature checkout with the files the installer copies."""
    write(root / "scripts" / "install_plugin.py", "PLACEHOLDER\n")
    write(root / "scripts" / "vault_hooks.py", "PLACEHOLDER\n")
    write(root / "scripts" / "vault_graph.py", "PLACEHOLDER\n")
    write(root / "scripts" / "__init__.py", "")
    write(root / "scripts" / "hooks" / "session_sync.py", "PLACEHOLDER\n")
    write(root / "scripts" / "hooks" / "auto_sync_vault.py", "PLACEHOLDER\n")
    write(root / "scripts" / "hooks" / "log_tool_failure.py", "PLACEHOLDER\n")
    write(root / "scripts" / "hooks" / "__init__.py", "")
    write(root / "scripts" / "notes.txt", "not a python file\n")
    write(root / "rules" / "AGENTS.md", "# Rules\n")
    write(root / "examples" / "starter-vault" / "index.md", "# Index\n")
    write(root / "examples" / "starter-vault" / "wiki" / "note.md", "# Note\n")
    write(root / "STABILITY.md", "# Stability\n")

    if variant == "skills":
        write(root / "skills" / "ingest" / "SKILL.md", "---\nname: ingest\n---\n")
        write(root / "skills" / "ingest" / "scripts" / "extract_source.py", "SCRIPT\n")
        write(root / "skills" / "vault-graph" / "SKILL.md", "---\nname: vault-graph\n---\n")
        write(root / "skills" / "knowledge-compiler" / "SKILL.md", "wrapper\n")
        (root / "skills" / "no-skill-file").mkdir(parents=True, exist_ok=True)
        write(root / "skills" / "not-a-skill" / "README.md", "no SKILL.md\n")
        write(root / "skills" / "loose.md", "a file, not a folder\n")
        write(root / "assets" / "logo.svg", "<svg>repo logo</svg>\n")
        write(root / "sidecars" / "vault_graph" / "server.py", "# repo server\n")
        write(root / "sidecars" / "vault_graph" / "launcher.mjs", "// launcher\n")
        write(root / "sidecars" / "vault_graph" / "sidecar.json", "{}\n")
    else:
        # `.agents/skills` wins over `skills/`; assets and sidecars are absent
        # so the embedded logo, sidecar server and preload.js are used.
        write(root / ".agents" / "skills" / "ingest" / "SKILL.md", "---\nname: ingest\n---\n")
        write(
            root / ".agents" / "skills" / "ingest" / "scripts" / "extract_source.py", "SCRIPT\n"
        )
        write(
            root / ".agents" / "skills" / "wikiskill" / "scripts" / "analyze_trace.py", "SCRIPT\n"
        )
        write(root / ".agents" / "skills" / "vault-query" / "SKILL.md", "---\nname: q\n---\n")
        write(root / ".agents" / "rules" / "AGENTS.md", "# Agent rules\n")
        write(root / "skills" / "ignored" / "SKILL.md", "ignored\n")
        (root / "sidecars" / "vault_graph").mkdir(parents=True, exist_ok=True)
        write(root / "sidecars" / "vault_graph" / "launcher.mjs", "// launcher\n")


def build_home(home: Path, with_plugin: bool) -> None:
    (home / ".gemini" / "antigravity_cli").mkdir(parents=True)
    (home / ".gemini" / "antigravity").mkdir(parents=True)
    (home / ".antigravitycli").write_text("", encoding="utf-8")
    (home / ".local" / "bin").mkdir(parents=True)
    (home / ".local" / "bin" / "agy").write_text("", encoding="utf-8")
    write(home / ".gemini" / "config" / "hooks.json", '{"unrelated": {"enabled": true}}\n')
    stale = home / ".gemini" / "config" / "sidecars" / "vault_graph"
    stale.mkdir(parents=True)
    (stale / "stale.txt").write_text("stale\n", encoding="utf-8")
    if with_plugin:
        write(
            home / ".agent" / "plugins" / "knowledge-compiler" / "hooks.json",
            '{"vault-session-start": {"enabled": true}, "other-hook": {"enabled": false}}\n',
        )


def run_side(mod) -> dict:
    roots = [os.environ["IP_HOME"], os.environ["IP_REPO_A"], os.environ["IP_REPO_B"]]
    home = Path(os.environ["IP_HOME"])
    repo_a = Path(os.environ["IP_REPO_A"])
    repo_b = Path(os.environ["IP_REPO_B"])
    plugin_dir = home / ".agent" / "plugins" / "knowledge-compiler"
    R: dict = {}

    # ---- detect_installed_harnesses ----------------------------------------
    R["detect[default]"] = norm(call(mod.detect_installed_harnesses), roots)
    R["detect[home_a]"] = norm(call(mod.detect_installed_harnesses, home), roots)
    R["detect[home_b]"] = norm(call(mod.detect_installed_harnesses, repo_b), roots)
    R["detect[str]"] = norm(call(mod.detect_installed_harnesses, str(home)), roots)

    # ---- install_global_plugin: explicit target ----------------------------
    R["install[explicit]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home), roots
    )
    R["install_tree[explicit]"] = tree_snapshot(plugin_dir, roots)
    R["install_logs_modes"] = [
        mode(plugin_dir),
        mode(plugin_dir / "logs"),
        mode(plugin_dir / "assets"),
        mode(plugin_dir / "rules"),
        mode(plugin_dir / "scripts"),
        mode(plugin_dir / "scripts" / "hooks"),
        mode(plugin_dir / "sidecars" / "vault_graph"),
        mode(plugin_dir / "sidecars" / "vault_graph" / "server.py"),
        mode(plugin_dir / "sidecars" / "vault_graph" / "preload.js"),
    ]
    R["legacy_sidecar_removed"] = not (
        home / ".gemini" / "config" / "sidecars" / "vault_graph"
    ).exists()
    R["home_tree"] = tree_snapshot(home, roots)

    # Preserving the flags the previous install wrote.
    R["install[preserve]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True), roots
    )
    # Without preserve the first install's flags are replaced.
    R["install[no_preserve]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, False), roots
    )

    # ---- hook toggles go through the ported vault_hooks helpers ------------
    R["install[enable_sync]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True, "sync"), roots
    )
    R["hooks[enable_sync]"] = (plugin_dir / "hooks.json").read_text(encoding="utf-8")
    R["install[enable_wikiskill]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True, "wikiskill"), roots
    )
    R["hooks[enable_wikiskill]"] = (plugin_dir / "hooks.json").read_text(encoding="utf-8")
    R["install[enable_bogus]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True, "bogus"), roots
    )
    R["install[disable_sync]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True, None, "sync"), roots
    )
    R["hooks[disable_sync]"] = (plugin_dir / "hooks.json").read_text(encoding="utf-8")
    R["install[enable_all_bool]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True, True), roots
    )
    R["install[disable_all_bool]"] = norm(
        call(mod.install_global_plugin, repo_a, plugin_dir, home, True, False, True), roots
    )
    R["hooks[disable_all]"] = (plugin_dir / "hooks.json").read_text(encoding="utf-8")
    R["home_tree[end]"] = tree_snapshot(home, roots)

    # ---- second variant: `.agents/skills`, embedded logo and sidecar --------
    plugin_b = home / "variant-b"
    R["install[variant_b]"] = norm(
        call(mod.install_global_plugin, repo_b, plugin_b, home), roots
    )
    R["install_tree[variant_b]"] = tree_snapshot(plugin_b, roots)
    R["repo_a_tree"] = tree_snapshot(repo_a, roots)
    R["repo_b_tree_after_install"] = tree_snapshot(repo_b, roots)

    # ---- sync_repo_marketplace_bundle on a copy ----------------------------
    R["bundle[a]"] = norm(call(mod.sync_repo_marketplace_bundle, repo_a), roots)
    R["bundle_a_tree"] = tree_snapshot(repo_a, roots)
    R["bundle[b]"] = norm(call(mod.sync_repo_marketplace_bundle, repo_b), roots)
    R["bundle_b_tree"] = tree_snapshot(repo_b, roots)
    R["bundle[str]"] = norm(call(mod.sync_repo_marketplace_bundle, str(repo_b)), roots)
    R["bundle[int]"] = norm(call(mod.sync_repo_marketplace_bundle, 5), roots)
    return R


def python_side() -> dict:
    sys.path.insert(0, os.environ["IP_REPO_SRC"] + "/scripts")
    import install_plugin  # noqa: E402

    return run_side(install_plugin)


def rust_side() -> dict:
    sys.path.insert(0, os.environ["IP_RUST_PKG"])
    import install_plugin_rs  # noqa: E402

    return run_side(install_plugin_rs)


def run_side_entry(side: str) -> dict:
    return python_side() if side == "python" else rust_side()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--side", choices=["python", "rust"], help="run one side and print JSON")
    parser.add_argument("--repo", default=None, help="checkout root (default: git toplevel)")
    parser.add_argument("--work", default=None, help="directory for the throwaway trees")
    opts = parser.parse_args()

    if opts.repo is None:
        opts.repo = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    repo = os.path.abspath(opts.repo)

    if opts.side:
        json.dump(run_side_entry(opts.side), sys.stdout, ensure_ascii=True, sort_keys=True)
        return 0

    work = Path(opts.work or Path(repo).parent / "ip-verify")
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for side in ("python", "rust"):
        base = work / f"tree_{side}"
        if base.exists():
            subprocess.run(["rm", "-rf", str(base)], check=True)
        base.mkdir(parents=True)
        home = base / "home"
        home.mkdir()
        repo_a = base / "repo_a"
        repo_b = base / "repo_b"
        repo_a.mkdir()
        repo_b.mkdir()
        build_home(home, with_plugin=False)
        build_repo(repo_a, "skills")
        build_repo(repo_b, "agents")
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "TMPDIR": os.environ.get("TMPDIR", str(work)),
            "IP_HOME": str(home),
            "IP_REPO_A": str(repo_a),
            "IP_REPO_B": str(repo_b),
            "IP_REPO_SRC": repo,
            "IP_RUST_PKG": str(Path(repo) / "rust" / "install-plugin-rs" / "python"),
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


if __name__ == "__main__":
    raise SystemExit(main())
