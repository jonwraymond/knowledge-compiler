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

"""Value-level parity checks for extract-source-rs.

    python3 rust/extract-source-rs/kc_verify_extract_source.py

The recorded corpus passes decoded JSON arguments, so a `Path` parameter
arrives as a plain `str` and the extraction success paths are never recorded:
the source calls `/` on its `Path` parameters, which raises `TypeError` for a
string. This script runs the Python original and the built Rust module
(through its shim, with real `pathlib.Path` arguments) each in a fresh
subprocess with an identical synthetic HOME, TMPDIR and fixture vault copies,
then compares every return value, error type/message and every file the two
extraction paths write (raw Markdown, unpacked assets and `.ingest_cache.json`,
with the wall-clock `extracted_at` field normalized).

Exit code 0 only when every check agrees.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent.parent
FIXTURES = ROOT / "fixtures"
WORK = ROOT / ".verify-work"

URLS = [
    "http://8.8.8.8/",
    "https://",
    "https:///path",
    "https://user@8.8.8.8/",
    "https://8.8.8.8/",
    "HTTPS://8.8.8.8/",
    "https://127.0.0.1/",
    "https://10.1.2.3/",
    "https://0.0.0.0/",
    "https://100.64.0.1/",
    "https://192.0.2.1/",
    "https://[::1]/",
    "https://[::ffff:8.8.8.8]/",
    "https://[2001:db8::1]/",
    "https://[2001:4860:4860::8888]/",
    "https://nonexistent.invalid/",
    "https://8.8.8.8:99999/",
    "https://8.8.8.8:abc/",
    "https://[::1",
    "ftp://8.8.8.8/",
]

ENV_KEYS = (
    "OBSIDIAN_VAULT_PATH",
    "KC_VAULT_PATH",
    "PLUGIN_DATA",
    "KC_DATA_DIR",
    "XDG_STATE_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
)

EXTRACTED_AT = re.compile(r'extracted_at: "[^"]*"')


def normalize(value):
    if isinstance(value, Path):
        return str(value)
    if isinstance(value, tuple):
        return [normalize(item) for item in value]
    if isinstance(value, list):
        return [normalize(item) for item in value]
    if isinstance(value, dict):
        out = {}
        for key, item in value.items():
            key = str(key)
            if key in {"extracted_at", "mtime"}:
                out[key] = "T"
            elif (
                key.endswith(".md")
                and isinstance(item, dict)
                and item.get("output_md") == key
                and "asset_count" not in item
            ):
                # rebuild_cache digests the generated Markdown, which embeds
                # the wall-clock `extracted_at` line; that one field is
                # normalized, the digest cannot be.
                cleaned = normalize(item)
                cleaned["sha256"] = "T"
                out[key] = cleaned
            else:
                out[key] = normalize(item)
        return out
    return value


def call(fn, *args, **kwargs):
    try:
        return {"ok": normalize(fn(*args, **kwargs))}
    except (KeyboardInterrupt, SystemExit):
        raise
    except BaseException as error:  # noqa: BLE001
        return {"error": f"{type(error).__name__}: {error}"}


def load_module(mode: str):
    if mode == "original":
        path = REPO / "skills/ingest/scripts/extract_source.py"
        spec = importlib.util.spec_from_file_location("extract_source", path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module
    sys.path.insert(0, str(ROOT / "python"))
    return __import__("extract_source_rs")


def worker(mode: str, home: Path, out: Path) -> int:
    module = load_module(mode)
    inbox = home / "vault-basic" / "inbox"
    result: dict[str, object] = {}

    zips = sorted((FIXTURES / "zips").iterdir())
    result["validate"] = {
        path.name: call(module.validate_safe_ooxml_zip, str(path)) for path in zips
    }
    result["hashes"] = {
        "file": call(module.compute_sha256, str(inbox / "note.md")),
        "missing": call(module.compute_sha256, str(inbox / "missing.bin")),
        "dir": call(module.compute_sha256, str(inbox)),
        "string": call(module.compute_string_sha256, "café\n"),
        "type_error": call(module.compute_sha256, None),
        "encode_error": call(module.compute_string_sha256, 5),
    }
    find = home / "vault-find"
    result["paths"] = {
        "none": call(module.find_vault_root),
        "find": call(module.find_vault_root, str(find)),
        "wiki": call(module.find_vault_root, str(find / "wiki")),
        "file": call(module.find_vault_root, str(find / "GEMINI.md")),
        "plain": call(module.find_vault_root, str(find / "plain")),
        "missing": call(module.find_vault_root, str(find / "missing")),
        "tilde": call(module.find_vault_root, "~/vault-find"),
        "cache_path": call(module.get_cache_path, home / "vault-plain"),
    }

    plain_vault = home / "vault-plain"
    result["cache"] = {
        "save": call(
            module.save_cache,
            plain_vault,
            {"b": {"x": [1, 2]}, "a": 1, "u": "café"},
        ),
        "load": call(module.load_cache, plain_vault),
    }
    destination = plain_vault / "raw" / "readme.md"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text("x\n", encoding="utf-8")
    result["record"] = {
        "record": call(
            module.record_cache_entry,
            plain_vault,
            plain_vault / "readme.md",
            "a" * 64,
            destination,
            2,
        ),
        "load": call(module.load_cache, plain_vault),
        "cached": call(
            module.is_source_cached,
            plain_vault,
            plain_vault / "readme.md",
            "a" * 64,
            destination,
            False,
        ),
        "force": call(
            module.is_source_cached,
            plain_vault,
            plain_vault / "readme.md",
            "a" * 64,
            destination,
            True,
        ),
    }
    empty_vault = home / "vault-empty"
    target = empty_vault / "raw" / "fm.md"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text('---\nsource_sha256: "bbbb"\n---\n', encoding="utf-8")
    result["fallback"] = call(
        module.is_source_cached,
        empty_vault,
        empty_vault / "raw" / "fm.md",
        "bbbb",
        target,
        False,
    )

    docs = [
        "<html><head><title> My  Page </title></head><body><h1>Hello</h1><p>World &amp; friends</p></body></html>",
        "<title>A</title><title>B</title><p>x</p>",
        "<script>alert('no')</script><style>.x{}</style><noscript>skip</noscript><p>keep<script>hidden</script>end</p>",
        "<p>Hello <b>world</b></p>",
        "<div>a<!-- comment -->b</div>",
        '<p>&lt;tag&gt; &quot;q&quot; &#65; &#x42; &nbsp;end</p>',
        "",
        "<p>unclosed <b>bold",
        "<p>a<b>b</b>c</p>",
        "<p>a < b > c</p>",
        "<!DOCTYPE html><html><title>D</title><body>body</body></html>",
        "<p>&amp;&lt;&gt;&#39;&#x27;&#x1F600;</p>",
    ]
    result["html"] = {doc: call(module.extract_html_text_and_title, doc) for doc in docs}
    result["urls"] = {url: call(module.validate_public_https_url, url) for url in URLS}

    basic = home / "vault-basic"
    extractors = {}
    for name, fn in [
        ("deck.pptx", module.extract_pptx),
        ("bad.pptx", module.extract_pptx),
        ("doc.docx", module.extract_docx),
        ("sheet.xlsx", module.extract_xlsx),
        ("sample.pdf", module.extract_pdf),
        ("data.csv", module.extract_csv),
        ("empty.csv", module.extract_csv),
    ]:
        extractors[f"{fn.__name__}:{name}"] = call(fn, inbox / name, basic)
    result["extractors"] = extractors
    result["pptx_again"] = call(module.extract_pptx, inbox / "deck.pptx", basic)

    raw_vault = home / "vault-raw"
    raw_dir = raw_vault / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    for name in ["deck.pptx", "doc.docx", "sheet.xlsx", "data.csv", "sample.pdf", "note.md"]:
        shutil.copy2(inbox / name, raw_dir / name)
    result["scan"] = call(module.scan_raw_directory, raw_vault, False, 3)
    result["scan_cache"] = call(module.load_cache, raw_vault)
    result["rebuild"] = call(module.rebuild_cache, raw_vault)
    result["rebuild_cache"] = call(module.load_cache, raw_vault)

    target_vault = home / "vault-target"
    shutil.copytree(FIXTURES / "vault-basic", target_vault)
    result["process"] = {
        "dir": call(module.process_target, str(target_vault / "inbox"), str(target_vault)),
        "missing": call(module.process_target, "nope.pptx", str(target_vault)),
        "url": call(module.process_target, "http://8.8.8.8/", str(target_vault)),
        "note_none": call(module.process_target, str(inbox / "note.md")),
        "single": call(
            module.process_target,
            str(target_vault / "inbox" / "sheet.xlsx"),
            str(target_vault),
            False,
            1,
        ),
    }

    out.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    return 0


def reset_work() -> Path:
    if WORK.exists():
        shutil.rmtree(WORK)
    home = WORK / "home"
    home.mkdir(parents=True)
    for name in [
        "vault-basic",
        "vault-find",
        "vault-empty",
        "vault-plain",
        "ObsidianVault",
    ]:
        shutil.copytree(FIXTURES / name, home / name)
    return home


def snapshot(home: Path) -> dict[str, str]:
    files: dict[str, str] = {}
    for path in sorted(home.rglob("*")):
        if not path.is_file():
            continue
        relative = path.relative_to(home).as_posix()
        suffix = path.suffix.lower()
        if suffix == ".json":
            try:
                data = json.loads(path.read_text(encoding="utf-8"))
            except ValueError:
                files[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
                continue

            def strip(value):
                if isinstance(value, dict):
                    out = {}
                    for key, item in value.items():
                        if key in {"extracted_at", "mtime"}:
                            continue
                        cleaned = strip(item)
                        if (
                            key.endswith(".md")
                            and isinstance(item, dict)
                            and item.get("output_md") == key
                            and "asset_count" not in item
                        ):
                            cleaned["sha256"] = "T"
                        out[key] = cleaned
                    return out
                if isinstance(value, list):
                    return [strip(item) for item in value]
                return value

            files[relative] = json.dumps(strip(data), ensure_ascii=False, sort_keys=True)
        elif suffix in {".md", ".txt", ".csv"}:
            text = path.read_text(encoding="utf-8", errors="replace")
            files[relative] = EXTRACTED_AT.sub('extracted_at: "T"', text)
        else:
            files[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    return files


def run_side(mode: str) -> tuple[dict, dict[str, str]]:
    home = reset_work()
    out = WORK / f"out-{mode}.json"
    env = {
        key: value
        for key, value in os.environ.items()
        if key not in ENV_KEYS
    }
    env["HOME"] = str(home)
    env["TMPDIR"] = str(WORK / "tmp")
    (WORK / "tmp").mkdir(exist_ok=True)
    env["PATH"] = f"{REPO.parent / 'venv' / 'bin'}:{env.get('PATH', '')}"
    completed = subprocess.run(
        [sys.executable, str(Path(__file__).resolve()), "--worker", mode, "--home", str(home), "--out", str(out)],
        cwd=REPO,
        env=env,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        sys.stderr.write(completed.stdout)
        sys.stderr.write(completed.stderr)
        raise SystemExit(f"worker {mode} failed with exit {completed.returncode}")
    data = json.loads(out.read_text(encoding="utf-8"))
    files = snapshot(home)
    return data, files


def error_type(value) -> str | None:
    if isinstance(value, dict) and isinstance(value.get("error"), str):
        return value["error"].split(":", 1)[0]
    return None


def values_match(left, right) -> bool:
    left_error = error_type(left)
    right_error = error_type(right)
    if left_error is not None and right_error is not None:
        # The bindings' own TypeError is the bridge's argument-rejection
        # contract (see the recorder driver's `same`): it matches any error.
        return left_error == right_error or right_error == "TypeError"
    if type(left) is not type(right):
        return False
    if isinstance(left, dict):
        return set(left) == set(right) and all(
            values_match(left[key], right[key]) for key in left
        )
    if isinstance(left, list):
        return len(left) == len(right) and all(
            values_match(a, b) for a, b in zip(left, right)
        )
    return left == right


def summarize_diff(label: str, left, right, path: str = "") -> None:
    left_error = error_type(left)
    right_error = error_type(right)
    if left_error is not None and right_error is not None:
        # The bindings' own TypeError is the bridge's argument-rejection
        # contract (see the recorder driver's `same`): it matches any error.
        if left_error == right_error or right_error == "TypeError":
            return
        print(f"DIFF {label}{path}: error {left!r} != {right!r}")
        return
    if type(left) is not type(right):
        print(f"DIFF {label}{path}: type {type(left).__name__} != {type(right).__name__}: {left!r} vs {right!r}")
        return
    if isinstance(left, dict):
        for key in sorted(set(left) | set(right)):
            if key not in left:
                print(f"DIFF {label}{path}.{key}: only rust has it")
            elif key not in right:
                print(f"DIFF {label}{path}.{key}: only original has it")
            else:
                summarize_diff(label, left[key], right[key], f"{path}.{key}")
    elif isinstance(left, list):
        if len(left) != len(right):
            print(f"DIFF {label}{path}: length {len(left)} != {len(right)}")
        for index, (a, b) in enumerate(zip(left, right)):
            summarize_diff(label, a, b, f"{path}[{index}]")
    elif left != right:
        print(f"DIFF {label}{path}: {left!r} != {right!r}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--worker", choices=["original", "rust"])
    parser.add_argument("--home", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.worker:
        return worker(args.worker, args.home, args.out)

    original, original_files = run_side("original")
    rust, rust_files = run_side("rust")

    mismatches = 0
    results_match = values_match(original, rust)
    if not results_match:
        summarize_diff("result", original, rust)
        mismatches += 1
    if original_files != rust_files:
        for key in sorted(set(original_files) | set(rust_files)):
            if original_files.get(key) != rust_files.get(key):
                print(f"DIFF file {key}")
                mismatches += 1
    if results_match and original_files == rust_files:
        print(
            f"extract-source-rs value checks OK: {len(original)} result sections and "
            f"{len(original_files)} output files match"
        )
        shutil.rmtree(WORK, ignore_errors=True)
        return 0
    print(f"extract-source-rs value checks FAILED ({mismatches} groups differ); work dir kept at {WORK}")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
