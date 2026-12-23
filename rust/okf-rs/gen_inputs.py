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

"""Curated deterministic inputs for `rust-anything record` on okf-rs.

    . rust/okf-rs/record-env.sh
    python3 rust/okf-rs/gen_inputs.py > rust/okf-rs/inputs.jsonl
    rust-anything record rust/okf-rs --count 0 --inputs rust/okf-rs/inputs.jsonl

The fixture bundle used by `resolve_okf_path` lives under the synthetic HOME
and is rebuilt by `record-env.sh`. `Path` arguments cross the JSON bridge as
plain strings in `parse_okf_document` / `resolve_okf_path` cases, so those cases
record the real `AttributeError` or external/missing contracts; value-level Path
parity lives in `kc_verify_okf.py`. `datetime` `now` arguments also cannot cross
the JSON bridge, so `is_stale` corpus cases cover missing, malformed and
wrong-type `now` contracts and value-level date comparisons live in
`kc_verify_okf.py`. Deterministic: no randomness and no wall-clock dependence
(every successful `stamp_human_verification` case passes `at_iso`).
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

OUT: list[dict[str, object]] = []

REPO = Path(__file__).resolve().parents[2]
PARENT = REPO.parent


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def fm(yaml_text: str, nl: str = "\n", body: str = "Body\n") -> str:
    return f"---{nl}{yaml_text}{nl}---{nl}{body}"


def split_cases() -> None:
    add("split_frontmatter", fm("type: note\ntitle: Hello"))
    add("split_frontmatter", fm("type: note", nl="\r\n", body="Line\r\n"))
    add("split_frontmatter", "\ufeff" + fm("type: note"))
    add("split_frontmatter", "no frontmatter\n---\na: 1\n---\n")
    add("split_frontmatter", "---\ntype: note")
    add("split_frontmatter", "---   \ntype: note\n---  \nbody")
    add("split_frontmatter", "---\t\ntype: note\n---\t\nbody")
    add("split_frontmatter", "---\n---\nbody")
    add("split_frontmatter", "---\n---")
    add("split_frontmatter", "---\n")
    add("split_frontmatter", "---\r\n\r\ntype: note\r\n---\r\nbody")
    add("split_frontmatter", "---\na: 1\n---\n---\nsecond")
    add("split_frontmatter", "---\na: 1\n----\nb")
    add("split_frontmatter", "---\na: 1\n--- \nbody---more")
    add("split_frontmatter", "---\na: 1\n---x\nbody")
    add("split_frontmatter", "---\na: 1\r\n---\r\nbody")
    add("split_frontmatter", "---\n\n---\n")
    add("split_frontmatter", "")
    add("split_frontmatter")
    add("split_frontmatter", "a", "b")
    add("split_frontmatter", 5)


def parse_scalar_cases() -> None:
    base = [
        "type: note",
        "title: Hello world",
        "empty:",
        "null1: null",
        "null2: ~",
        "null3: Null",
        "null4: NULL",
        "null5: None",
        "bool1: true",
        "bool2: True",
        "bool3: TRUE",
        "bool4: false",
        "bool5: False",
        "bool6: FALSE",
        "bool7: yes",
        "bool8: ON",
        "int1: 0",
        "int2: 42",
        "int3: -17",
        "int4: +9",
        "int5: 0x2A",
        "int6: -0XfF",
        "float1: 1.5",
        "float2: -0.25",
        "float3: .5",
        "float4: 1.",
        "float5: 1.0e+3",
        "float6: -2.5E-2",
        "float7: 6.02e+23",
        "inf1: .inf",
        "inf2: +.inf",
        "inf3: -.INF",
        "nan1: .nan",
        "date1: 2024-01-02",
        "stamp1: 2024-01-02T03:04:05Z",
        "dq1: \"hello\\nworld\"",
        "dq2: \"quote: \\\" and slash\\\\\"",
        "dq3: \"hex \\x41 \\u00e9 \\U0001F600\"",
        "dq4: \"bad \\xZZ\"",
        "dq5: \"tab\\tcr\\rnull\\0\"",
        "dq6: \"unknown \\q escape\"",
        "sq1: 'it''s fine'",
        "sq2: 'single: colon, hash # not comment'",
        "qs: \"a # b\" # real comment",
        "plain_hash: value # comment",
        "plain_hash2: value#notcomment",
        "url: https://example.com/a:b?x=1#f",
        "time_like: 12:30",
        "dash_mid: Trends of the '90s",
        "star_mid: Fast, *really* fast",
        "colon_mid: a:b",
        "unicode: café 日本語",
        "tab_val: hello\tworld",
    ]
    for use_pyyaml in (True, False):
        add(
            "parse_frontmatter",
            "\n".join(base),
            strict=True,
            use_pyyaml=use_pyyaml,
        )
        add(
            "parse_frontmatter",
            "\n".join(base),
            strict=False,
            use_pyyaml=use_pyyaml,
        )

    # Quoted keys and bare keys.
    add("parse_frontmatter", "\"quoted key\": 1\n'single''key': 2\nplain-key: 3", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "1: one\n2024-01-02: date\nnull: nil", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: 1\na: 2\nb: 3", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a:\n", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: !!str 123", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: !!str", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: !custom 123", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: !custom", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: !!str \"123\"", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "  a: 1\n  b: 2", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "  a: 1", strict=False, use_pyyaml=False)
    add("parse_frontmatter", "   # comment\n\n  a: 1\n", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "{ \"a\": 1, b: [2, 3] }", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "{a: 1, a: 2}", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "{\n  a: 1,\n  b: [2, 3]\n}", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "{a: 1}\nb: 2", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "{a: 1}\n...\nb: 2", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: 1\n...\nb: 2", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: 1\n...\n", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: 1\n...#comment\nb: 2", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: [1, 2, 3]", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: []\nb: {}", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: [\n  1,\n  2,\n]", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: [1, [2, [3, {b: c}]]]", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: [\"x, y\", 'z, w', plain]", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: {k: [x, y], n: {d: e}}", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: {k: \"x # y\"} # trailing", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: [1, 2 # comment\n]", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: [\n  1, # comment\n  2\n]", strict=True, use_pyyaml=False)

    # Block scalars.
    block_yaml = "\n".join(
        [
            "lit: |",
            "  line one",
            "  line two",
            "",
            "lit_strip: |-",
            "  no newline",
            "lit_keep: |+",
            "  keep",
            "",
            "",
            "explicit: |2",
            "    indented",
            "  base",
            "folded: >",
            "  one",
            "  two",
            "",
            "  three",
            "folded_strip: >-",
            "  a",
            "  b",
            "folded_keep: >+",
            "  a",
            "  b",
            "",
            "hdr_comment: | # header comment",
            "  text",
            "hdr_digit_strip: |2-",
            "    x",
            "empty_lit: |",
            "next: 1",
            "seq_lit:",
            "  - |",
            "    in seq",
            "    more",
            "  - >-",
            "    folded",
            "    seq",
            "    item",
        ]
    )
    add("parse_frontmatter", block_yaml, strict=True, use_pyyaml=True)
    add("parse_frontmatter", block_yaml, strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: |\n  a\tb\n", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: |\n\n\n", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: >\n  one\n    indented\n  two\n", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: |\n\tbad\n", strict=True, use_pyyaml=True)

    # Multi-line quoted scalars.
    add("parse_frontmatter", "a: \"one\n  two\n\n  three\"", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: 'one\n  two\n\n  three'", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: \"one\\\n  two\"\n", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: \"one\n  two\"\nb: 2", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: \"one\n\n  two\"\n", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: 'it''s\n  still'", strict=True, use_pyyaml=False)

    # Nested block lists and mappings inside sequences.
    seq_yaml = "\n".join(
        [
            "items:",
            "  - id: a",
            "    resource: one.md",
            "    nested:",
            "      - x",
            "      - y",
            "  - id: b",
            "    resource: two.md",
            "  -",
            "    id: c",
            "    resource: three.md",
            "  - - a",
            "    - b",
            "  - plain scalar",
            "  - 42",
        ]
    )
    add("parse_frontmatter", seq_yaml, strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a:\n  - x\n  - y", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a:\n- x\n- y", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a:\n  -\n  - x", strict=True, use_pyyaml=False)

    # Plain scalar continuation lines and indented blocks.
    add("parse_frontmatter", "a: first line\n  second line\n  third", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: first\n\n  second", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a: first\n  - seq", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a: first\n  b: c", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "a:\n  b: 1\n  c: 2\nd: 3", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "a:\n  b: 1\n    c: 2", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "? complex\n: value\n", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "? complex\nnext: 1\n", strict=True, use_pyyaml=False)
    add("parse_frontmatter", "? a\n: 1\n? b\n: 2\n", strict=True, use_pyyaml=False)

    # Empty/comments.
    add("parse_frontmatter", "", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "   \n\n", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "# only a comment\n", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "---\na: 1\n---\nbody", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "---\na: 1\n---", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "\ufeff---\na: 1\n---\nbody", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "---\na: 1", strict=True, use_pyyaml=True)
    add("parse_frontmatter", "---\na: 1", strict=False, use_pyyaml=True)
    add("parse_frontmatter", "---\n\n---\nbody", strict=True, use_pyyaml=True)


def parse_error_cases() -> None:
    # Forbidden constructs (pre-scanner messages, same under PyYAML).
    add("parse_frontmatter", "a: &anc 1", strict=True)
    add("parse_frontmatter", "a: &anc 1", strict=False)
    add("parse_frontmatter", "a: *alias", strict=True)
    add("parse_frontmatter", "a: *alias", strict=False)
    add("parse_frontmatter", "a:\n  <<: *base", strict=True)
    add("parse_frontmatter", "<<: {a: 1}", strict=True)
    add("parse_frontmatter", "a: [1, &x 2]", strict=True)
    add("parse_frontmatter", "a: [1, *x]", strict=True)
    add("parse_frontmatter", "a: 1\n\tb: 2", strict=True)
    add("parse_frontmatter", "a: 1\n\tb: 2", strict=False)
    add("parse_frontmatter", "a: 1\n" + " " * 129 + "b: 2", strict=True)
    add("parse_frontmatter", "a: 1\t", strict=True)
    add("parse_frontmatter", "a: " + "[" * 65 + "1" + "]" * 65, strict=True)
    add("parse_frontmatter", "a: [1}", strict=True)
    add("parse_frontmatter", "a: @foo", strict=True)
    add("parse_frontmatter", "a: `foo", strict=True)
    add("parse_frontmatter", "a: \"unterminated", strict=True)
    add("parse_frontmatter", "a: 'unterminated", strict=True)
    add("parse_frontmatter", "a: [1, 2", strict=True)
    add("parse_frontmatter", "a: {b: 1", strict=True)
    add("parse_frontmatter", "a: \"x\" y", strict=True)
    add("parse_frontmatter", "a: 'x' y", strict=True)
    add("parse_frontmatter", "a: \"x\" : 1", strict=True)
    add("parse_frontmatter", "a: [1, 2}", strict=True)
    add("parse_frontmatter", "a: {b: 1]", strict=True)
    add("parse_frontmatter", "a:\n  b: [1, 2\n]", strict=True)

    # Parser errors (use the stdlib engine explicitly where PyYAML differs).
    err_yaml = [
        ": value",
        "\"a\"x: 1",
        "'a'x: 1",
        "a[b: 1",
        "a: {x}",
        "a: [\"x\" y]",
        "a: ['x' y]",
        "a: -",
        "a: ? x",
        "a: b: c",
        "a:\n  - x\n    - y",
        "a:\n  b: 1\n    c: 2",
        "a: 1\n- b",
        "a: 1\nfoo",
        "a: foo\n  bar: baz",
        "- a: 1\n   b: 2",
        "a: 1\n  b: 2",
        "a:\n - x\n  - y",
        "a: {b}",
        "a: {b, c: 1}",
        "a: [1, 2]]",
        "a: {{}}",
    ]
    for text in err_yaml:
        add("parse_frontmatter", text, strict=True, use_pyyaml=False)
        add("parse_frontmatter", text, strict=False, use_pyyaml=False)
    # Default use_pyyaml path for errors where PyYAML also rejects or falls through.
    for text in [": value", "a: b: c", "a: -", "a: {b: 1]"]:
        add("parse_frontmatter", text, strict=True)

    # Top-level non-mapping (stdlib explicit; PyYAML reports different text).
    for text in ["- a\n- b", "[a, b]", "just a scalar", "42", "true", "null"]:
        add("parse_frontmatter", text, strict=True, use_pyyaml=False)
        add("parse_frontmatter", text, strict=False, use_pyyaml=False)

    # Size limit (pre-scan before any YAML read).
    big = "a: " + "x" * (17 * 1024)
    add("parse_frontmatter", big, strict=True)
    add("parse_frontmatter", big, strict=False)
    boundary = "a: " + "x" * (16 * 1024 - 3)
    add("parse_frontmatter", boundary, strict=True)
    # UTF-8 byte count: 3-byte chars over the 16 KiB byte cap.
    multibyte = "a: " + "é" * 9000
    add("parse_frontmatter", multibyte, strict=True)
    add("parse_frontmatter", multibyte, strict=False)

    # Unclosed fences and wrong types.
    add("parse_frontmatter", "---\na: 1", strict=True)
    add("parse_frontmatter", "---\na: 1", strict=False)
    add("parse_frontmatter", "---", strict=True)
    add("parse_frontmatter", "---", strict=False)
    add("parse_frontmatter", 5, strict=True)
    add("parse_frontmatter")
    add("parse_frontmatter", "a: 1", "b")


def document_cases() -> None:
    good = fm("type: note\ntitle: Hi\n", body="# Heading\n\nBody text.\n")
    add("parse_okf_document", good)
    add("parse_okf_document", good, strict=True)
    add("parse_okf_document", good, use_pyyaml=False)
    add("parse_okf_document", "\ufeff" + good)
    add("parse_okf_document", "no frontmatter\n")
    add("parse_okf_document", "no frontmatter\n", strict=True)
    add("parse_okf_document", "---\ntype: note\n")
    add("parse_okf_document", "---\ntype: note\n", strict=True)
    add("parse_okf_document", fm("a: &anon 1\n"))
    add("parse_okf_document", fm("a: &anon 1\n"), strict=True)
    add("parse_okf_document", fm("a: [1, 2\n"))
    add("parse_okf_document", fm("a: [1, 2\n"), strict=True)
    add("parse_okf_document", fm("a: b: c\n"), strict=False)
    add("parse_okf_document", fm("a: b: c\n"), strict=True)
    add("parse_okf_document", fm("type: note\n"), strict=False, use_pyyaml=False)
    add("parse_okf_document", "")
    add("parse_okf_document", "", strict=True)
    add("parse_okf_document")
    add("parse_okf_document", "a", "b")


def extract_cases() -> None:
    samples = [
        ("aliases: [Acme, FinCorp]\n", "aliases"),
        ("aliases: [\"Acme, Inc\", FinCorp]\n", "aliases"),
        ("aliases:\n  - NWB\n  - Initech\n", "aliases"),
        ("aliases: |\n  not a list\n", "aliases"),
        ("aliases: [ON, Off, Yes, No]\n", "aliases"),
        ("aliases: [null, ~, \"-\", None, \"[\", \"]\"]\n", "aliases"),
        ("aliases: single\n", "aliases"),
        ("aliases: []\n", "aliases"),
        ("aliases:\n", "aliases"),
        ("aliases: [\"\", \" \", x]\n", "aliases"),
        ("aliases: [true, false, 1, 1.0]\n", "aliases"),
        ("aliases: [a, b, a, c]\n", "aliases"),
        ("tags:\n  - a\n  - b\nother: c\n", "tags"),
        ("other: [x]\ntags: [a, b]\n", "tags"),
        ("tags: [a, b # comment\n, c]\n", "tags"),
        ("tags: [\n  a,\n  b,\n]\n", "tags"),
        ("tags: {x: a, y: b}\n", "tags"),
        ("tags: [[a, b], [c]]\n", "tags"),
        ("tags: [{x: a}, b]\n", "tags"),
        ("{ \"aliases\": [\"a\", \"b\"] }\n", "aliases"),
        ("{\n  \"aliases\": [\"a\", \"b\"]\n}\n", "aliases"),
        ("---\naliases: [a, b]\n---\nbody\n", "aliases"),
        ("---\naliases: [a, b]\n---\nbody\n", "other"),
        ("  aliases: [a, b]\n", "aliases"),
        ("# comment\naliases: [a, b]\n", "aliases"),
        ("bad: [oops\naliases: [a, b]\n", "aliases"),
        ("bad: &x [oops\naliases: [a, b]\n", "aliases"),
        ("aliases: [a, b]\nbad: [oops\n", "aliases"),
        ("\\aliases: [a, b]\n", "aliases"),
        ("\"aliases\": [a, b]\n", "aliases"),
        ("'aliases': [a, b]\n", "aliases"),
        ("aliases: [\n  a,\n  [b, c],\n  d\n]\n", "aliases"),
        ("aliases: [\n  a, # one\n  b\n]\n", "aliases"),
    ]
    for text, key in samples:
        add("extract_string_list", text, key)
        add("extract_string_list", text, key, use_pyyaml=False)
    add("extract_string_list", "aliases: [0x10, 1.0, 0o10]\n", "aliases", use_pyyaml=False)
    # Anchor, alias and merge fallbacks.
    anchors = [
        ("base: &base [a, b]\naliases: *base\n", "aliases"),
        ("base: &base\n  - a\n  - b\naliases: *base\n", "aliases"),
        ("base: &base {a: x, b: y}\naliases: *base\n", "aliases"),
        ("a: &a [x, y]\nb: &b [z]\naliases: *a\n", "aliases"),
        ("base: &base [a, b]\naliases: *missing\n", "aliases"),
        ("base: &base\n  a: x\naliases:\n  <<: *base\n", "aliases"),
        ("a: &a [x]\nb: &b [y]\nmerged:\n  <<: [*a, *b]\naliases: [z]\n", "aliases"),
        ("base: &base [a, b]\naliases:\n  - *base\n", "aliases"),
        ("aliases: [*loop]\nloop: &loop [x]\n", "aliases"),
    ]
    for text, key in anchors:
        add("extract_string_list", text, key, use_pyyaml=False)
    add("extract_string_list", "aliases: *\n", "aliases", use_pyyaml=False)
    add("extract_string_list", "aliases: [*]\n", "aliases", use_pyyaml=False)
    add("extract_string_list", "", "aliases")
    add("extract_string_list", "aliases: [a, b]\n", "")
    add("extract_string_list", 5, "aliases")
    add("extract_string_list", "aliases: [a]", 5)
    add("extract_string_list")
    add("extract_string_list", "a", "b", True, "extra")


def actor_cases() -> None:
    values: list[object] = [
        "human:alice",
        "human:",
        "human: alice",
        "human:alice |",
        "process:build",
        "process:",
        "team:core",
        "tool/v1.2",
        "tool/v1.2/extra",
        "package/sub/tool",
        "producer/version",
        "/leading",
        "a/b c",
        "a:b:c",
        "a:b ",
        " a/b ",
        "",
        "   ",
        "email@example.com",
        "http://example.com",
        "urn:uuid:1234",
        "x:",
        ":x",
        None,
        5,
        True,
        1.5,
        ["human:x"],
        {"by": "human:x"},
    ]
    for val in values:
        add("is_valid_actor", val)
    add("is_valid_actor")
    add("is_valid_actor", "a", "b")


def verified_cases() -> None:
    values: list[object] = [
        None,
        {},
        {"by": "human:a", "at": "2024-01-01T00:00:00Z"},
        [{"by": "human:a", "at": "2024-01-01T00:00:00Z"}],
        [{"by": "human:a"}, "not a dict", None, 5],
        [{"by": "human:a"}, {"by": "process:ci", "at": "2024-02-01T00:00:00Z"}],
        "human:a",
        5,
        True,
        [],
        [{"by": "human:a", "extra": 1}],
    ]
    for val in values:
        add("normalize_verified_list", val)
        add("derive_trust_tier", {"verified": val})
        add("has_stale_verifications", {"verified": val})
    add("normalize_verified_list")
    add("normalize_verified_list", "a", "b")

    # Staleness of verifications depends on generated.at.
    frontmatters: list[dict[str, object]] = [
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": {"by": "human:a", "at": "2024-01-01T00:00:00Z"}},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": {"by": "human:a", "at": "2024-02-01T00:00:00Z"}},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "2024-03-01T00:00:00Z"}, {"by": "process:y", "at": "2024-01-01T00:00:00Z"}]},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": {"by": "process:y", "at": "2024-01-01T00:00:00Z"}},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "2024-01-01T00:00:00+02:00"}]},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "1970-01-01T00:00:00Z"}]},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "not-a-date"}]},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a"}]},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": [{"by": "human:a", "at": "2024-01-01T00:00:00Z"}, {"by": "process:y", "at": "bad"}]},
        {"generated": {"by": "process:x"}, "verified": {"by": "human:a", "at": "2024-01-01T00:00:00Z"}},
        {"generated": {"by": "process:x", "at": "bad"}, "verified": {"by": "human:a", "at": "2024-01-01T00:00:00Z"}},
        {"verified": {"by": "human:a", "at": "2024-01-01T00:00:00Z"}},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": []},
        {"generated": {"by": "process:x", "at": "2024-02-01T00:00:00Z"}, "verified": None},
        {"generated": "not a mapping"},
        "not a mapping",
    ]
    for frontmatter in frontmatters:
        add("derive_trust_tier", frontmatter)
        add("has_stale_verifications", frontmatter)
    add("derive_trust_tier")
    add("has_stale_verifications")
    add("derive_trust_tier", "a", "b")

    # is_current_status.
    statuses: list[object] = [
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
        None,
    ]
    for value in statuses:
        add("is_current_status", value)
    add("is_current_status")
    add("is_current_status", "a", "b")


def datetime_cases() -> None:
    values: list[object] = [
        "2024-01-02",
        "2024-01-02T03:04:05Z",
        "2024-01-02t03:04:05z",
        "2024-01-02T03:04:05+00:00",
        "2024-01-02T03:04:05-08:00",
        "2024-01-02T03:04:05+05:30",
        "2024-01-02T03:04:05.123456Z",
        "2024-01-02T03:04:05.1234567Z",
        "2024-01-02T03:04:05.1Z",
        "2024-01-02T03:04:05+0500",
        "2024-01-02T03:04:05+05",
        "2024-01-02 03:04:05",
        "2024-01-02X03:04:05",
        "20240102T030405",
        "20240102T030405Z",
        "20240102",
        " 2024-01-02T03:04:05Z ",
        "2024-01-02T03:04:05",
        "2024-01-02T03:04",
        "2024-01-02T03",
        "2024-01-02T24:00:00Z",
        "2024-01-02T03:60:00Z",
        "2024-01-02T03:04:60Z",
        "2024-02-30T00:00:00Z",
        "2024-02-29T00:00:00Z",
        "2023-02-29T00:00:00Z",
        "0000-01-01T00:00:00Z",
        "0001-01-01T00:00:00+01:00",
        "9999-12-31T23:59:59-01:00",
        "2024-01-02T03:04:05+24:00",
        "2024-01-02T03:04:05+23:59",
        "2024-01-02T03:04:05+05:30:15",
        "2024-01-02T03:04:05.123456+05:30",
        "2024-01-02T03:04:05Z\n",
        "2024-01-02\x00T03:04:05Z",
        "2024-01-02T03:04:05Z\t",
        "not a date",
        "",
        "   ",
        None,
        5,
        True,
        1.5,
        ["2024-01-02"],
        {"$datetime": "2024-01-02T03:04:05+00:00"},
        {"$date": "2024-01-02"},
        {"$datetime": "2024-01-02T03:04:05"},
        {"$datetime": "bad"},
    ]
    for val in values:
        add("parse_iso_datetime", val)
        add("parse_iso_datetime", val, require_offset=True)
    add("parse_iso_datetime")
    add("parse_iso_datetime", "2024-01-02", True, "extra")


def stale_cases() -> None:
    # now cannot cross the JSON bridge as a datetime: these cover the
    # deterministic pre-clock branches and wrong-type AttributeError contracts.
    cases: list[tuple[object, object]] = [
        ({"stale_after": "2024-01-01T00:00:00Z"}, "2024-01-02T00:00:00+00:00"),
        ({"stale_after": "2024-01-01T00:00:00Z"}, {"$repr": "datetime"}),
        ({"stale_after": "not a date"}, "ignored"),
        ({"stale_after": "not a date"}, None),
        ({"stale_after": ""}, "ignored"),
        ({"stale_after": "  "}, "ignored"),
        ({"stale_after": None}, "ignored"),
        ({"stale_after": 5}, "ignored"),
        ({"stale_after": []}, "ignored"),
        ({}, "ignored"),
        ("not a mapping", "ignored"),
        (None, "ignored"),
        ({"stale_after": "2024-01-01"}, "ignored"),
        ({"stale_after": "2024-01-01T00:00:00"}, "ignored"),
    ]
    for frontmatter, now in cases:
        if now is None:
            add("is_stale", frontmatter)
        else:
            add("is_stale", frontmatter, now)
    add("is_stale", {"stale_after": "2024-01-01T00:00:00Z"})
    add("is_stale")
    add("is_stale", "a", "b", "c")


def path_cases() -> None:
    home = Path(os.environ.get("OKF_RECORD_HOME", str(PARENT / "okf-record-home")))
    bundle = str(home / "okf-fixtures" / "bundle")
    index = str(home / "okf-fixtures" / "bundle" / "index.md")
    note_a = str(home / "okf-fixtures" / "bundle" / "notes" / "a.md")

    # Plain string Path parameters record the AttributeError contract, except
    # the external cases that return before any Path method is called.
    targets = [
        "",
        "   ",
        "https://example.com/x.md",
        "//example.com/x",
        "mailto:a@example.com",
        "notes/a.md",
        "/notes/a.md",
        "notes%2Fa.md",
        "notes/a.md#frag",
        "notes/a.md?x=1",
        "notes/missing.md",
        "../outside.md",
        "hello world.md",
        "#frag",
        "?query",
    ]
    for target in targets:
        add("resolve_okf_path", bundle, index, target)
        add("resolve_okf_path", bundle, index, target, field=False, okf_version="0.3")
    add("resolve_okf_path", bundle, index, "notes/a.md", field=False, okf_version="0.2")
    add("resolve_okf_path", bundle, index, "notes/a.md", okf_version="0.2")
    add("resolve_okf_path", bundle, index, "notes/a.md", okf_version="bad")
    add("resolve_okf_path", None, index, "notes/a.md")
    add("resolve_okf_path", bundle, None, "notes/a.md")
    add("resolve_okf_path", bundle, index, "https://example.com", field=False)
    add("resolve_okf_path", bundle, index)
    add("resolve_okf_path", bundle, index, "a", True, "0.2", "extra")
    # Real Path values are proven value-by-value in kc_verify_okf.py.


def hash_cases() -> None:
    contents = [
        fm("type: note\nupdated: 2024-01-01\n", body="Body\n"),
        fm("type: note\nupdated: 2024-02-01\n", body="Body\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-01-01T00:00:00Z\n", body="Body\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-02-01T00:00:00Z\n", body="Body\n"),
        fm("z: 1\na: 2\nm: [b, a]\n", body="Body\n"),
        fm("a: 2\nz: 1\nm: [a, b]\n", body="Body\n"),
        fm("a: 1\n", nl="\r\n", body="Body\r\nline\r\n"),
        fm("a: 1\n", nl="\n", body="Body\nline\n"),
        fm("a: \"café\"\n", body="unïcode\n"),
        fm("a: [1.0, -0.0, .inf, -.inf, .nan]\n", body="x\n"),
        fm("a: true\nb: null\n", body=""),
        fm("a: b: c\n", body="x\n"),
        fm("a: [1, 2\n", body="x\n"),
        fm("a: 1\nupdated : 2024-01-01\n", body="x\n"),
        fm("a: 1\n updated: 2024-01-01\n", body="x\n"),
        "no frontmatter\n---\nbody\n",
        "---\ntype: note\n---\nBody\n",
        "\ufeff---\ntype: note\n---\nBody\n",
        "",
        "---\na: 1\n",
        fm("a: 1\n", body="---\nbody---\n"),
        fm("generated: string\n", body="x\n"),
        fm("generated:\n  at: 2024-01-01T00:00:00Z\n", body="x\n"),
    ]
    for content in contents:
        add("canonical_content_hash", content)
        add("canonical_content_hash", content, use_pyyaml=False)
    add("canonical_content_hash")
    add("canonical_content_hash", "a", "b")


def validate_cases() -> None:
    docs: list[str] = [
        fm("type: note\ntitle: Hi\n"),
        fm("type: note\ntags: [a, b]\n"),
        fm("type: note\ntags: a, b\n"),
        fm("type: note\ntags: single\n"),
        fm("type: note\ntags: \"\"\n"),
        fm("type: note\ntags: 5\n"),
        fm("type: note\ntags:\n"),
        fm("title: missing type\n"),
        fm("type: \"   \"\n"),
        fm("type: 5\n"),
        fm("type: note\nstatus: draft\n"),
        fm("type: note\nstatus: stable\n"),
        fm("type: note\nstatus: deprecated\n"),
        fm("type: note\nstatus: bogus\n"),
        fm("type: note\nstatus: \"\"\n"),
        fm("type: note\nstatus: 5\n"),
        fm("type: note\nstatus: deprecated\nsuperseded_by: notes/new.md\n"),
        fm("type: note\nstatus: deprecated\nsuperseded_by: \"\"\n"),
        fm("type: note\nsuperseded_by: notes/new.md\n"),
        fm("type: note\nresource: notes/a.md\n"),
        fm("type: note\nresource: \"\"\n"),
        fm("type: note\nresource: 0\n"),
        fm("type: note\nusage_window:\n  from: 2024-01-01T00:00:00Z\n  to: 2024-02-01T00:00:00Z\n"),
        fm("type: note\nusage_window:\n  from: 2024-01-01\n  to: 2024-02-01\n"),
        fm("type: note\nusage_window: bad\n"),
        fm("type: note\nusage_window: \"\"\n"),
        fm("type: note\nusage_window: []\n"),
        fm("type: note\nsources:\n  - notes/a.md\n  - notes/b.md\n"),
        fm("type: note\nsources:\n  - \"  \"\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n"),
        fm("type: note\nsources:\n  - resource: notes/a.md\n"),
        fm("type: note\nsources:\n  - id: a\n"),
        fm("type: note\nsources:\n  - id: \"\"\n    resource: notes/a.md\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n  - id: a\n    resource: notes/b.md\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    author: bad actor\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    author: human:alice\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    author: 5\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    last_modified: bad\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    last_modified: 2024-01-01\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    usage_window: bad\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    usage_window:\n      from: 2024-01-01T00:00:00Z\n      to: 2024-02-01T00:00:00Z\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    usage_count: 3\n"),
        fm("type: note\nusage_window:\n  from: 2024-01-01T00:00:00Z\n  to: 2024-02-01T00:00:00Z\nsources:\n  - id: a\n    resource: notes/a.md\n    usage_count: 3\n"),
        fm("type: note\nsources: 5\n"),
        fm("type: note\nsources: {}\n"),
        fm("type: note\nsources: null\n"),
        fm("type: note\nsources: []\n"),
        fm("type: note\nsources:\n  - 5\n  - true\n  - null\n"),
        fm("type: note\ngenerated:\n  by: process:x\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\ngenerated:\n  by: bad actor\n  at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: bad\n"),
        fm("type: note\ngenerated: {}\n"),
        fm("type: note\ngenerated: []\n"),
        fm("type: note\ngenerated: bad\n"),
        fm("type: note\nverified:\n  by: human:alice\n  at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nverified:\n  - by: human:alice\n    at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nverified:\n  - by: \"\"\n    at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nverified:\n  - by: human:\n    at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nverified:\n  - by: bad actor\n    at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nverified:\n  - by: human:alice\n"),
        fm("type: note\nverified:\n  - by: human:alice\n    at: bad\n"),
        fm("type: note\nverified:\n  - by: human:alice\n    at: 2024-01-01\n"),
        fm("type: note\nverified: 5\n"),
        fm("type: note\nverified: []\n"),
        fm("type: note\nverified:\n  - not a mapping\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-02-01T00:00:00Z\nverified:\n  - by: human:alice\n    at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-02-01T00:00:00Z\nverified:\n  - by: human:alice\n    at: 2024-03-01T00:00:00Z\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-02-01T00:00:00Z\nverified:\n  - by: process:y\n    at: 2024-03-01T00:00:00Z\n"),
        fm("type: note\ngenerated:\n  by: process:x\n  at: 2024-02-01T00:00:00Z\nverified:\n  - by: human:alice\n    at: 2024-03-01T00:00:00Z\n  - by: process:y\n    at: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nstale_after: 2024-01-01T00:00:00Z\n"),
        fm("type: note\nstale_after: 2024-01-01\n"),
        fm("type: note\nstale_after: bad\n"),
        fm("type: note\nstale_after: 5\n"),
        fm("type: note\nstale_after: \"\"\n"),
        fm("type: note\nstale_after: null\n"),
        "---\ntype: note\n[unclosed\n---\nbody\n",
        "no frontmatter\n",
        "---\ntype: note\n",
        fm("type: note\na: &anchor 1\n"),
        fm("type: note\na: [1, 2\n"),
        fm("type: note\ntype: duplicate\n"),
        fm("type: note\ntitle: Hello\n\nBody.\n", body="Body with [^m1].\n\n[^m1]: note\n"),
        fm("type: note\nsources:\n  - id: src1\n    resource: notes/a.md\n", body="Text [^src1].\n"),
        fm("type: note\n", body="Text [^id] and [^other].\n\n[^id]: def\n"),
        fm("type: note\n", body="Text `[^in-code]` and\n```\n[^fenced]\n```\n"),
        fm("type: note\n", body="<!-- [^comment] -->\n"),
        fm("type: note\n", body="[^a]: def only\n"),
        fm("type: note\n", body="[^a] ref and [^a]: def\n"),
        fm("type: Attested Computation\n"),
        fm("type: Attested Computation\nruntime: python\n"),
        fm("type: Attested Computation\nruntime:\n  name: python\n"),
        fm("type: Attested Computation\nruntime: python\ncomputation: calc.py\n"),
        fm("type: Attested Computation\nruntime: python\ncomputation:\n  path: calc.py\n"),
        fm("type: Attested Computation\nruntime: python\n", body="# Computation\n\n```python\n1+1\n```\n"),
        fm("type: Attested Computation\nruntime: python\n", body="# Computation\n\nno fence\n"),
        fm("type: Attested Computation\nruntime: python\n", body="# Computation\n\n```\na\n```\n\n```\nb\n```\n"),
        fm("type: Attested Computation\nruntime: python\ncomputation: calc.py\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\ncomputations:\n  - a\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nparameters: []\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nparameters:\n  - name: x\n    type: number\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nparameters:\n  - name: x\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nparameters: bad\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nexecutor:\n  resource: calc.py\n  receipt: [a, b]\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nexecutor:\n  resource: calc.py\n  receipt: bad\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nexecutor:\n  resource: \"\"\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nexecutor: bad\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\nattester:\n  resource: calc.py\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime:\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: 5\n", body="# Computation\n\n```\na\n```\n"),
        fm("type: Attested Computation\nruntime: python\ncomputation: \"\"\n", body="no heading\n"),
    ]
    for doc in docs:
        add("validate_okf_concept", doc)
        add("validate_okf_concept", doc, use_pyyaml=False)
    add("validate_okf_concept", fm("type: note\n"), is_reserved=True)
    add("validate_okf_concept", "no frontmatter", is_reserved=True)
    add("validate_okf_concept", fm("type: reserved\n"), is_reserved=True, okf_version="0.2")
    add("validate_okf_concept", fm("type: note\n"), okf_version="0.2")
    add("validate_okf_concept", fm("type: note\n"), okf_version="0.3")
    add("validate_okf_concept", fm("type: note\n"), okf_version="")
    add("validate_okf_concept", fm("type: note\n"), okf_version="v0.2")
    add("validate_okf_concept", fm("type: note\nresource: notes/a.md\n"), bundle_root="/bundle", file_path="/bundle/index.md")
    add("validate_okf_concept", fm("type: note\nresource: https://example.com/x\n"), bundle_root="/bundle", file_path="/bundle/index.md")
    add("validate_okf_concept", fm("type: note\nstale_after: 2024-01-01T00:00:00Z\n"), now="2024-02-01T00:00:00+00:00")
    add("validate_okf_concept", fm("type: note\nresource: notes/a.md\n"), is_reserved=True, bundle_root="/bundle", file_path="/bundle/index.md")
    add("validate_okf_concept")
    add("validate_okf_concept", "a", "b")


def migrate_cases() -> None:
    docs = [
        fm("type: note\nsources:\n  - notes/a.md\n  - notes/b.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\n  - notes/b.md\n", nl="\r\n", body="Body\r\n"),
        fm("type: note\nsources:\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - id: custom\n    resource: notes/a.md\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - id: a\n    resource: notes/a.md\n    author: human:alice\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"\"\n  - \"  \"\n", body="Body\n"),
        fm("type: note\nsources: []\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"https://example.com/a/b.md?x=1#f\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"[[Notes/A|Remark]]\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"file:///path/README.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"2024 report.pdf\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"null.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"true.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"yes\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"123\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"café.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"---.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"a b.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - \"multi---dash.md\"\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\nother: 1\n", body="Body\n"),
        fm("type: note\nother: 1\nsources:\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\n\n# Heading\n", body="Body\n"),
        fm("type: note\nsources: [notes/a.md]\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\n", body="Body with no newline"),
        "\ufeff" + fm("type: note\nsources:\n  - notes/a.md\n", body="Body\n"),
        "no frontmatter\n",
        "---\ntype: note\nsources:\n  - notes/a.md\n",
        fm("type: note\nsources:\n  - notes/a.md\na: &x 1\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\nbad: [\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\nsources:\n  - notes/b.md\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\n  - notes/b.md\n", body="Body\n---\nmore\n"),
    ]
    for doc in docs:
        add("migrate_legacy_sources_in_frontmatter", doc)
        add("migrate_legacy_sources_in_frontmatter", doc, use_pyyaml=False)
    add("migrate_legacy_sources_in_frontmatter")
    add("migrate_legacy_sources_in_frontmatter", "a", True, "extra")


def stamp_cases() -> None:
    at = "2024-01-02T03:04:05Z"
    docs = [
        fm("type: note\n", body="Body\n"),
        fm("type: note\nverified:\n  - by: process:ci\n    at: 2024-01-01T00:00:00Z\n", body="Body\n"),
        fm("type: note\nverified:\n  - by: human:alice\n    at: 2024-01-01T00:00:00Z\n", body="Body\n"),
        fm("type: note\nverified:\n  - by: human:alice\n    at: 2024-01-01T00:00:00Z\n    note: keep\n  - by: process:ci\n    at: 2024-01-02T00:00:00Z\n", body="Body\n"),
        fm("type: note\nverified:\n  by: human:alice\n  at: 2024-01-01T00:00:00Z\n", body="Body\n"),
        fm("type: note\nverified: 5\n", body="Body\n"),
        fm("type: note\nverified: []\n", body="Body\n"),
        fm("type: note\nverified:\n  - by: \"human: alice\"\n    at: 2024-01-01T00:00:00Z\n", body="Body\n"),
        fm("type: note\n", nl="\r\n", body="Body\r\n"),
        fm("type: note\n", body="Body\n---\nmore\n"),
        "\ufeff" + fm("type: note\n", body="Body\n"),
        fm("type: note\nsources:\n  - notes/a.md\n", body="Body\n"),
        fm("type: note\nother: 1\n", body="Body\n"),
        "no frontmatter\n",
        "---\ntype: note\n",
        fm("type: note\na: [1, 2\n", body="Body\n"),
    ]
    actors = ["alice", "human:bob", "  carol  ", "human:  dave  "]
    for doc in docs[:6]:
        for actor in actors:
            add("stamp_human_verification", doc, actor, at)
    for doc in docs[6:]:
        add("stamp_human_verification", doc, "alice", at)
    add("stamp_human_verification", fm("type: note\n"), "alice", "2024-01-02")
    add("stamp_human_verification", fm("type: note\n"), "alice", "2024-01-02T03:04:05+05:30")
    add("stamp_human_verification", fm("type: note\n"), "alice", " 2024-01-02T03:04:05Z ")
    add("stamp_human_verification", fm("type: note\n"), "alice", "2024-01-02T03:04:05")
    add("stamp_human_verification", fm("type: note\n"), "alice", "2024-01-02T03:04:05.123456Z")
    add("stamp_human_verification", fm("type: note\n"), "alice", "bad")
    add("stamp_human_verification", fm("type: note\n"), "alice", "")
    add("stamp_human_verification", fm("type: note\n"), "alice", "2024-01-02T03:04:05Z\n")
    add("stamp_human_verification", fm("type: note\n"), "alice", "2024-01-02T03:04:05Z\x00")
    # Actor validation errors happen before the clock is read, so None is safe.
    for actor in ["", "   ", "human:", "human:   ", "human:bad id", "human:bad/id", "org:bob", " human:alice"]:
        add("stamp_human_verification", fm("type: note\n"), actor, None)
    add("stamp_human_verification", fm("type: note\n"), "bad\nactor", None)
    add("stamp_human_verification", fm("type: note\n"), "bad\tactor", None)
    add("stamp_human_verification")
    add("stamp_human_verification", "a")
    add("stamp_human_verification", "a", "b", "c", True, "extra")
    add("stamp_human_verification", 5, "alice", at)


def main() -> int:
    global REPO, PARENT
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=str(REPO), help="checkout root")
    opts = parser.parse_args()
    REPO = Path(os.path.abspath(opts.repo))
    PARENT = REPO.parent
    split_cases()
    parse_scalar_cases()
    parse_error_cases()
    document_cases()
    extract_cases()
    actor_cases()
    verified_cases()
    datetime_cases()
    stale_cases()
    path_cases()
    hash_cases()
    validate_cases()
    migrate_cases()
    stamp_cases()
    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=False) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
