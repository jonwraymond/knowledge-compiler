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

"""Value-level Path parity check for compile-graph-html-rs.

    python3 rust/compile-graph-html-rs/kc_verify_compile_graph_html.py

The recorded corpus passes strings, which the original rejects inside
``build_vault_graph``. This runs both sides with real ``Path`` objects in a
fresh HOME and compares the returned export/lint dictionaries.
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
    except Exception as exc:  # noqa: BLE001 - error text is evidence
        return {"error": f"{type(exc).__name__}: {exc}"}


def run_side(side: str, repo: str) -> dict[str, object]:
    home = Path(os.environ["HOME"])
    vault = home / "vault"
    if vault.exists():
        shutil.rmtree(vault)
    shutil.copytree(Path(repo) / "examples" / "starter-vault", vault)
    if side == "python":
        sys.path.insert(0, str(Path(repo) / "scripts"))
        import compile_graph_html as mod  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "scripts"))
        sys.path.insert(0, str(Path(repo) / "rust" / "compile-graph-html-rs" / "python"))
        import compile_graph_html_rs as mod  # type: ignore
    out = home / "out" / "graph.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    res_ok = call(mod.compile_and_verify, vault, out)
    res_default = call(mod.compile_and_verify, vault)
    res_inside = call(mod.compile_and_verify, vault, vault / "inside.html")
    return {
        "ok": res_ok,
        "default": res_default,
        "inside": res_inside,
        "html_exists": out.is_file(),
        "html_size_ok": out.is_file() and out.stat().st_size > 1000,
        "html_mode": oct(out.stat().st_mode & 0o777) if out.is_file() else None,
    }


def run_in_subprocess(side: str, repo: str) -> dict[str, object]:
    proc = subprocess.run(
        [sys.executable, __file__, "--side", side, "--repo", repo],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"{side} failed: {proc.stderr[-4000:]}")
    start = proc.stdout.find("{")
    return json.loads(proc.stdout[start:])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--side", choices=["python", "rust"])
    parser.add_argument("--repo", default=str(Path(__file__).resolve().parents[2]))
    args = parser.parse_args()
    if args.side:
        home = os.environ["HOME"]
        data = run_side(args.side, args.repo)
        print(json.dumps(data, ensure_ascii=False).replace(home, "$HOME"))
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
