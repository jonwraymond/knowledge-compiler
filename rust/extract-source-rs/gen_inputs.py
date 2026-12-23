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

"""Curated inputs for `rust-anything record` on extract-source-rs.

    python3 rust/extract-source-rs/gen_inputs.py > rust/extract-source-rs/inputs.jsonl
    . rust/extract-source-rs/record-env.sh
    rust-anything record rust/extract-source-rs --count 0 --inputs rust/extract-source-rs/inputs.jsonl

The recorder passes decoded JSON arguments, so a `Path` parameter arrives as a
plain `str` there: the functions that call `vault_root / "raw"` record their
`TypeError` contract, while the success paths that need a real `Path` are
proven value-by-value by `kc_verify_extract_source.py`. `process_target`
coerces its argument with `Path(...)`, so its corpus covers the real
extraction through PPTX/DOCX/XLSX/CSV/PDF/text fixtures.

Deterministic (no randomness). Fixture vaults and the synthetic HOME paths are
baked in; re-record after moving the checkout.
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


def strings() -> None:
    # sanitize_filename
    for name in [
        "",
        "plain name",
        "a/b\\c:d*e?f\"g<h>i|j",
        "  many   spaces\tand\nnewlines  ",
        "Copy of Deck (final).pptx",
        "café — 日本語",
        "...",
        "a\u00a0b",
    ]:
        add("sanitize_filename", name)
    add("sanitize_filename", 5)
    add("sanitize_filename", None)
    add("sanitize_filename", ["a", "b"])

    # compute_string_sha256
    for text in ["", "abc", "café\n", "a" * 1000]:
        add("compute_string_sha256", text)
    add("compute_string_sha256", 5)
    add("compute_string_sha256", None)


def checksums(home: Path) -> None:
    basic = home / "vault-basic"
    inbox = basic / "inbox"
    add("compute_sha256", str(inbox / "note.md"))
    add("compute_sha256", str(inbox / "deck.pptx"))
    add("compute_sha256", str(inbox / "missing.bin"))
    add("compute_sha256", str(inbox))
    add("compute_sha256", None)
    add("compute_sha256", 5)
    add("compute_sha256", {"a": 1})


def vault_roots(home: Path) -> None:
    find = home / "vault-find"
    add("find_vault_root")
    add("find_vault_root", None)
    add("find_vault_root", "")
    add("find_vault_root", 0)
    add("find_vault_root", [])
    add("find_vault_root", str(find))
    add("find_vault_root", str(find / "wiki"))
    add("find_vault_root", str(find / "GEMINI.md"))
    add("find_vault_root", str(find / "missing"))
    add("find_vault_root", str(find / "plain"))
    add("find_vault_root", str(home / "vault-plain"))
    add("find_vault_root", "~/vault-find")
    add("find_vault_root", "~/vault-find/wiki")
    add("find_vault_root", 5)
    add("find_vault_root", {"a": 1})
    add("find_vault_root", ["x"])

    add("get_cache_path", str(find))
    add("get_cache_path", str(find) + "/")
    add("load_cache", str(find))
    add("load_cache", str(home / "vault-basic"))
    add("load_cache", str(home / "vault-plain"))
    add("save_cache", str(find), {"a": 1})
    add("save_cache", str(home / "vault-plain"), {"a": 1})
    add("save_cache", str(find), {})
    add("get_cache_path", 5)
    add("load_cache", None)
    add("save_cache", None, {})


def urls() -> None:
    for url in [
        "http://8.8.8.8/",
        "https://",
        "https:///path",
        "https://user@8.8.8.8/",
        "https://user:pass@8.8.8.8/",
        "https://8.8.8.8@example.com/",
        "https://8.8.8.8/",
        "https://8.8.8.8:8443/x?q=1",
        "https://8.8.8.8",
        "HTTPS://8.8.8.8/",
        "https://127.0.0.1/",
        "https://localhost/",
        "https://10.1.2.3/",
        "https://172.16.0.1/",
        "https://192.168.1.1/",
        "https://0.0.0.0/",
        "https://100.64.0.1/",
        "https://198.18.0.1/",
        "https://192.0.2.1/",
        "https://224.0.0.1/",
        "https://240.0.0.1/",
        "https://[::1]/",
        "https://[::]/",
        "https://[::ffff:127.0.0.1]/",
        "https://[::ffff:8.8.8.8]/",
        "https://[fe80::1]/",
        "https://[fc00::1]/",
        "https://[2001:db8::1]/",
        "https://[2001:4860:4860::8888]/",
        "https://nonexistent.invalid/",
        "https://8.8.8.8:99999/",
        "https://8.8.8.8:abc/",
        "https://[::1",
        "https://exa mple.com/",
    ]:
        add("validate_public_https_url", url)
    add("validate_public_https_url", 5)
    add("validate_public_https_url", None)


def html() -> None:
    docs = [
        "<html><head><title> My  Page </title></head><body><h1>Hello</h1><p>World &amp; friends</p></body></html>",
        "<title>A</title><title>B</title><p>x</p>",
        "<script>alert('no')</script><style>.x{}</style><noscript>skip</noscript><p>keep<script>hidden</script>end</p>",
        "<p>Hello <b>world</b></p>",
        "<p>line1<br>line2</p>",
        "<div>a<!-- comment -->b</div>",
        '<p>&lt;tag&gt; &quot;q&quot; &#65; &#x42; &nbsp;end</p>',
        "<html><head><title>T</title></head><body><p>café — 日本</p></body></html>",
        "",
        "plain text",
        "<TITLE>Upper</TITLE><P>x</P>",
        "<p>unclosed <b>bold",
        "<title>  </title><p> </p>",
        "<p>a<b>b</b>c</p>",
        "<p>a < b > c</p>",
        "<!DOCTYPE html><html><title>D</title><body>body</body></html>",
        "<!-- only comment -->",
        "<p>&amp;&lt;&gt;&#39;&#x27;&#x1F600;</p>",
    ]
    for doc in docs:
        add("extract_html_text_and_title", doc)
    add("extract_html_text_and_title", 5)
    add("extract_html_text_and_title", None)


def extractors(home: Path) -> None:
    basic = home / "vault-basic"
    inbox = basic / "inbox"
    vault = str(basic)

    # str file_path / str vault_root: TypeError/AttributeError contracts.
    add("extract_pptx", str(inbox / "deck.pptx"), vault)
    add("extract_pptx", str(inbox / "bad.pptx"), vault)
    add("extract_pptx", str(inbox / "missing.pptx"), vault)
    add("extract_pptx", str(inbox / "deck.pptx"), vault, True)
    add("extract_pdf", str(inbox / "sample.pdf"), vault)
    add("extract_pdf", str(inbox / "missing.pdf"), vault)
    add("extract_pdf", str(inbox / "sample.pdf"), vault, True)
    add("extract_docx", str(inbox / "doc.docx"), vault)
    add("extract_docx", str(inbox / "bad.pptx"), vault)
    add("extract_docx", str(inbox / "missing.docx"), vault)
    add("extract_xlsx", str(inbox / "sheet.xlsx"), vault)
    add("extract_xlsx", str(inbox / "missing.xlsx"), vault)
    add("extract_xlsx", str(inbox / "sheet.xlsx"), vault, False, 2)
    add("extract_csv", str(inbox / "data.csv"), vault)
    add("extract_csv", str(inbox / "missing.csv"), vault)
    add("extract_csv", str(inbox / "empty.csv"), vault)
    add("extract_csv", str(inbox / "data.csv"), vault, False, 2)

    add("record_cache_entry", vault, str(inbox / "note.md"), "0" * 64, str(basic / "raw" / "note.md"))
    add("record_cache_entry", vault, str(inbox / "note.md"), "0" * 64, str(basic / "raw" / "note.md"), 3)
    add("record_cache_entry", vault, str(inbox / "note.md"), "0" * 64, str(basic / "raw" / "note.md"), asset_count=2)
    add("is_source_cached", vault, str(inbox / "note.md"), "0" * 64, str(basic / "raw" / "note.md"), True)
    add("is_source_cached", vault, str(inbox / "note.md"), "0" * 64, str(basic / "raw" / "note.md"))
    add("is_source_cached", vault, str(inbox / "note.md"), "0" * 64, str(basic / "raw" / "note.md"), False)

    add("scan_raw_directory", vault)
    add("scan_raw_directory", vault, True)
    add("scan_raw_directory", vault, True, 5)
    add("scan_raw_directory", str(home / "vault-plain"))
    add("rebuild_cache", vault)
    add("rebuild_cache", str(home / "vault-plain"))
    add("rebuild_cache", str(home / "vault-empty"))

    add("extract_url", "http://8.8.8.8/", vault)
    add("extract_url", "https://127.0.0.1/", vault)
    add("extract_url", "https://nonexistent.invalid/", vault)
    add("extract_url", "https://10.0.0.1/", vault, True)
    add("extract_url", "ftp://8.8.8.8/", vault)


def targets(home: Path) -> None:
    basic = home / "vault-basic"
    inbox = basic / "inbox"
    empty = home / "vault-empty"
    find = home / "vault-find"
    plain = home / "vault-plain"
    obsidian = home / "ObsidianVault"

    # Target not found: absolute, relative, and raw/ fallback.
    add("process_target", str(inbox / "nope.pptx"), str(basic))
    add("process_target", "nope.pptx", str(basic))
    add("process_target", str(basic / "raw" / "note.md"), str(basic))
    add("process_target", "index.md", str(basic))
    add("process_target", "seed.md", str(home / "vault-find"))

    # Single files in vault-basic/inbox.
    for name in [
        "bad.pptx",
        "data.csv",
        "deck.pptx",
        "doc.docx",
        "empty.csv",
        "note.md",
        "plain.txt",
        "sample.pdf",
        "sheet.xlsx",
    ]:
        add("process_target", str(inbox / name), str(basic))
    add("process_target", str(inbox / "deck.pptx"), str(basic), True)
    add("process_target", str(inbox / "sheet.xlsx"), str(basic), False, 1)
    add("process_target", str(inbox / "data.csv"), str(basic), False, 1)

    # Directories.
    add("process_target", str(inbox), str(basic))
    add("process_target", str(inbox), str(basic), True)
    add("process_target", "raw", str(empty))
    add("process_target", str(empty / "raw"), str(empty))
    add("process_target", str(find / "plain"), str(find))
    add("process_target", str(plain), str(plain))
    add("process_target", str(plain / "blob.bin"), str(plain))

    # URL target: invalid scheme and private hostname return success=False.
    add("process_target", "http://8.8.8.8/", str(empty))
    add("process_target", "https://127.0.0.1/", str(empty))

    # vault_root omitted: find_vault_root picks ~/ObsidianVault.
    add("process_target", str(inbox / "note.md"))
    add("process_target", str(inbox / "bad.pptx"), None, False)
    add("process_target", str(plain / "readme.md"), None, False, 2)

    # Unsupported extension falls through to the plain-text copy branch.
    add("process_target", str(plain / "blob.bin"), str(find))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=os.getcwd(), help="checkout root")
    parser.add_argument("--record-home", default=None, help="synthetic HOME used by record-env.sh")
    opts = parser.parse_args()
    repo = Path(os.path.abspath(opts.repo))
    home = Path(os.path.abspath(opts.record_home or str(repo.parent / "es-record-home")))

    strings()
    checksums(home)
    vault_roots(home)
    urls()
    html()
    extractors(home)
    targets(home)

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
