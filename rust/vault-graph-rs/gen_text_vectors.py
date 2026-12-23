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

"""Oracle vectors for the text/template slice of vault-graph-rs.

    . rust/vault-graph-rs/record-env.sh      # synthetic HOME, venv on PATH
    python rust/vault-graph-rs/gen_text_vectors.py > rust/vault-graph-rs/tests/vectors_text.json

Every expected value comes from the live Python module. `render_graph_html`
outputs are 243 KB each, so they are pinned by length and SHA-256. Floats are
passed as their IEEE-754 bit pattern so the JSON file itself cannot change them.

Importing vault_graph creates a data directory under HOME: run this with the
synthetic HOME from record-env.sh.
"""

from __future__ import annotations

import hashlib
import json
import random
import struct
import sys

sys.path.insert(0, "scripts")

import vault_graph  # noqa: E402
import okf  # noqa: E402


def rand_bodies(rng: random.Random, count: int) -> list[str]:
    tokens = [
        "text ", "```\n", "````\n", "~~~\n", "~~~~~\n", "```py\n", "```a`b\n", "> ```\n", ">> ```\n",
        "- ```\n", "1. ~~~\n", "> ", ">> ", "- ", "1. ", "`", "``", "```", "````", "<!--", "-->",
        "\n", "\r\n", "\r", "\x0b", "\x85", "\u2028", "\u2029", " ", "\t", "[[a|b]]", "[[c]]",
        "[[d\\?|e]]", "[t](u.md)", "![i](x.png)", "# H\n", "##  Sub\n", "*", "_", ">", "|", "#", "-",
        "é", "日", "\U0001f600", "\x00", "a`b", "`a`", " `` ", "\n\n", "\n\n\n", "a<!--b", "a-->b",
        "<!-- x -->\n", "``` -->\n", "--> ```\n", "  ```  \n", "```   \n", "`````\n", "~~~x~\n",
        "`\x85`", "`\u2028`", "<!--\n", "-->\n", "\x1c", "\x1d", "\xa0", "\u3000", "ß", "İ", "K",
    ]
    out: list[str] = []
    for _ in range(count):
        n = rng.randint(0, 40)
        out.append("".join(rng.choice(tokens) for _ in range(n)))
    return out


def main() -> int:
    rng = random.Random(20261223)
    out: dict[str, list] = {}

    bodies = rand_bodies(rng, 1500)
    sys.path.insert(0, "rust/vault-graph-rs")
    import gen_inputs  # noqa: E402  (curated markdown shapes)

    bodies += gen_inputs.bodies()
    bodies += [
        ("para `a` para\n\n" * 30),
        ("```\n" + "x" * 500 + "\n```\n" * 20),
        "<!-- " + "y" * 3000,
        "a" * 24000 + " `b` c",
        ("```python\nprint(1)\n```\n\n<!-- note -->\n" * 200),
    ]
    # One body table; every result array refers to it by index so the file
    # does not repeat a body once per function and per argument.
    out["bodies"] = bodies

    out["mask_inline"] = [
        [i, vault_graph._mask_inline_code_linear_chunk(body, "\x00")] for i, body in enumerate(bodies)
    ]

    mask_md: list = []
    for i, body in enumerate(bodies):
        for repl in ("\x00", " ", "#"):
            mask_md.append([i, repl, vault_graph._mask_markdown_for_graph(body, repl)])
    out["mask_markdown"] = mask_md

    extract: list = []
    for i, body in enumerate(bodies):
        for n in (18000, 0, 10, 260, -1, -100, 24000):
            extract.append([i, n, list(vault_graph.extract_clean_body_and_excerpt(body, n))])
    out["extract"] = extract

    out["split_frontmatter"] = [[i, list(okf.split_frontmatter(body))] for i, body in enumerate(bodies)]

    graphs: list = [
        {},
        {"nodes": [], "edges": [], "stats": {}},
        {"a": 1, "b": [1.5, 2, None, True, False], "c": {"d": "e"}},
        {"float": 1e16, "f2": 123456789.123456789, "f3": 0.30000000000000004, "f4": 1e-5, "f5": 1e21, "f6": 100.0, "f7": 0.1},
        {"s": "é ß 日本語 😀 \u2028 \u2029 <>& \" \\ \x01 \x7f \n", "k": " "},
        {"nested": [[], {}, [[], {}], {"a": None, "b": [1, [2, [3]]]}]},
    ]
    for _ in range(60):
        graphs.append(rand_json(rng, 0))
    render: list = []
    for g in graphs:
        for sidecar in (False, True):
            for nonce in (None, "abc123", "ab!c", ""):
                html = vault_graph.render_graph_html(g, sidecar, nonce)
                render.append([g, sidecar, nonce, len(html), hashlib.sha256(html.encode("utf-8")).hexdigest()])
    out["render"] = render

    json_vec: list = []
    for g in graphs:
        text = json.dumps(g)
        expected = json.dumps(g, ensure_ascii=False)
        json_vec.append([text, expected])
    out["json_dumps"] = json_vec

    floats: list = []
    for _ in range(4000):
        bits = rng.getrandbits(64)
        x = struct.unpack("<d", struct.pack("<Q", bits))[0]
        if x != x or x in (float("inf"), float("-inf")):
            continue
        floats.append(["%016x" % bits, repr(x)])
    for x in (2.675, 0.135, 1.005, 1e16, 1e15, 1e-5, 1e-4, -0.0, 0.0, 0.1, 3e-320, 5e-324, 1.7976931348623157e308, 123456789012345680.0, 9007199254740993.0, 0.30000000000000004, 100.0, 123456.789, 1e21, 1e22, 1234567890123456.0, 2.5, -2.5, 1e-7, 0.00012345):
        floats.append(["%016x" % struct.unpack("<Q", struct.pack("<d", x))[0], repr(x)])
    out["float_repr"] = floats

    json.dump(out, sys.stdout, ensure_ascii=True, separators=(",", ":"))
    sys.stdout.write("\n")
    return 0


def rand_json(rng: random.Random, depth: int) -> object:
    """Random JSON value with str keys and finite floats (what can cross the bridge)."""
    kind = rng.choice(["dict", "list", "str", "int", "float", "bool", "none"] if depth < 4 else ["str", "int", "float", "bool", "none"])
    if kind == "dict":
        return {f"k{rng.randint(0, 99)}": rand_json(rng, depth + 1) for _ in range(rng.randint(0, 5))}
    if kind == "list":
        return [rand_json(rng, depth + 1) for _ in range(rng.randint(0, 5))]
    if kind == "str":
        alphabet = "abc é日😀\"\\\n\x01\x7f\u2028\u2029<>&/ '{}[],:"
        return "".join(rng.choice(alphabet) for _ in range(rng.randint(0, 12)))
    if kind == "int":
        return rng.choice([0, 1, -1, 2**53, -(2**53), 2**53 + 1, rng.randint(-(2**63), 2**63 - 1)])
    if kind == "float":
        for _ in range(20):
            x = rng.uniform(-1e6, 1e6) * rng.choice([1, 1e-10, 1e10, 1e-300, 1e300])
            if x == x and x not in (float("inf"), float("-inf")) and x != 0:
                return x
        return 0.5
    if kind == "bool":
        return rng.choice([True, False])
    return None


if __name__ == "__main__":
    raise SystemExit(main())
