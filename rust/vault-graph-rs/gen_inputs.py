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

"""Curated inputs for `rust-anything record` on vault-graph-rs.

    python3 rust/vault-graph-rs/gen_inputs.py > rust/vault-graph-rs/inputs.jsonl
    . rust/vault-graph-rs/record-env.sh
    rust-anything record rust/vault-graph-rs --count 2 --inputs rust/vault-graph-rs/inputs.jsonl

rust-anything's generator produces shallow random arguments; it never hands a
path-shaped string to a `Path` parameter and gives `compute_pagerank` and
`validate_export_output_path` two degenerate cases each. This file adds the
branch coverage the generator cannot: realistic graphs, markdown shapes,
frontmatter, origin/host headers, and containment-guard paths.

Deterministic (no randomness). Paths are relative to the repository root,
which is where record-env.sh puts the working directory. The two symlinks
`../vg-record-home/symlink.html` and `../vg-record-home/linkdir` are created
by record-env.sh.

Left out on purpose (the bridge passes codec objects through as plain data
inside a `Value` argument, so they never reach the port): NaN and infinite
floats, negative zero, dict keys that are not strings, and lone surrogates.
"""

from __future__ import annotations

import argparse
import json
import os
import sys

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def epistemic() -> None:
    rels = ("corroborates", "complements", "extends", "contradicts", "supersedes")
    lines: list[str] = ["", "plain text", "no double colon here"]
    for r in rels:
        lines += [
            f"{r}::[[Target]]",
            f"- {r}:: [[Target|alias]]",
            f"{r.upper()}::[[Target]]",
            f"  {r}::\t[[Target]]  ",
            f"text {r}::[[Target]] trailing",
            f"{r}::[[Target]]\n",
            f"{r}::[[Target]]\nnext line",
            f"x{r}::[[Target]]",
            f"-{r}::[[Target]]",
            f"_{r}::[[Target]]",
            f"9{r}::[[Target]]",
            f"é{r}::[[Target]]",
            f"{r}::",
            f"{r}:: [[",
            f"{r}::[text](relative.md)",
            f"{r}:: [text](a(b).md)",
            f"{r}::[text](url)",
            f"{r}::[text](url) trailing",
            f"{r}::[[a]] and {r}::[[b]]",
            f"before {r}::[[a]]",
            r + " " * 33 + "::[[Target]]",
            f"{r}::" + "\t" * 32 + "[[Target]]",
            f"{r}::[[{'x' * 513}]]",
            f"{r}::[[{'x' * 512}]]",
        ]
    for line in lines:
        add("infer_epistemic_edge_type", line)
        add("infer_epistemic_edge_type", line, None)
    for explicit in (
        "corroborates",
        "COMPLEMENTS",
        "  extends  ",
        "LINKS_TO",
        "links_to",
        "",
        "EXTENDS!",
        "corroborate",
        "ß",
        "ınvalid",
        "5",
    ):
        add("infer_epistemic_edge_type", "corroborates::[[T]]", explicit)
        add("infer_epistemic_edge_type", "", explicit)
        add("infer_epistemic_edge_type", "contradicts::[[T]]", None)


def classify() -> None:
    paths = [
        "raw/x.md",
        "raw/",
        "rawx/x.md",
        "index.md",
        "purpose.md",
        "log.md",
        "GEMINI.md",
        "wiki/skill-impact.md",
        "a/index.md",
        "x/LOG.md",
        "tables/t.md",
        "tables/",
        "wiki/patterns/p.md",
        "wiki/entities/e.md",
        "wiki/synthesis/s.md",
        "wiki/sources/s.md",
        "wiki/sources/x",
        "wiki/concepts/c.md",
        "wiki/other/o.md",
        "other.md",
        "INDEX.md",
        "a/.",
        "a/b/",
        "/",
        "",
        "..",
        "a/..",
        "./x.md",
        "é/À.md",
        "wiki/patterns",
    ]
    fms: list[object] = [
        None,
        {},
        {"type": "pattern"},
        {"type": " ENTITY "},
        {"type": 5},
        {"type": None},
        {"type": True},
        {"type": ["a"]},
        {"type": {"a": 1}},
        {"type": "source-summary"},
        {"type": "source"},
        {"type": "raw"},
        {"type": "Concept"},
        {"type": "synthesis", "other": 1},
        {"other": "x"},
    ]
    for rel in paths:
        for fm in fms:
            add("classify_note", rel, fm)


def bodies() -> list[str]:
    long_para = (
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. " * 60
    )  # 3,360 chars
    return [
        "",
        "   ",
        "plain body",
        "---\ntitle: x\n---\nbody text",
        "---\n---\nbody",
        "---\nno close",
        "--- \nunclosed",
        "\ufeff---\ntitle: y\n---\nbody after bom",
        "\ufeffbody only",
        "----\nnot frontmatter\n----\n",
        "---\r\ntitle: crlf\r\n---\r\nbody\r\n",
        "# Heading\n\n## Sub *em* **strong** `code`\ntext [link](a.md) ![img](b.png) [[c|d]] [[e]] [[f\\|g]]\n",
        "```\nfenced ``` inner\n```\nafter",
        "~~~\nfenced ~~~ inner\n~~~\nafter",
        "> ```\n> quoted fence\n> ```\nafter",
"> quoted fence without close",
        "```a`b`\nnot a fence because info has a backtick\n",
        "- item ```\n  list fence\n  ```\nafter",
        "1) item ~~~\n   fence\n   ~~~\nafter",
        "inline `code` and ``double ` tick`` and ```triple``` end",
        "a ` b ` c",
        "a `` b `` c `` d",
        "`unclosed span\n\nnext paragraph ` closes here",
        "<!-- single line -->",
        "<!-- multi\nline\ncomment --> after",
        "<!-- unclosed\ncomment",
        "<!-- a --> <!-- b -->",
        "text <!-- c --> `<!-- not a comment -->`",
        "<!-- x -->\n<!-- y -->\n",
        "a<!--b",
        "a-->b",
        "a<!--b\nc",
        "tabs\tand\r\nnewlines\x0bvertical\x0cform\x85next\xa0nbsp\u2028sep\u2029sep",
        "unicode é À ß İ ı ſ K ℀ 日本語 😀 \U0001f600 end",
        "trailing spaces   \n\n\n",
        "**** __ ~~ == highlight",
        "[[a|b]] [[c]] [[d\\|e]] [[f#g]] [[h?i]]",
        "[t](u) [![img](i)](l) [ ]( ) [t](<a b>) [t](a(b))",
        "text [unclosed(",
        "](backwards)",
        long_para,
        long_para + "\n\n" + long_para[:12000],
        long_para * 7,
        "x" * 18001,
        "x" * 24010 + " tail",
        "x" * 261,
        "x" * 260,
        "x" * 259 + " ",
        "é" * 300,
        "word " * 4000,
        "```" + "\n" + "y" * 20000 + "\n```\n" + "z" * 9000,
    ]


def extract() -> None:
    for content in bodies():
        add("extract_clean_body_and_excerpt", content)
        add("extract_clean_body_and_excerpt", content, 18000)
    for n in (0, 1, 10, 100, 259, 260, 261, 1000, 17999, 18000, 18001, 24000, 24001, 100000, -1, -5, -100, -18000, 2**31, 2**40):
        add("extract_clean_body_and_excerpt", "abc def\n\nghi " * 50, n)
        add("extract_clean_body_and_excerpt", "---\na: b\n---\n" + "é" * 300, n)
    add("extract_clean_body_and_excerpt", "```\n" + "q" * 500 + "\n```")


def pagerank() -> None:
    def edge(s: str, t: str) -> dict[str, str]:
        return {"source": s, "target": t, "type": "LINKS_TO"}

    add("compute_pagerank", [], [], 0.85, 24)
    add("compute_pagerank", ["a"], [], 0.85, 24)
    add("compute_pagerank", ["a"], [edge("a", "a")], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [edge("a", "b")], 0.85, 24)
    add("compute_pagerank", ["a", "b", "c"], [edge("a", "b"), edge("b", "c"), edge("c", "a")], 0.85, 24)
    add("compute_pagerank", ["a", "b", "c", "d"], [edge("a", "b"), edge("a", "c"), edge("b", "c"), edge("d", "a")], 0.85, 24)
    add("compute_pagerank", ["a", "a", "b"], [edge("a", "b")], 0.85, 24)
    add("compute_pagerank", ["hub", "x", "y", "z"], [edge("hub", "x"), edge("hub", "y"), edge("hub", "z")], 0.85, 24)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.85, 0)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.85, 1)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.85, 100)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.85, -3)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.0, 24)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 1.0, 24)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 1.5, 24)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], -0.5, 24)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.1, 24)
    add("compute_pagerank", ["n1", "n2"], [edge("n2", "n1")], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [edge("a", "zzz"), edge("zzz", "a")], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [edge("a", "b"), edge("a", "b"), edge("a", "b")], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [{"source": "a"}, ], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [{"target": "a"}], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [{}], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [{"source": 1, "target": 2}], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [{"source": None, "target": None}], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [{"source": "a", "target": "b", "extra": 1}], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [edge("a", "b"), "ab"], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [edge("a", "b"), None], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [edge("a", "b"), 5], 0.85, 24)
    add("compute_pagerank", ["a", "b"], [["a", "b"]], 0.85, 24)
    add("compute_pagerank", ["é", "日"], [edge("é", "日")], 0.85, 24)
    add("compute_pagerank", ["", " "], [edge("", " ")], 0.85, 24)
    nodes = [f"n{i}" for i in range(12)]
    edges = [edge(nodes[i], nodes[(i * 7 + 3) % 12]) for i in range(12)]
    add("compute_pagerank", nodes, edges, 0.85, 24)
    add("compute_pagerank", nodes, edges + [edge(nodes[0], nodes[0])], 0.85, 3)


def coords() -> None:
    groups = ["anchor", "entity", "concept", "pattern", "synthesis", "ce_pattern", "remote_tier", "source", "raw", "unknown", "", "ANCHOR"]
    for g in groups:
        add("deterministic_initial_coords", "wiki/concepts/a.md", g, 3, 40)
    for idx, total in [
        (0, 1), (0, 0), (1, 2), (5, 10), (39, 40), (40, 40), (1000, 1000), (10, 1), (0, -5),
        (2**31, 2**31), (2**40, 2**40), (2**53, 2**53), (2**53 + 1, 10), (9223372036854775807, 9223372036854775807),
        (9223372036854775807, 1), (-1, 10), (-2, 10), (-5, 10), (-100, 1), (0, 9223372036854775807),
    ]:
        add("deterministic_initial_coords", "a.md", "entity", idx, total)
    for rel in ["", "a", "é", "日本語", "x" * 500, "wiki/concepts/" + "y" * 200 + ".md", "a\nb"]:
        add("deterministic_initial_coords", rel, "concept", 7, 50)


def render() -> None:
    node = {
        "id": "wiki/concepts/x.md",
        "label": "X <Y> & Z \"q\" 'a'",
        "group": "concept",
        "tags": ["a", "b"],
        "aliases": [],
        "products": [],
        "markdown": "body `code` ```fence```",
        "markdownLength": 17,
        "lazyMarkdown": False,
    }
    graph = {
        "nodes": [node, dict(node, id="raw/r.md", group="raw", markdown="")],
        "edges": [{"id": "e1", "source": "a", "target": "b", "type": "LINKS_TO"}],
        "tags": [{"name": "t", "count": 2.5}],
        "customerNames": [],
        "categories": {"concept": {"label": "C", "color": "#fff"}},
        "epistemicTypes": {"LINKS_TO": {"label": "L", "color": "#000"}},
        "stats": {"nodeCount": 2, "edgeCount": 1, "categoryCounts": {"concept": 1}, "edgeTypeCounts": {}},
        "vaultPath": "/synthetic/vault",
        "cePatternsPath": "",
        "isStarterVault": False,
        "numbers": [0, 1, -1, 1.0, 0.1, 0.5, 100.0, 1e16, 1e21, 1e-5, 1e-4, 1e-7, 2.5e-10, 123456789012345680.0, 9007199254740992.0, 3e-320, 1.7976931348623157e308],
        "mixed": [None, True, False, [], {}, [[], {}], {"a": None, "b": [1, [2, [3]]]}],
        "unicode": "é ß İ ı ſ K 日本語 😀     \x7f \\ \" /",
        "controls": "a\x01b\x1fc\x7fd\be\ff\ng\rh\ti",
    }
    small = {"nodes": [], "edges": [], "stats": {}}
    # Every render case carries the 243 KB template in its expected output, so
    # the matrix is kept small on purpose; the nonce/sidecar branches need one
    # case each, the payload shapes one graph each.
    for gd in (small, graph, {"k": " "}, {"a": 1, "b": [1.5, 2], "c": {"d": "e"}}, {"float": 1e16, "f2": 123456789.123456789, "f3": 0.30000000000000004}):
        add("render_graph_html", gd, False, None)
    for sidecar, nonce in ((True, None), (True, "abc123"), (False, "abc123"), (False, ""), (False, "ab!c"), (False, "é"), (True, "x" * 64)):
        add("render_graph_html", graph, sidecar, nonce)
    add("render_graph_html", {"stats": {"a": 1.0}}, False, "n")
    add("render_graph_html", {"x": [1e16, 1e-5, 1e21, 1e-4, 0.0001, 123456789012345680.0]}, True, "n")
    add("render_graph_html", {"s": "a" * 300}, False, None)


def export_paths(repo: str, home: str) -> None:
    # The recorder runs its driver in a random temporary working directory, so
    # every path here is absolute: relative inputs would resolve differently on
    # every run and leak the temp directory into recorded error messages.
    # Expected messages therefore embed this checkout's location; re-record
    # after moving it.
    #
    # `vault_candidates` is a set of two paths in the original. When both
    # differ and both contain the output, which one the error names depends on
    # Python's per-process hash seed, so no input below may sit inside two
    # different candidates.
    names = [
        "", "/", ".", "..", "a/b.html", "a/b/", "../../x.html", "x/../y.html", "sub/dir/../../z.html",
        ".hidden", "CON", "a\\b.html", "é.html", "x" * 300, "a\nb.html", " x.html ", "//", "a//b//c.html",
        "./a.html", "~x.html",
    ]
    for name in names:
        add("resolve_default_export_html_path", name)
    add("resolve_default_export_html_path")

    v = f"{repo}/examples/starter-vault"
    pairs = [
        (v, f"{repo}/out/x.html"),
        (v, f"{v}/x.html"),
        (v, f"{v}/wiki/x.html"),
        (v, v),
        (v, f"{repo}/examples/starter-vault/wiki/x.html"),
        (v + "/wiki", f"{repo}/out/x.html"),
        (f"{repo}/no/such/vault", f"{repo}/out/x.html"),
        (f"{repo}/no/such/vault", f"{repo}/no/such/vault/a.html"),
        (v, None),
        (v, 5),
        (None, f"{repo}/out/x.html"),
        (5, f"{repo}/out/x.html"),
        (v, f"{home}/symlink.html"),
        (v, f"{repo}/examples"),
        (v, f"{v}/../x.html"),
        (v, f"{home}/linkdir/x.html"),
        (v, f"{home}/linkdir"),
        (f"{home}/linkdir", f"{v}/x.html"),
        # "" and "." as the output resolve to the recorder's own temporary
        # working directory, whose name carries the PID: not recordable.
        (v, f"{repo}/out/x.html/"),
        (v, f"{repo}/out/./x.html"),
        (v + "/", f"{v}/wiki/../z.html"),
        ("", f"{repo}/rust/out.html"),
        (".", f"{repo}/rust/out.html"),
        (f"{repo}/rust", f"{repo}/rust/out.html"),
        (f"{repo}/rust/vault-graph-rs", f"{repo}/rust/vault-graph-rs/x.html"),
        (f"{repo}/rust/vault-graph-rs/src", f"{repo}/rust/vault-graph-rs/x.html"),
        (v, f"{repo}/out/\x00x.html"),
        (v, f"{v}/index.md"),
        (v + "/index.md", f"{v}/index.md"),
        (f"{repo}/examples/starter-vault/./wiki/..", f"{repo}/examples/starter-vault/GEMINI.md"),
    ]
    for vr, out in pairs:
        add("validate_export_output_path", vr, out)


def origins() -> None:
    vals: list[object] = [
        None, "", "null", "http://localhost:8765", "http://127.0.0.1:8765", "http://[::1]:8765",
        "http://localhost", "http://localhost:", "http://localhost:9999", "http://localhost:0",
        "http://localhost:65535", "http://localhost:65536", "http://localhost:-1", "http://localhost:abc",
        "http://LOCALHOST:8765", "http://Local.Host:8765", "http://example.com", "https://example.com:443",
        "https://x.linux.test:8765", "http://linux.test:8765", "http://a.linux.test", "http://.linux.test:8765",
        "vscode-webview://abc123", "vscode-webview://", "vscode-file://x/y?z#w", "vscode-webview://a b",
        "vscode-webview://a\nb", "vscode-webview://é", "http://[::1", "http://::1]", "http://[::1]",
        "http://[::1]:", "http://[0:0:0:0:0:0:0:1]:8765", "http://user@localhost:8765", "http://user:pw@localhost:8765",
        "http://localhost:8765/path", "http://localhost:8765?q#f", "ftp://localhost:8765", "//localhost:8765",
        "localhost:8765", "http://", "http://:8765", "http://a..b:8765", "http://-a:8765", "http://a-:8765",
        "http://localhost:8765\x00", "http://loc\u2100alhost:8765", "http://localhost\uff1a8765",
        "http://localhost: 8765", "http://localhost:8_765", "http://localhost:+8765", "http://localhost: 8765 ",
        "http://localhost:８７６５", "http://a\tb:8765", " http://localhost:8765 ", "http://localhost:8765\n",
        "http://localhost:08765", "http://localhost:0x10", "HTTP://LOCALHOST:8765",
    ]
    ports: list[object] = [None, 0, 80, 8765, 65535, -1, 1, 9999]
    for o in vals:
        add("resolve_allowed_origin", o)
        add("is_allowed_origin", o)
    for o in vals:
        for p in ports:
            add("resolve_allowed_origin", o, p)
            add("resolve_allowed_origin", o, p, allow_any_local_port=True)
            add("is_allowed_origin", o, p, allow_any_local_port=True)
            add("is_valid_host_header", o, p)


def misc() -> None:
    ids: list[object] = [
        None, "", "a", "abc", "a" * 128, "a" * 129, "a" * 127, "-abc", "_a", "a b", "abc\n", "abc\n\n", "\nabc",
        "é", "a.b", "a/b", "a\u00a0b", "a\x00b", "9", "Z" * 128, "a" * 127 + "\n", "a-b_C9",
    ]
    for cid in ids:
        add("is_valid_conversation_id", cid)
    texts = [
        "", "no token", "?token=abc", "a?token=abc&b=1", "a&token=abc", "?token=", "?token=a b", "?token=a\tb",
        "?token=a\nb", '?token=a"b', "?token=a'b", "?TOKEN=abc", "?Token=abc", "?toK" + "\u212a" + "en=abc",
        "?token=abc?token=def", "#frag?token=abc", "x=1?token=abc", " token=abc", "%3Ftoken%3Dabc",
        "?token=abc#frag", "?token=a\\b", "?token=a<b>&c=d", "?token=é", "?to" + "\u0130" + "ken=abc",
        "?to" + "\u017f" + "ken=abc",
    ]
    for t in texts:
        add("redact_token_in_log", t)
    for p in (None, 0, 8765, -1, 65536):
        add("get_or_create_owner_token", p)
    add("discover_remote_tier_nodes")
    add("resolve_sample_vault_root")
    add("resolve_sample_vault_bundle")


def graph_build(repo: str, home: str) -> None:
    """Curated cases for the graph builder and HTML exporter.

    The recorder passes JSON arguments, so a `Path` parameter arrives as a
    string here: both functions then raise the source's own AttributeError /
    TypeError contracts. Real `pathlib.Path` behavior is proven value-by-value
    by kc_verify_vault_graph.py.
    """
    v = f"{repo}/examples/starter-vault"
    for vr in (v, v + "/wiki", f"{repo}/does-not-exist", "", ".", "examples/starter-vault"):
        add("build_vault_graph", vr)
        add("build_vault_graph", vr, None)
        add("build_vault_graph", vr, v, True, True, True)
    for vr in (None, 5, True, ["x"], {"a": 1}):
        add("build_vault_graph", vr)
        add("build_vault_graph", vr, 5)
    add("build_vault_graph", v, 5)
    add("build_vault_graph", "a", "b", True, False, True)
    add("build_vault_graph", "a", "b", include_remote_tier=True, has_sample_vault=True, is_sample_mode=True)
    add("build_vault_graph", "a", None, include_remote_tier=True)
    add("build_vault_graph", "a", None, has_sample_vault=True)
    add("build_vault_graph", "a", None, is_sample_mode=True)

    out = f"{home}/graph-export-test.html"
    for vr in (v, "", ".", "examples/starter-vault"):
        add("export_graph_html", vr)
        add("export_graph_html", vr, out)
        add("export_graph_html", vr, out, True)
        add("export_graph_html", vr, 5)
        add("export_graph_html", vr, None, True)
    for vr in (None, 5, ["x"], {"a": 1}):
        add("export_graph_html", vr, out)
        add("export_graph_html", vr)
    add("export_graph_html", "a", "", False)
    add("export_graph_html", "a", ".", True)
    add("export_graph_html", "a", "sub/dir/out.html", False)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=os.getcwd(), help="checkout root (default: current directory)")
    parser.add_argument(
        "--record-home",
        default=None,
        help="synthetic HOME used by record-env.sh (default: <parent of repo>/vg-record-home)",
    )
    opts = parser.parse_args()
    repo = os.path.abspath(opts.repo)
    home = os.path.abspath(opts.record_home or os.path.join(os.path.dirname(repo), "vg-record-home"))
    epistemic()
    classify()
    extract()
    pagerank()
    coords()
    render()
    export_paths(repo, home)
    origins()
    misc()
    graph_build(repo, home)
    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
