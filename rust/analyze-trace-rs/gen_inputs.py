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

"""Curated inputs for `rust-anything record` on analyze-trace-rs.

    python3 rust/analyze-trace-rs/gen_inputs.py > rust/analyze-trace-rs/inputs.jsonl
    . rust/analyze-trace-rs/record-env.sh
    rust-anything record rust/analyze-trace-rs --count 0 --inputs rust/analyze-trace-rs/inputs.jsonl

`analyze_transcript` takes `str | Path` arguments, so the recorded cases can
pass fixture paths directly (absolute, computed at generation time) and cover
the real transcript/error-log parsing and proposal writes. The symlinks and
fake vault/proposal roots the cases rely on are created by `record-env.sh`.

Deterministic (no randomness). Re-run after moving the checkout: the absolute
fixture and synthetic-HOME paths are baked into the corpus.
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
    parser.add_argument("--repo", default=os.getcwd(), help="checkout root")
    parser.add_argument("--record-home", default=None, help="synthetic HOME used by record-env.sh")
    opts = parser.parse_args()
    repo = Path(os.path.abspath(opts.repo))
    home = Path(
        os.path.abspath(
            opts.record_home or str(Path(repo).parent / "at-record-home")
        )
    )
    fx = repo / "rust" / "analyze-trace-rs" / "fixtures"
    basic = str(fx / "transcript_basic.jsonl")
    empty = str(fx / "transcript_empty.jsonl")
    invalid = str(fx / "transcript_invalid.jsonl")
    bad_tools = str(fx / "transcript_bad_toolcalls.jsonl")
    many = str(fx / "transcript_many.jsonl")
    err_basic = str(fx / "error_traces_basic.jsonl")
    err_many = str(fx / "error_traces_many.jsonl")

    add("analyze_transcript")
    add("analyze_transcript", None, None, False, None)
    add("analyze_transcript", basic)
    add("analyze_transcript", basic, None)
    add("analyze_transcript", empty)
    add("analyze_transcript", invalid)
    add("analyze_transcript", bad_tools)
    add("analyze_transcript", None, err_basic)
    add("analyze_transcript", basic, err_basic)
    add("analyze_transcript", basic, "~/at-error.jsonl")

    # Missing inputs call `sys.exit(1)`; the recorder re-raises SystemExit, so
    # they are proven by kc_verify_analyze_trace.py instead of the corpus.

    # Path(...) type errors
    add("analyze_transcript", {"a": 1})
    add("analyze_transcript", 5)
    add("analyze_transcript", ["x"])
    add("analyze_transcript", basic, {"a": 1})
    add("analyze_transcript", basic, 5)

    # --propose paths; propose/proposal_dir are keyword-only in the source
    add("analyze_transcript", basic, err_basic, propose=True)
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "props-ok"))
    add(
        "analyze_transcript",
        basic,
        None,
        propose=True,
        proposal_dir=str(home / "props-nested" / "a" / "b"),
    )
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "SKILL.md"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "dir" / "Agents.md"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "GEMINI.md"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "Claude.md"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "wiki" / "props"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "x" / "Wiki" / "y"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "symlink-props"))
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "symlink-props" / "sub"))
    add(
        "analyze_transcript",
        basic,
        err_basic,
        propose=True,
        proposal_dir=str(home / "fake-vault" / "proposals"),
    )
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=str(home / "props-linked"))
    add(
        "analyze_transcript",
        basic,
        err_basic,
        propose=True,
        proposal_dir=str(home / "symlink-parent" / "child"),
    )
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=5)
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir={"a": 1})
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=[])
    add("analyze_transcript", basic, err_basic, propose=True, proposal_dir=True)

    # many clusters: 10 error + 10 correction proposals, ids increment
    add("analyze_transcript", many, err_many, propose=True, proposal_dir=str(home / "props-many"))
    add("analyze_transcript", many, err_basic, propose=True, proposal_dir=str(home / "props-many2"))
    add("analyze_transcript", many)
    add("analyze_transcript", None, err_many, propose=True, proposal_dir=str(home / "props-many2"))

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
