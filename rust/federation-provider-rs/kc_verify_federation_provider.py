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

"""Value-level Path parity checks for federation-provider-rs.

    python3 rust/federation-provider-rs/kc_verify_federation_provider.py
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
    shared = home / "shared-okf-patterns"
    vault = home / "ObsidianVault"
    for d in (shared, vault):
        if d.exists():
            shutil.rmtree(d)
    (shared / "wiki" / "concepts").mkdir(parents=True)
    (shared / "wiki" / "patterns").mkdir(parents=True)
    (shared / "wiki" / "concepts" / "Clean Concept.md").write_text(
        "---\ntitle: Clean Concept\ntype: concept\ntags: [a]\n---\n# Clean\nCloud Run and BigQuery.\n",
        encoding="utf-8",
    )
    (vault / "wiki" / "concepts").mkdir(parents=True)
    (vault / "GEMINI.md").write_text("# Vault\n", encoding="utf-8")
    (vault / "wiki" / "concepts" / "Note.md").write_text("# Note\nAcmeCorp.\n", encoding="utf-8")
    if side == "python":
        sys.path.insert(0, str(Path(repo) / "scripts"))
        import federation_provider as mod  # type: ignore
    else:
        sys.path.insert(0, str(Path(repo) / "rust" / "federation-provider-rs" / "python"))
        import federation_provider_rs as mod  # type: ignore
    good_note = shared / "wiki" / "concepts" / "Clean Concept.md"
    vault_note = vault / "wiki" / "concepts" / "Note.md"
    outside = home / "outside" / "x.md"
    outside.parent.mkdir(parents=True)
    outside.write_text("# x\n", encoding="utf-8")
    return {
        "catalog": call(mod.list_ce_patterns_catalog, shared),
        "root_explicit": call(mod.resolve_ce_patterns_root, shared),
        "sanitize_vault": call(mod.sanitize_query_for_federation, "AcmeCorp Cloud Run /home/alice/x", vault),
        "verify_good": call(mod.verify_ce_patterns_isolation, good_note, shared, vault),
        "verify_vault": call(mod.verify_ce_patterns_isolation, vault_note, shared, vault),
        "verify_outside": call(mod.verify_ce_patterns_isolation, outside, shared, vault),
        "defang": call(mod.defang_non_allowlisted_links, "[x](https://evil.example/x)"),
        "polish": call(mod.polish_markdown_for_okf_export, "A [[Target|Alias]]\n---\n## Related Notes\n- x\n"),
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
        text = json.dumps(data, ensure_ascii=False, default=str).replace(os.environ["HOME"], "$HOME")
        print(text.replace(os.environ.get("USER", "\0"), "USER"))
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
