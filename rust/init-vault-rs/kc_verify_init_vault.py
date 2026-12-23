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

"""Value-level parity checks for init-vault-rs.

    python3 rust/init-vault-rs/kc_verify_init_vault.py

The recorded corpus (`cases.jsonl`) compares the returned dict for 14 calls,
including the error paths (`IsADirectoryError` on a `purpose.md` directory,
`NotADirectoryError` on a file where the vault root should be) and the
symlinked root. Its dict only names the paths it created, so what is proven
here, value by value and side by side, is the bytes and modes of every
directory and starter file, the `{today}` substitution in `purpose.md`,
`index.md`, `log.md` and `wiki/skill-impact.md`, the `force` and non-`force`
behaviour on an existing vault, the relative and `~`-prefixed target paths
(the source does not `expanduser`), and the `Path(...)` TypeError texts and
"too many arguments" contract. (`bytes` arguments cannot cross the JSON
bridge, so their type-name text is not compared here.)

Each side runs in a fresh subprocess with its own throwaway HOME and cwd;
both sides print one JSON object and every key must agree exactly.

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import datetime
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


def quiet_call(mod, *args, **kwargs):
    """`init_vault` with `quiet=True`, so neither side prints its summary."""
    if len(args) < 4:
        kwargs = {"quiet": True, **kwargs}
    return call(mod.init_vault, *args, **kwargs)


def replace_roots(text: str, roots: list[str]) -> str:
    for index, root in enumerate(roots):
        text = text.replace(root, f"$ROOT{index}")
    return text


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


def mode(path: Path) -> str | None:
    try:
        return oct(stat.S_IMODE(os.lstat(path).st_mode))
    except OSError:
        return None


def tree_snapshot(root: Path, roots: list[str]) -> dict:
    out = {}
    if not root.exists() and not root.is_symlink():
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


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        return f"<{type(exc).__name__}: {exc}>"


def run_side(mod) -> dict:
    home = Path(os.environ["IV_HOME"])
    roots = [str(home)]
    R: dict = {}
    today = datetime.date.today().isoformat()

    # ---- a fresh vault: directories, files, bytes, modes --------------------
    fresh = home / "fresh"
    R["fresh"] = norm(quiet_call(mod, fresh), roots)
    R["fresh_tree"] = tree_snapshot(fresh, roots)
    R["fresh_dirs"] = [
        mode(fresh / rel)
        for rel in (
            "raw",
            "raw/assets",
            "wiki",
            "wiki/sources",
            "wiki/entities",
            "wiki/concepts",
            "wiki/patterns",
            "wiki/synthesis",
            "bases",
            ".obsidian",
        )
    ]
    R["fresh_files"] = [
        mode(fresh / rel)
        for rel in (
            "purpose.md",
            "GEMINI.md",
            "index.md",
            "log.md",
            "wiki/index.md",
            "wiki/skill-impact.md",
            ".gitignore",
            "bases/Architecture Catalog.base",
            "bases/Customer & Entity Directory.base",
            "bases/Recently Touched.base",
            "bases/Sources & Synthesis.base",
        )
    ]
    R["fresh_today"] = [
        "## " + today in read_text(fresh / "log.md"),
        "created: " + today in read_text(fresh / "purpose.md"),
        "updated: " + today in read_text(fresh / "purpose.md"),
        "created: " + today in read_text(fresh / "wiki" / "skill-impact.md"),
        "{today}" not in read_text(fresh / "purpose.md"),
        "{today}" not in read_text(fresh / "index.md"),
        "{today}" not in read_text(fresh / "log.md"),
        "{today}" not in read_text(fresh / "wiki" / "skill-impact.md"),
    ]
    R["gitignore"] = read_text(fresh / ".gitignore")
    R["index_head"] = read_text(fresh / "index.md")[:120]

    # ---- a second call on the same vault creates nothing --------------------
    R["fresh_again"] = norm(quiet_call(mod, fresh), roots)
    R["fresh_tree_again"] = tree_snapshot(fresh, roots)

    # ---- an existing vault: custom file kept, then rewritten by force ------
    existing = home / "existing"
    (existing / "wiki").mkdir(parents=True)
    (existing / "index.md").write_text("custom index\n", encoding="utf-8")
    (existing / "log.md").write_text("custom log\n", encoding="utf-8")
    R["existing_keep"] = norm(quiet_call(mod, existing), roots)
    R["existing_index_after_keep"] = read_text(existing / "index.md")
    R["existing_log_after_keep"] = read_text(existing / "log.md")
    R["existing_tree_keep"] = tree_snapshot(existing, roots)
    R["existing_force"] = norm(quiet_call(mod, existing, True), roots)
    R["existing_index_after_force"] = read_text(existing / "index.md")
    R["existing_tree_force"] = tree_snapshot(existing, roots)

    # ---- error paths -------------------------------------------------------
    blocked = home / "blocked"
    blocked.write_text("not a vault\n", encoding="utf-8")
    R["blocked"] = norm(quiet_call(mod, blocked), roots)
    R["blocked_force"] = norm(quiet_call(mod, blocked, True), roots)
    R["blocked_unchanged"] = read_text(blocked)

    dir_blocked = home / "dir-blocked"
    (dir_blocked / "purpose.md").mkdir(parents=True)
    (dir_blocked / "GEMINI.md").write_text("old gemini\n", encoding="utf-8")
    R["dir_blocked"] = norm(quiet_call(mod, dir_blocked), roots)
    R["dir_blocked_force"] = norm(quiet_call(mod, dir_blocked, True), roots)
    R["dir_blocked_tree"] = tree_snapshot(dir_blocked, roots)

    # A file where `wiki` should be: `wiki/sources` raises ENOTDIR there.
    wiki_blocked = home / "wiki-blocked"
    wiki_blocked.mkdir()
    (wiki_blocked / "wiki").write_text("a file\n", encoding="utf-8")
    R["wiki_blocked"] = norm(quiet_call(mod, wiki_blocked), roots)
    R["wiki_blocked_tree"] = tree_snapshot(wiki_blocked, roots)

    # ---- symlinked root: resolve() follows it ------------------------------
    real = home / "real"
    real.mkdir()
    link = home / "link"
    link.symlink_to(real)
    R["link"] = norm(quiet_call(mod, link), roots)
    R["link_is_symlink"] = link.is_symlink()
    R["real_is_dir"] = real.is_dir()
    R["link_tree"] = tree_snapshot(real, roots)

    # ---- relative and `~` paths (no expanduser in the source) --------------
    R["relative"] = norm(quiet_call(mod, "relative-vault"), roots)
    R["relative_tree"] = tree_snapshot(home / "relative-vault", roots)
    R["tilde"] = norm(quiet_call(mod, "~/tilde-vault"), roots)
    R["tilde_tree"] = tree_snapshot(home / "~" / "tilde-vault", roots)
    R["tilde_created_under_cwd"] = (home / "~").is_dir()

    # ---- argument contracts ------------------------------------------------
    for label, args in (
        ("int", (5,)),
        ("none", (None,)),
        ("dict", ({"a": 1},)),
        ("list", (["kv"],)),
        ("bool", (True,)),
        ("float", (1.5,)),
    ):
        R[f"type_{label}"] = call(mod.init_vault, *args)
    R["too_many"] = call(mod.init_vault, home / "extra", False, False, False, False, True)
    R["no_args"] = call(mod.init_vault)
    return R


def python_side() -> dict:
    sys.path.insert(0, os.environ["IV_REPO_SRC"])
    import scripts.init_vault as init_vault  # noqa: E402

    return run_side(init_vault)


def rust_side() -> dict:
    sys.path.insert(0, os.environ["IV_RUST_PKG"])
    import init_vault_rs  # noqa: E402

    return run_side(init_vault_rs)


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

    work = Path(opts.work or Path(repo).parent / "iv-verify")
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for side in ("python", "rust"):
        base = work / f"tree_{side}"
        if base.exists():
            subprocess.run(["rm", "-rf", str(base)], check=True)
        home = base / "home"
        home.mkdir(parents=True)
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "TMPDIR": os.environ.get("TMPDIR", str(work)),
            "IV_HOME": str(home),
            "IV_REPO_SRC": repo,
            "IV_RUST_PKG": str(Path(repo) / "rust" / "init-vault-rs" / "python"),
        }
        out = subprocess.run(
            [sys.executable, __file__, "--side", side, "--repo", repo],
            env=env,
            cwd=str(home),
            capture_output=True,
            text=True,
            check=False,
        )
        if out.returncode != 0:
            print(f"{side} side failed:\n{out.stderr}", file=sys.stderr)
            return 2
        results[side] = json.loads(out.stdout)

    keys = sorted(set(results["python"]) | set(results["rust"]))
    failed = [
        key for key in keys if results["python"].get(key) != results["rust"].get(key)
    ]
    for key in keys:
        print(f"{'FAIL' if key in failed else 'PASS'}  {key}")
        if key in failed:
            print(f"      python: {json.dumps(results['python'].get(key), ensure_ascii=True)}")
            print(f"      rust:   {json.dumps(results['rust'].get(key), ensure_ascii=True)}")
    agreed = len(keys) - len(failed)
    print(f"\n{agreed}/{len(keys)} checks agree; {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
