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

"""Curated inputs for `rust-anything record` on init-vault-rs.

    . rust/init-vault-rs/record-env.sh
    python3 rust/init-vault-rs/gen_inputs.py > rust/init-vault-rs/inputs.jsonl
    rust-anything record rust/init-vault-rs --count 0 --inputs rust/init-vault-rs/inputs.jsonl

`init_vault` takes `Path | str`, so the recorded cases pass the fixture
target directories `record-env.sh` builds under the synthetic HOME: a fresh
vault, a second call that creates nothing, an existing vault with and without
`force`, a `purpose.md` directory that raises `IsADirectoryError`, a file
where the vault root should be (`NotADirectoryError`), a symlinked root
(`resolve()` follows it) and `init_git=True`. The returned dict only carries
relative POSIX paths, so the cases are date-independent; the starter file
bytes are proven value-by-value in `kc_verify_init_vault.py`.

Order matters: the fixture tree is mutated as the cases run, and replay
rebuilds the same tree and walks the same sequence.

Deterministic (no randomness). The fixture HOME is baked into the corpus;
re-record after moving the checkout.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--record-home", default=None)
    opts = parser.parse_args()
    home = Path(
        os.path.abspath(
            opts.record_home
            or os.environ.get("IV_RECORD_HOME", "")
            or (Path(__file__).resolve().parent.parent.parent / "iv-record-home")
        )
    )
    if not (home / "kv-existing").is_dir():
        sys.stderr.write("run inside `. rust/init-vault-rs/record-env.sh`\n")
        return 2

    # A fresh vault: every directory and starter file is created.
    add("init_vault", str(home / "kv-new"))
    # A second call on the same vault creates nothing.
    add("init_vault", str(home / "kv-new"))
    # An existing vault keeps its custom `index.md` without `force`...
    add("init_vault", str(home / "kv-existing"))
    # ...and rewrites every starter file with `force=True`.
    add("init_vault", str(home / "kv-existing"), True)
    # A `purpose.md` directory fails the first write (`IsADirectoryError`).
    add("init_vault", str(home / "kv-dir-blocked"), True)
    # A file where the vault root should be fails the first `mkdir`.
    add("init_vault", str(home / "blocked"))
    # `resolve()` follows a symlinked vault root.
    add("init_vault", str(home / "link-vault"))
    # `init_git=True` runs `git init -b main` once; the second call sees `.git`.
    add("init_vault", str(home / "kv-git"), init_git=True)
    add("init_vault", str(home / "kv-git"), init_git=True)
    # Defaults: `force=False, as_json=False, quiet=False, init_git=False`.
    add("init_vault", str(home / "kv-default"), False, False, True, False)

    # `Path(target_path)` raises `TypeError` for anything else.
    add("init_vault", 5)
    add("init_vault", None)
    add("init_vault", {"a": 1})
    add("init_vault", ["kv"])

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
