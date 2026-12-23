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

"""Value-level parity checks for okf-rs.

    python3 rust/okf-rs/kc_verify_okf.py

The recorded corpus passes JSON-bridge arguments, so `Path` parameters arrive
as plain strings and `datetime` `now`/`val` arguments cannot cross at all. This
script runs the Python original and the Rust bindings in fresh subprocesses with
identical throwaway fixture trees, passing real `Path` objects and `datetime`
values into both. Every returned dict, string, tuple, datetime and hash is
compared value by value, and exception messages are compared exactly as
`Type: message`.

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

REPO = Path(__file__).resolve().parent.parent.parent
ORIGINAL = REPO / "scripts" / "okf.py"
RUST_PKG = REPO / "rust" / "okf-rs" / "python"

CHECKS = 0
FAILURES: list[str] = []


def check(label: str, condition: bool, detail: str = "") -> None:
    global CHECKS
    CHECKS += 1
    if not condition:
        FAILURES.append(f"{label}: {detail}")


def call(fn: Any, *args: Any, **kwargs: Any) -> dict[str, Any]:
    try:
        return {"ok": fn(*args, **kwargs)}
    except BaseException as exc:  # noqa: BLE001 - the error text is the evidence
        return {"error": f"{type(exc).__name__}: {exc}"}


def replace_root(text: str, roots: list[str]) -> str:
    for index, root in enumerate(roots):
        text = text.replace(root, f"$ROOT{index}")
    return text


def norm(value: Any, roots: list[str]) -> Any:
    if isinstance(value, dt.datetime):
        return {"$datetime": value.isoformat()}
    if isinstance(value, dt.date):
        return {"$date": value.isoformat()}
    if isinstance(value, Path):
        return {"$path": replace_root(str(value), roots)}
    if value is None or isinstance(value, (bool, str)):
        if isinstance(value, str):
            return replace_root(value, roots)
        return value
    if isinstance(value, int):
        if abs(value) > 2**53:
            return {"$int": str(value)}
        return value
    if isinstance(value, float):
        if math.isnan(value):
            return {"$num": "NaN"}
        if math.isinf(value):
            return {"$num": "Infinity" if value > 0 else "-Infinity"}
        if value == 0 and math.copysign(1, value) < 0:
            return {"$num": "-0"}
        if value.is_integer():
            return {"$float": repr(value)}
        return value
    if isinstance(value, tuple):
        return {"$tuple": [norm(x, roots) for x in value]}
    if isinstance(value, list):
        return [norm(x, roots) for x in value]
    if isinstance(value, set):
        return {"$set": sorted((norm(x, roots) for x in value), key=json.dumps)}
    if isinstance(value, dict):
        return {str(k): norm(v, roots) for k, v in value.items()}
    return {"$repr": type(value).__name__}


def fm(yaml_text: str, body: str = "Body\n", nl: str = "\n") -> str:
    return f"---{nl}{yaml_text}{nl}---{nl}{body}"


def build_fixture(root: Path) -> None:
    bundle = root / "bundle"
    for rel in [
        "notes/sub",
        "shared",
        "notes/shared",
        "sub",
    ]:
        (bundle / rel).mkdir(parents=True, exist_ok=True)
    files = {
        "index.md": "# Index\n",
        "notes/a.md": "# A\n",
        "notes/sub/b.md": "# B\n",
        "s.md": "# S\n",
        "shared/s.md": "# Shared\n",
        "notes/shared/s.md": "# Notes shared\n",
        "sub/x.md": "# X\n",
        "notes/empty.md": "# Empty\n",
        "hello world.md": "# Space\n",
    }
    for rel, text in files.items():
        (bundle / rel).write_text(text, encoding="utf-8")
    (root / "outside.md").write_text("# Outside\n", encoding="utf-8")
    link = bundle / "link.md"
    if not link.exists() and not link.is_symlink():
        link.symlink_to("notes/a.md")


def run_side(mod: Any) -> dict[str, Any]:
    root = Path(os.environ["OKF_FIXTURE"])
    root_s = str(root)
    roots = [root_s]
    bundle = root / "bundle"
    index = bundle / "index.md"
    note_a = bundle / "notes" / "a.md"
    sub_x = bundle / "sub" / "x.md"
    link = bundle / "link.md"
    R: dict[str, Any] = {}

    def put(label: str, value: Any) -> None:
        R[label] = norm(value, roots)

    # ---- split_frontmatter ------------------------------------------------
    put("split[basic]", call(mod.split_frontmatter, fm("type: note\n")))
    put("split[crlf]", call(mod.split_frontmatter, fm("type: note\n", nl="\r\n", body="Line\r\n")))
    put("split[bom]", call(mod.split_frontmatter, "\ufeff" + fm("type: note\n")))
    put("split[none]", call(mod.split_frontmatter, "no frontmatter\n"))
    put("split[unclosed]", call(mod.split_frontmatter, "---\ntype: note\n"))
    put("split[spaces]", call(mod.split_frontmatter, "---   \ntype: note\n---  \nbody"))
    put("split[tabs]", call(mod.split_frontmatter, "---\t\ntype: note\n---\t\nbody"))
    put("split[empty]", call(mod.split_frontmatter, "---\n---\nbody"))
    put("split[eof]", call(mod.split_frontmatter, "---\n---"))
    put("split[dashes_in_body]", call(mod.split_frontmatter, "---\na: 1\n---\n---\nsecond"))
    put("split[fake_close]", call(mod.split_frontmatter, "---\na: 1\n----\nb"))
    put("split[cr_only]", call(mod.split_frontmatter, "---\na: 1\r\n---\r\nbody"))

    # ---- parse_frontmatter ------------------------------------------------
    simple = "\n".join(
        [
            "type: note",
            "title: Hello world",
            "empty:",
            "null1: null",
            "null2: ~",
            "bool1: true",
            "bool2: FALSE",
            "bool3: yes",
            "int1: 42",
            "int2: -17",
            "int3: 0x2A",
            "float1: 1.5",
            "float2: .5",
            "float3: 6.02e+23",
            "inf1: .inf",
            "inf2: -.INF",
            "nan1: .nan",
            "date1: 2024-01-02",
            "stamp1: 2024-01-02T03:04:05Z",
            "dq1: \"hello\\nworld\"",
            "dq2: \"hex \\x41 \\u00e9 \\U0001F600\"",
            "sq1: 'it''s fine'",
            "plain_hash: value # comment",
            "url: https://example.com/a:b?x=1#f",
            "time_like: 12:30",
            "unicode: café 日本語",
        ]
    )
    put("parse[simple_true]", call(mod.parse_frontmatter, simple, strict=True, use_pyyaml=True))
    put("parse[simple_false]", call(mod.parse_frontmatter, simple, strict=True, use_pyyaml=False))
    # Explicit key-order check.
    try:
        keys = list(mod.parse_frontmatter(simple, strict=True, use_pyyaml=False).keys())
        R["parse[keys]"] = keys
    except BaseException as exc:  # noqa: BLE001
        R["parse[keys]"] = {"error": f"{type(exc).__name__}: {exc}"}

    put("parse[quoted_keys]", call(mod.parse_frontmatter, "\"quoted key\": 1\n'single''key': 2\nplain-key: 3", strict=True, use_pyyaml=False))
    put("parse[numeric_keys]", call(mod.parse_frontmatter, "1: one\n2024-01-02: date\nnull: nil", strict=True, use_pyyaml=False))
    put("parse[dup_key]", call(mod.parse_frontmatter, "a: 1\na: 2\nb: 3", strict=True, use_pyyaml=True))
    put("parse[tags]", call(mod.parse_frontmatter, "a: !!str 123\nb: !custom 5\n", strict=True, use_pyyaml=False))
    put("parse[flow]", call(mod.parse_frontmatter, "a: [1, 2, 3]\nb: []\nc: {}\nd: {k: [x, y]}", strict=True, use_pyyaml=False))
    put("parse[multiline_flow]", call(mod.parse_frontmatter, "a: [\n  1,\n  [2, {b: c}],\n]", strict=True, use_pyyaml=False))
    put("parse[seq_map]", call(mod.parse_frontmatter, "items:\n  - id: a\n    resource: one.md\n    nested:\n      - x\n      - y\n  - id: b\n    resource: two.md\n  - - a\n    - b\n  - plain\n  - 42\n", strict=True, use_pyyaml=False))
    put("parse[seq_indent]", call(mod.parse_frontmatter, "a:\n  - x\n  - y", strict=True, use_pyyaml=False))
    put("parse[complex_key]", call(mod.parse_frontmatter, "? complex\n: value\n? a\n: 1\n", strict=True, use_pyyaml=False))
    put("parse[plain_cont]", call(mod.parse_frontmatter, "a: first line\n  second line\n  third\nb: 2", strict=True, use_pyyaml=True))
    put("parse[block_literal]", call(mod.parse_frontmatter, "a: |\n  one\n  two\n\nb: |-\n  three\nc: |+\n  four\n\n\nd: |2\n    indented\n  base\n", strict=True, use_pyyaml=False))
    put("parse[block_folded]", call(mod.parse_frontmatter, "a: >\n  one\n  two\n\n  three\nb: >-\n  a\n  b\nc: >+\n  a\n  b\n", strict=True, use_pyyaml=False))
    put("parse[block_header_comment]", call(mod.parse_frontmatter, "a: | # header comment\n  text\nb: |2-\n    x\n", strict=True, use_pyyaml=False))
    put("parse[block_seq]", call(mod.parse_frontmatter, "a:\n  - |\n    in seq\n    more\n  - >-\n    folded\n    seq\n    item\n", strict=True, use_pyyaml=False))
    put("parse[quoted_multi]", call(mod.parse_frontmatter, "a: \"one\n  two\n\n  three\"\nb: 'one\n  two''s'", strict=True, use_pyyaml=True))
    put("parse[bom_fenced]", call(mod.parse_frontmatter, "\ufeff---\na: 1\n---\nbody", strict=True, use_pyyaml=True))
    put("parse[fenced_eof]", call(mod.parse_frontmatter, "---\na: 1\n---", strict=True, use_pyyaml=True))
    put("parse[empty]", call(mod.parse_frontmatter, "", strict=True, use_pyyaml=True))
    put("parse[comments_only]", call(mod.parse_frontmatter, "# comment\n", strict=True, use_pyyaml=True))
    put("parse[doc_end]", call(mod.parse_frontmatter, "a: 1\n...\nb: 2", strict=True, use_pyyaml=True))
    put("parse[crlf]", call(mod.parse_frontmatter, "a: 1\r\nb: [x, y]\r\n", strict=True, use_pyyaml=True))
    put("parse[strict_false_error]", call(mod.parse_frontmatter, "a: [1, 2", strict=False))
    put("parse[unclosed_fence_strict]", call(mod.parse_frontmatter, "---\na: 1", strict=True))
    put("parse[unclosed_fence_soft]", call(mod.parse_frontmatter, "---\na: 1", strict=False))
    put("parse[size]", call(mod.parse_frontmatter, "a: " + "é" * 9000, strict=True))
    put("parse[size_soft]", call(mod.parse_frontmatter, "a: " + "é" * 9000, strict=False))

    # Error texts (stdlib engine).
    error_inputs = [
        ("anchor", "a: &anc 1"),
        ("alias", "a: *alias"),
        ("merge", "a:\n  <<: *base"),
        ("tab", "a: 1\n\tb: 2"),
        ("trailing_tab", "a: 1\t"),
        ("deep_indent", "a: 1\n" + " " * 129 + "b: 2"),
        ("flow_depth", "a: " + "[" * 65 + "1" + "]" * 65),
        ("mismatch_fm", "a: [1}"),
        ("reserved_at", "a: @foo"),
        ("reserved_bt", "a: `foo"),
        ("unclosed_quote", "a: \"unterminated"),
        ("unclosed_flow", "a: [1, 2"),
        ("trailing_quote", "a: \"x\" y"),
        ("empty_key", ": value"),
        ("dq_key", "\"a\"x: 1"),
        ("sq_key", "'a'x: 1"),
        ("key_bracket", "a[b: 1"),
        ("flow_missing_colon", "a: {b}"),
        ("dq_flow", "a: [\"x\" y]"),
        ("sq_flow", "a: ['x' y]"),
        ("block_indicator", "a: -"),
        ("colon_scalar", "a: b: c"),
        ("seq_bad_indent", "a:\n  - x\n    - y"),
        ("map_bad_indent", "a:\n  b: 1\n    c: 2"),
        ("seq_item_map", "- a: 1\n   b: 2"),
        ("scalar_block", "a: foo\n  bar: baz"),
        ("mapping_missing_colon", "a: 1\nfoo"),
        ("top_flow_trailing", "{a: 1}\nb: 2"),
        ("top_seq", "- a\n- b"),
        ("top_scalar", "just a scalar"),
    ]
    for label, text in error_inputs:
        put(f"err[{label}]", call(mod.parse_frontmatter, text, strict=True, use_pyyaml=False))

    # ---- parse_okf_document ------------------------------------------------
    put("doc[ok]", call(mod.parse_okf_document, fm("type: note\ntitle: Hi\n", body="# H\n\nBody\n")))
    put("doc[strict]", call(mod.parse_okf_document, fm("type: note\n"), strict=True))
    put("doc[no_fm]", call(mod.parse_okf_document, "no frontmatter\n"))
    put("doc[no_fm_strict]", call(mod.parse_okf_document, "no frontmatter\n", strict=True))
    put("doc[unclosed]", call(mod.parse_okf_document, "---\ntype: note\n"))
    put("doc[unclosed_strict]", call(mod.parse_okf_document, "---\ntype: note\n", strict=True))
    put("doc[bad_yaml]", call(mod.parse_okf_document, fm("a: &x 1\n")))
    put("doc[bad_yaml_strict]", call(mod.parse_okf_document, fm("a: &x 1\n"), strict=True))
    put("doc[bom]", call(mod.parse_okf_document, "\ufeff" + fm("type: note\n", body="Body\n")))
    put("doc[empty]", call(mod.parse_okf_document, ""))

    # ---- extract_string_list ----------------------------------------------
    extract_inputs = [
        ("flow", "aliases: [Acme, FinCorp]\n", "aliases"),
        ("flow_comma", "aliases: [\"Acme, Inc\", FinCorp]\n", "aliases"),
        ("block", "aliases:\n  - NWB\n  - Initech\n", "aliases"),
        ("bool_like", "aliases: [ON, Off, Yes, No]\n", "aliases"),
        ("ignored", "aliases: [null, ~, \"-\", None, \"[\", \"]\"]\n", "aliases"),
        ("scalar", "aliases: single\n", "aliases"),
        ("empty", "aliases: []\n", "aliases"),
        ("blank", "aliases:\n", "aliases"),
        ("dupes", "aliases: [a, b, a, c]\n", "aliases"),
        ("tags", "tags:\n  - a\n  - b\nother: c\n", "tags"),
        ("comments", "tags: [a, b # comment\n, c]\n", "tags"),
        ("multiline_flow", "tags: [\n  a,\n  b,\n]\n", "tags"),
        ("nested_flow", "tags: [[a, b], [c]]\n", "tags"),
        ("dict_values", "tags: {x: a, y: b}\n", "tags"),
        ("json_root", "{ \"aliases\": [\"a\", \"b\"] }\n", "aliases"),
        ("fenced", "---\naliases: [a, b]\n---\nbody\n", "aliases"),
        ("fenced_missing", "---\naliases: [a, b]\n---\nbody\n", "other"),
        ("indented", "  aliases: [a, b]\n", "aliases"),
        ("bad_other", "bad: [oops\naliases: [a, b]\n", "aliases"),
        ("bad_after", "aliases: [a, b]\nbad: [oops\n", "aliases"),
        ("quoted_key", "\"aliases\": [a, b]\n", "aliases"),
        ("anchor_alias", "base: &base [a, b]\naliases: *base\n", "aliases"),
        ("anchor_block", "base: &base\n  - a\n  - b\naliases: *base\n", "aliases"),
        ("merge_key", "base: &base\n  a: x\naliases:\n  <<: *base\n", "aliases"),
        ("merge_list", "a: &a [x]\nb: &b [y]\nmerged:\n  <<: [*a, *b]\naliases: [z]\n", "aliases"),
        ("missing_alias", "base: &base [a]\naliases: *missing\n", "aliases"),
        ("bad_isolated", "bad: [oops\naliases: [a, b]\n", "aliases"),
        ("hex", "aliases: [0x10, 1.0, 0o10]\n", "aliases"),
    ]
    for label, text, key in extract_inputs:
        put(f"extract[{label}]", call(mod.extract_string_list, text, key, use_pyyaml=False))
    put("extract[default_true]", call(mod.extract_string_list, "aliases: [a, b]\n", "aliases", use_pyyaml=True))

    # ---- actors -----------------------------------------------------------
    for i, val in enumerate(
        [
            "human:alice",
            "human:",
            "process:build",
            "team:core",
            "tool/v1.2",
            "package/sub/tool",
            "producer/version",
            "a/b c",
            "a:b:c",
            " a/b ",
            "",
            "   ",
            "email@example.com",
            "x:",
            None,
            5,
            True,
            ["human:x"],
            {"by": "human:x"},
        ]
    ):
        put(f"actor[{i}]", call(mod.is_valid_actor, val))

    # ---- verified list / trust tier / stale verifications ----------------
    verified_values = [
        ("null", None),
        ("bare", {"by": "human:a", "at": "2024-01-01T00:00:00Z"}),
        ("list", [{"by": "human:a", "at": "2024-01-01T00:00:00Z"}]),
        ("mixed", [{"by": "human:a"}, "not a dict", None, 5]),
        ("multi", [{"by": "human:a"}, {"by": "process:ci", "at": "2024-02-01T00:00:00Z"}]),
        ("scalar", "human:a"),
        ("empty", []),
    ]
    for label, val in verified_values:
        put(f"norm_verified[{label}]", call(mod.normalize_verified_list, val))
    trust_cases = [
        ("human", {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": {"by": "human:a", "at": "2024-03-01T00:00:00Z"}}),
        ("machine", {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "process:y", "at": "2024-03-01T00:00:00Z"}]}),
        ("stale_human", {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "2024-01-01T00:00:00Z"}]}),
        ("mixed", {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "2024-03-01T00:00:00Z"}, {"by": "process:y", "at": "2024-01-01T00:00:00Z"}]}),
        ("no_generated", {"verified": {"by": "human:a", "at": "2024-01-01T00:00:00Z"}}),
        ("human_empty", {"verified": {"by": "human:", "at": "2024-01-01T00:00:00Z"}}),
        ("none", {}),
    ]
    for label, frontmatter in trust_cases:
        put(f"tier[{label}]", call(mod.derive_trust_tier, frontmatter))
        put(f"stale_ver[{label}]", call(mod.has_stale_verifications, frontmatter))

    # ---- parse_iso_datetime ----------------------------------------------
    iso_values = [
        ("date", "2024-01-02"),
        ("stamp_z", "2024-01-02T03:04:05Z"),
        ("stamp_offset", "2024-01-02T03:04:05+05:30"),
        ("stamp_neg", "2024-01-02T03:04:05-08:00"),
        ("stamp_frac", "2024-01-02T03:04:05.1234567Z"),
        ("stamp_naive", "2024-01-02T03:04:05"),
        ("stamp_basic", "20240102T030405"),
        ("stamp_space", "2024-01-02 03:04:05"),
        ("stamp_arbitrary_sep", "2024-01-02X03:04:05"),
        ("stamp_basic_offset", "2024-01-02T03:04:05+0500"),
        ("stamp_tz_seconds", "2024-01-02T03:04:05+05:30:15"),
        ("invalid_date", "2024-02-30T00:00:00Z"),
        ("invalid_time", "2024-01-02T24:00:00Z"),
        ("invalid_offset", "2024-01-02T03:04:05+24:00"),
        ("zero_year", "0000-01-01T00:00:00Z"),
        ("underflow", "0001-01-01T00:00:00+01:00"),
        ("overflow", "9999-12-31T23:59:59-01:00"),
        ("control", "2024-01-02\x00T03:04:05Z"),
        ("not_date", "not a date"),
        ("empty", ""),
        ("none", None),
        ("int", 5),
        ("bool", True),
        ("dict", ["2024-01-02"]),
    ]
    for label, val in iso_values:
        put(f"iso[{label}]", call(mod.parse_iso_datetime, val))
        put(f"iso[{label}:offset]", call(mod.parse_iso_datetime, val, require_offset=True))
    aware = dt.datetime(2024, 1, 2, 3, 4, 5, 123456, tzinfo=dt.timezone.utc)
    plus = dt.datetime(2024, 1, 2, 3, 4, 5, tzinfo=dt.timezone(dt.timedelta(hours=5, minutes=30)))
    naive = dt.datetime(2024, 1, 2, 3, 4, 5)
    date_obj = dt.date(2024, 1, 2)
    put("iso[datetime_utc]", call(mod.parse_iso_datetime, aware))
    put("iso[datetime_utc:req]", call(mod.parse_iso_datetime, aware, require_offset=True))
    put("iso[datetime_plus]", call(mod.parse_iso_datetime, plus))
    put("iso[datetime_plus:req]", call(mod.parse_iso_datetime, plus, require_offset=True))
    put("iso[datetime_naive]", call(mod.parse_iso_datetime, naive))
    put("iso[datetime_naive:req]", call(mod.parse_iso_datetime, naive, require_offset=True))
    put("iso[date_obj]", call(mod.parse_iso_datetime, date_obj))
    put("iso[date_obj:req]", call(mod.parse_iso_datetime, date_obj, require_offset=True))

    # ---- is_stale with real datetimes ------------------------------------
    stale_fm = {"stale_after": "2024-01-01T00:00:00Z"}
    nows = {
        "utc_after": dt.datetime(2024, 1, 2, tzinfo=dt.timezone.utc),
        "utc_before": dt.datetime(2023, 12, 31, tzinfo=dt.timezone.utc),
        "utc_equal": dt.datetime(2024, 1, 1, tzinfo=dt.timezone.utc),
        "offset_after": dt.datetime(2024, 1, 1, 6, 0, 0, tzinfo=dt.timezone(dt.timedelta(hours=5))),
        "offset_before": dt.datetime(2023, 12, 31, 18, 0, 0, tzinfo=dt.timezone(dt.timedelta(hours=-5))),
        "naive": dt.datetime(2024, 1, 2),
        "date": dt.date(2024, 1, 2),
    }
    for label, now in nows.items():
        put(f"is_stale[{label}]", call(mod.is_stale, stale_fm, now))
    put("is_stale[date_only]", call(mod.is_stale, {"stale_after": "2024-01-01"}, dt.datetime(2024, 1, 2, tzinfo=dt.timezone.utc)))
    put("is_stale[bad_stale]", call(mod.is_stale, {"stale_after": "bad"}, "wrong"))
    put("is_stale[empty]", call(mod.is_stale, {"stale_after": ""}, "wrong"))
    put("is_stale[missing]", call(mod.is_stale, {}, "wrong"))
    put("is_stale[now_str]", call(mod.is_stale, stale_fm, "2024-01-02T00:00:00Z"))
    put("is_stale[now_dict]", call(mod.is_stale, stale_fm, {"$repr": "datetime"}))
    put("is_stale[now_none_bad_stale]", call(mod.is_stale, {"stale_after": "bad"}))
    put("is_stale[not_map]", call(mod.is_stale, "not a map", dt.datetime(2024, 1, 2, tzinfo=dt.timezone.utc)))

    # ---- is_current_status ------------------------------------------------
    for i, value in enumerate(
        [
            {"status": "stable"},
            {"status": "draft"},
            {"status": "deprecated"},
            {"status": "unknown"},
            {"status": ""},
            {"status": "  stable  "},
            {"status": None},
            {"status": 5},
            {},
            "not a mapping",
        ]
    ):
        put(f"current[{i}]", call(mod.is_current_status, value))

    # ---- resolve_okf_path with real Path objects --------------------------
    resolve_cases = [
        ("rel_fallback", bundle, note_a, "notes/a.md", True, None),
        ("rooted_found", bundle, note_a, "/notes/a.md", True, None),
        ("shared_fallback", bundle, note_a, "shared/s.md", True, None),
        ("missing", bundle, note_a, "/missing.md", True, None),
        ("missing_rel", bundle, note_a, "notes/missing.md", True, None),
        ("escape", bundle, note_a, "../outside.md", True, None),
        ("url", bundle, note_a, "https://example.com/x.md", True, None),
        ("protocol_rel", bundle, note_a, "//example.com/x", True, None),
        ("empty", bundle, note_a, "", True, None),
        ("fragment", bundle, note_a, "notes/a.md#frag", True, None),
        ("query", bundle, note_a, "notes/a.md?x=1", True, None),
        ("pct", bundle, note_a, "notes%2Fa.md", True, None),
        ("found_from_index", bundle, index, "notes/a.md", True, None),
        ("fallback_v02", bundle, note_a, "s.md", True, "0.2"),
        ("missing_v03", bundle, note_a, "s.md", True, "0.3"),
        ("field_false", bundle, note_a, "s.md", False, None),
        ("v02_prefix", bundle, index, "notes/a.md", True, "0.2"),
        ("sub_fallback", bundle, sub_x, "notes/a.md", True, None),
        ("space_found", bundle, index, "hello%20world.md", True, None),
        ("symlink_source", bundle, link, "notes/a.md", True, None),
        ("bundle_root", bundle, index, "/", True, None),
        ("hashes_only", bundle, note_a, "#frag", True, None),
        ("query_only", bundle, note_a, "?x=1", True, None),
        ("trailing_slash", bundle, index, "/notes/a.md/", True, None),
        ("string_path", str(bundle), str(index), "notes/a.md", True, None),
        ("string_root_ext", str(bundle), str(index), "", True, None),
        ("none_path", None, note_a, "notes/a.md", True, None),
    ]
    for label, b, s, target, field, version in resolve_cases:
        if version is None:
            put(f"resolve[{label}]", call(mod.resolve_okf_path, b, s, target, field=field))
        else:
            put(f"resolve[{label}]", call(mod.resolve_okf_path, b, s, target, field=field, okf_version=version))

    # ---- canonical_content_hash ------------------------------------------
    hash_inputs = [
        ("std", fm("type: note\nupdated: 2024-01-01\n")),
        ("updated_ignored", fm("type: note\nupdated: 2024-02-01\n")),
        ("generated_at_ignored", fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-02-01T00:00:00Z\n")),
        ("sorted", fm("z: 1\na: 2\nm: [b, a]\n")),
        ("crlf", fm("a: 1\n", body="Body\r\nline\r\n", nl="\r\n")),
        ("unicode", fm("a: \"café\"\n", body="unïcode\n")),
        ("floats", fm("a: [1.0, -0.0, .inf, -.inf, .nan]\n", body="x\n")),
        ("invalid_yaml", fm("a: b: c\n", body="x\n")),
        ("no_fm", "no frontmatter\n---\nbody\n"),
        ("bom", "\ufeff" + fm("type: note\n")),
        ("unclosed", "---\na: 1\n"),
        ("empty", ""),
    ]
    for label, content in hash_inputs:
        put(f"hash[{label}]", call(mod.canonical_content_hash, content))
        put(f"hash[{label}:stdlib]", call(mod.canonical_content_hash, content, use_pyyaml=False))

    # ---- validate_okf_concept with real Paths / datetimes -----------------
    validate_docs = [
        ("minimal", fm("type: note\n")),
        ("resource_found", fm("type: note\nresource: /notes/a.md\n")),
        ("resource_fallback", fm("type: note\nresource: notes/a.md\n")),
        ("resource_missing", fm("type: note\nresource: notes/missing.md\n")),
        ("resource_url", fm("type: note\nresource: https://example.com/x\n")),
        ("resource_wikilink", fm("type: note\nresource: \"[[notes/a]]\"\n")),
        ("resource_space", fm("type: note\nresource: \"notes/a b.md\"\n")),
        ("tags_comma", fm("type: note\ntags: a, b\n")),
        ("tags_scalar", fm("type: note\ntags: single\n")),
        ("tags_empty", fm("type: note\ntags: \"\"\n")),
        ("tags_number", fm("type: note\ntags: 5\n")),
        ("missing_type", fm("title: none\n")),
        ("status_bogus", fm("type: note\nstatus: bogus\n")),
        ("superseded_warning", fm("type: note\nsuperseded_by: notes/new.md\n")),
        ("superseded_deprecated", fm("type: note\nstatus: deprecated\nsuperseded_by: notes/new.md\n")),
        ("usage_window_bad", fm("type: note\nusage_window: bad\n")),
        ("sources_legacy", fm("type: note\nsources:\n  - notes/a.md\n")),
        ("sources_dup", fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n  - id: a\n    resource: notes/b.md\n")),
        ("sources_author_bad", fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    author: bad actor\n")),
        ("sources_lm_bad", fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    last_modified: bad\n")),
        ("sources_window_bad", fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    usage_window: bad\n")),
        ("sources_count", fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    usage_count: 3\n")),
        ("generated_bad", fm("type: note\ngenerated:\n  by: bad actor\n  at: bad\n")),
        ("verified_bad", fm("type: note\nverified:\n  by: human:\n  at: bad\n")),
        ("verified_missing", fm("type: note\nverified:\n  - by: human:a\n")),
        ("footnote_unresolved", fm("type: note\n", body="Text [^missing].\n")),
        ("footnote_resolved", fm("type: note\nsources:\n  - id: src1\n    resource: /notes/a.md\n", body="Text [^src1].\n")),
        ("computation_ok", fm("type: Attested Computation\nruntime: python\n", body="# Computation\n\n```python\n1+1\n```\n")),
        ("computation_missing_runtime", fm("type: Attested Computation\n")),
        ("computation_no_body", fm("type: Attested Computation\nruntime: python\n")),
        ("computation_path", fm("type: Attested Computation\nruntime: python\ncomputation: calc.py\n", body="# Computation\n\n```\na\n```\n")),
        ("computation_params", fm("type: Attested Computation\nruntime: python\nparameters:\n  - name: x\n", body="# Computation\n\n```\na\n```\n")),
        ("computation_executor", fm("type: Attested Computation\nruntime: python\nexecutor:\n  resource: /notes/a.md\n  receipt: [a]\n", body="# Computation\n\n```\na\n```\n")),
        ("computation_attester", fm("type: Attested Computation\nruntime: python\nattester:\n  resource: /notes/a.md\n", body="# Computation\n\n```\na\n```\n")),
    ]
    for label, doc in validate_docs:
        put(
            f"validate[{label}]",
            call(
                mod.validate_okf_concept,
                doc,
                bundle_root=bundle,
                file_path=note_a,
                okf_version="0.3",
            ),
        )
    stale_doc = fm("type: note\nstale_after: 2024-01-01T00:00:00Z\n")
    put("validate[stale_now]", call(mod.validate_okf_concept, stale_doc, now=dt.datetime(2024, 2, 1, tzinfo=dt.timezone.utc), bundle_root=bundle, file_path=note_a))
    put("validate[fresh_now]", call(mod.validate_okf_concept, stale_doc, now=dt.datetime(2023, 1, 1, tzinfo=dt.timezone.utc), bundle_root=bundle, file_path=note_a))
    put("validate[now_naive]", call(mod.validate_okf_concept, stale_doc, now=dt.datetime(2024, 2, 1), bundle_root=bundle, file_path=note_a))
    put("validate[now_wrong]", call(mod.validate_okf_concept, stale_doc, now="2024-02-01T00:00:00Z", bundle_root=bundle, file_path=note_a))
    put("validate[reserved]", call(mod.validate_okf_concept, fm("type: reserved\n"), is_reserved=True, bundle_root=bundle, file_path=note_a))
    put("validate[string_paths]", call(mod.validate_okf_concept, fm("type: note\nresource: notes/a.md\n"), bundle_root=str(bundle), file_path=str(note_a)))
    put("validate[missing_block_strict]", call(mod.validate_okf_concept, "no frontmatter\n", is_reserved=False, now=None, bundle_root=bundle, file_path=note_a, okf_version="0.2"))

    # ---- migrate_legacy_sources_in_frontmatter ----------------------------
    migrate_docs = [
        ("basic", fm("type: note\nsources:\n  - notes/a.md\n  - notes/b.md\n")),
        ("crlf", fm("type: note\nsources:\n  - notes/a.md\n", nl="\r\n", body="Body\r\n")),
        ("dup", fm("type: note\nsources:\n  - notes/a.md\n  - notes/a.md\n")),
        ("mixed", fm("type: note\nsources:\n  - id: custom\n    resource: notes/a.md\n  - notes/a.md\n")),
        ("url", fm("type: note\nsources:\n  - \"https://example.com/a/b.md?x=1#f\"\n")),
        ("wikilink", fm("type: note\nsources:\n  - \"[[Notes/A|Remark]]\"\n")),
        ("reserved", fm("type: note\nsources:\n  - \"null.md\"\n  - \"2024 report.pdf\"\n")),
        ("empty_strings", fm("type: note\nsources:\n  - \"\"\n  - \"  \"\n")),
        ("invalid_yaml", fm("type: note\nsources:\n  - notes/a.md\na: &x 1\n")),
        ("bom", "\ufeff" + fm("type: note\nsources:\n  - notes/a.md\n")),
        ("body_dashes", fm("type: note\nsources:\n  - notes/a.md\n", body="Body\n---\nmore\n")),
    ]
    for label, doc in migrate_docs:
        put(f"migrate[{label}]", call(mod.migrate_legacy_sources_in_frontmatter, doc))
        put(f"migrate[{label}:stdlib]", call(mod.migrate_legacy_sources_in_frontmatter, doc, use_pyyaml=False))

    # ---- stamp_human_verification ----------------------------------------
    at = "2024-01-02T03:04:05Z"
    stamp_docs = [
        ("basic", fm("type: note\n")),
        ("existing", fm("type: note\nverified:\n  - by: process:ci\n    at: 2024-01-01T00:00:00Z\n")),
        ("update", fm("type: note\nverified:\n  - by: human:alice\n    at: 2024-01-01T00:00:00Z\n    note: keep\n")),
        ("crlf", fm("type: note\n", nl="\r\n", body="Body\r\n")),
        ("bom", "\ufeff" + fm("type: note\n")),
        ("body_dashes", fm("type: note\n", body="Body\n---\nmore\n")),
        ("invalid_yaml", fm("type: note\na: &x 1\n")),
        ("no_frontmatter", "no frontmatter\n"),
    ]
    for label, doc in stamp_docs:
        put(f"stamp[{label}]", call(mod.stamp_human_verification, doc, "alice", at))
    put("stamp[human_prefix]", call(mod.stamp_human_verification, fm("type: note\n"), "human:bob", at))
    put("stamp[spaces]", call(mod.stamp_human_verification, fm("type: note\n"), "  carol  ", at))
    put("stamp[date_only]", call(mod.stamp_human_verification, fm("type: note\n"), "alice", "2024-01-02"))
    put("stamp[offset]", call(mod.stamp_human_verification, fm("type: note\n"), "alice", "2024-01-02T03:04:05+05:30"))
    put("stamp[spaces_at]", call(mod.stamp_human_verification, fm("type: note\n"), "alice", " 2024-01-02T03:04:05Z "))
    put("stamp[bad_at]", call(mod.stamp_human_verification, fm("type: note\n"), "alice", "bad"))
    put("stamp[empty_at]", call(mod.stamp_human_verification, fm("type: note\n"), "alice", ""))
    put("stamp[control_at]", call(mod.stamp_human_verification, fm("type: note\n"), "alice", "2024-01-02T03:04:05Z\x00"))
    put("stamp[empty_actor]", call(mod.stamp_human_verification, fm("type: note\n"), "", None))
    put("stamp[human_empty]", call(mod.stamp_human_verification, fm("type: note\n"), "human:   ", None))
    put("stamp[bad_namespace]", call(mod.stamp_human_verification, fm("type: note\n"), "org:bob", None))
    put("stamp[bad_id]", call(mod.stamp_human_verification, fm("type: note\n"), "human:bad/id", None))
    put("stamp[control_actor]", call(mod.stamp_human_verification, fm("type: note\n"), "bad\nactor", None))
    put("stamp[actor_spaces]", call(mod.stamp_human_verification, fm("type: note\n"), " human:alice", at))
    return R


def python_side() -> dict[str, Any]:
    sys.path.insert(0, str(REPO / "scripts"))
    import okf  # noqa: E402

    return run_side(okf)


def rust_side() -> dict[str, Any]:
    sys.path.insert(0, str(RUST_PKG))
    import okf_rs  # noqa: E402

    return run_side(okf_rs)


def main() -> int:
    global REPO, RUST_PKG
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--side", choices=["python", "rust"], help="run one side and print JSON")
    parser.add_argument("--repo", default=str(REPO), help="checkout root")
    parser.add_argument("--work", default=None, help="directory for the throwaway trees")
    opts = parser.parse_args()

    REPO = Path(os.path.abspath(opts.repo))
    RUST_PKG = REPO / "rust" / "okf-rs" / "python"

    if opts.side:
        json.dump(
            python_side() if opts.side == "python" else rust_side(),
            sys.stdout,
            ensure_ascii=True,
            sort_keys=True,
        )
        return 0

    work = Path(opts.work or Path(REPO).parent / "okf-verify")
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    results: dict[str, dict[str, Any]] = {}
    for side in ("python", "rust"):
        base = work / f"tree_{side}"
        base.mkdir()
        root = base / "fixture"
        root.mkdir()
        build_fixture(root)
        home = base / "home"
        home.mkdir()
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "TMPDIR": os.environ.get("TMPDIR", str(work)),
            "OKF_FIXTURE": str(root),
            "PYTHONHASHSEED": "0",
            "PYTHONDONTWRITEBYTECODE": "1",
        }
        out = subprocess.run(
            [sys.executable, __file__, "--side", side, "--repo", str(REPO)],
            env=env,
            cwd=str(base),
            capture_output=True,
            text=True,
            check=False,
        )
        if out.returncode != 0:
            print(f"{side} side failed:\n{out.stderr}", file=sys.stderr)
            return 2
        results[side] = json.loads(out.stdout)

    known: dict[str, tuple[Any, Any]] = {}
    keys = sorted(set(results["python"]) | set(results["rust"]))
    failed: list[str] = []
    for key in keys:
        want = results["python"].get(key)
        have = results["rust"].get(key)
        if want != have and known.get(key) != (want, have):
            failed.append(key)
    for key in keys:
        status = "FAIL" if key in failed else ("KNOWN" if key in known else "PASS")
        if key in failed or key in known:
            print(f"{status}  {key}")
        if key in failed:
            print(f"      python: {json.dumps(results['python'].get(key), ensure_ascii=True)}")
            print(f"      rust:   {json.dumps(results['rust'].get(key), ensure_ascii=True)}")
    agreed = len(keys) - len(failed) - sum(1 for key in known if key in keys)
    check("all", agreed == len(keys) - len(known), f"{len(failed)} failed")
    print(f"\n{agreed}/{len(keys)} checks agree; {len(known)} documented difference(s); {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
