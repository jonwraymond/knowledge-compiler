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

"""Value-level Path parity checks for vault-lint-rs.

    python3 rust/vault-lint-rs/kc_verify_vault_lint.py
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path


def call(fn, *args, **kwargs):
    try:
        return {"ok": fn(*args, **kwargs)}
    except Exception as exc:  # noqa: BLE001
        return {"error": f"{type(exc).__name__}: {exc}"}


def run_side(side: str, repo: str) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    vault = home / "vault"
    if vault.exists():
        shutil.rmtree(vault)
    (vault / "wiki" / "concepts").mkdir(parents=True)
    (vault / "GEMINI.md").write_text("# Vault\n", encoding="utf-8")
    (vault / "index.md").write_text("---\nokf_version: \"0.3\"\n---\n# Index\n", encoding="utf-8")
    note = vault / "wiki" / "concepts" / "Clean Note.md"
    note.write_text("---\ntitle: Clean Note\ntype: concept\nstatus: stable\n---\n# Clean Note\n", encoding="utf-8")
    if side == "python":
        sys.path.insert(0, str(Path(repo) / "scripts"))
        import vault_lint as mod  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "vault-lint-rs" / "python"))
        import vault_lint_rs as mod  # type: ignore
    return {
        "find_root": call(mod.find_vault_root, note),
        "find_root_missing": call(mod.find_vault_root, home / "missing" / "deep"),
        "approve": call(mod.approve_human_note, vault, note, "human:alice", "2026-01-02T00:00:00Z"),
        "approve_twice": call(mod.approve_human_note, vault, note, "bob", "2026-01-03T00:00:00Z"),
        "lint": call(mod.run_vault_lint, vault),
        "convert": call(mod.convert_wikilinks_to_markdown_links, vault),
        "migrate": call(mod.migrate_vault_to_v03, vault, True),
        "parse_yaml": call(mod.parse_simple_yaml, "---\ntitle: X\n---\n"),
    }


def run_in_subprocess(side: str, repo: str) -> dict[str, object]:
    proc = subprocess.run(
        [sys.executable, __file__, "--side", side, "--repo", repo],
        capture_output=True, text=True, check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"{side} failed: {proc.stderr[-4000:]}")
    return json.loads(proc.stdout[proc.stdout.find("{"):])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--side", choices=["python", "rust"])
    parser.add_argument("--repo", default=str(Path(__file__).resolve().parents[2]))
    args = parser.parse_args()
    if args.side:
        data = run_side(args.side, args.repo)
        print(json.dumps(data, ensure_ascii=False, default=str).replace(os.environ["HOME"], "$HOME"))
        return 0
    results = {}
    for side in ("python", "rust"):
        home = Path(os.environ["HOME"])
        home.mkdir(parents=True, exist_ok=True)
        for child in list(home.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
        results[side] = run_in_subprocess(side, args.repo)
    checks = {k: results["python"][k] == results["rust"][k] for k in results["python"]}
    passed = sum(1 for v in checks.values() if v)
    for k, ok in checks.items():
        print(f"{'PASS' if ok else 'FAIL'} {k}")
        if not ok:
            print("  python:", json.dumps(results["python"].get(k), ensure_ascii=False)[:1200])
            print("  rust  :", json.dumps(results["rust"].get(k), ensure_ascii=False)[:1200])
    print(f"{passed}/{len(checks)} value checks agree")
    return 0 if passed == len(checks) else 1


if __name__ == "__main__":
    raise SystemExit(main())
