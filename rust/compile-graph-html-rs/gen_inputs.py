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

"""Curated inputs for `rust-anything record` on compile-graph-html-rs.

    . rust/compile-graph-html-rs/record-env.sh
    python3 rust/compile-graph-html-rs/gen_inputs.py > rust/compile-graph-html-rs/inputs.jsonl
    rust-anything record rust/compile-graph-html-rs --count 0 --inputs rust/compile-graph-html-rs/inputs.jsonl
"""

from __future__ import annotations

import json
import os
from pathlib import Path

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def main() -> int:
    home = Path(
        os.path.abspath(
            os.environ.get(
                "CGH_RECORD_HOME",
                str(Path(__file__).resolve().parents[2] / "cgh-record-home"),
            )
        )
    )
    vault = str(home / "vault")
    missing = str(home / "missing-vault")
    no_wiki = str(home / "no-wiki")
    out_html = str(home / "out" / "graph.html")
    inside_html = str(Path(vault) / "graph.html")

    # String Path arguments record the original's real string/Path contract.
    add("compile_and_verify", vault, out_html)
    add("compile_and_verify", vault, None)
    add("compile_and_verify", vault, out_html)
    add("compile_and_verify", vault, inside_html)
    add("compile_and_verify", missing, out_html)
    add("compile_and_verify", no_wiki, out_html)
    add("compile_and_verify", None, None)

    for case in OUT:
        print(json.dumps(case, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
