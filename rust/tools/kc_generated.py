#!/usr/bin/env python3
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
"""Apply durable, audited post-processing after rust-anything refresh.

rust-anything 3.3.0 does not generate pathlib.Path conversions or the license
header required by this repository. Its refresh command overwrites generated
files, so those additions must never be hand-maintained in generated output.

Usage: python3 rust/tools/kc_generated.py [--check] <crate-dir>

Works on any generated PyO3 crate in this repository: the Python package is
found under <crate-dir>/python/*/__init__.py.
"""
from __future__ import annotations

import argparse
from pathlib import Path

HEADER = """# Copyright 2026 Google LLC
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
"""

FROM_PY_PATH = '''    if let Ok(path_type) = obj
        .py()
        .import("pathlib")
        .and_then(|module| module.getattr("Path"))
        && obj.is_instance(&path_type).map_err(|e| e.to_string())?
    {
        let path = obj
            .call_method0("__fspath__")
            .and_then(|value| value.extract::<String>())
            .map_err(|e| e.to_string())?;
        return Ok(json!({"$path": path}));
    }
'''

TO_PY_PATH = '''                "$path" => py
                    .import("pathlib")?
                    .getattr("Path")?
                    .call1((inner.as_str().unwrap_or(""),))?
                    .unbind(),
'''


def replace_once(text: str, old: str, new: str, label: str) -> str:
    count = text.count(old)
    if count == 1:
        return text.replace(old, new, 1)
    if old in text and count == 0:
        # Already applied exactly where intended; --check proves idempotence.
        return text
    raise SystemExit(f"{label}: expected one anchor, found {count}")


def patch_pyconv(text: str) -> str:
    if TO_PY_PATH not in text:
        text = replace_once(text, '                "$int" => py\n',
                            TO_PY_PATH + '                "$int" => py\n', "ToPy $path")
    if 'return Ok(json!({"$path": path}));' not in text:
        text = replace_once(text, '    Err(type_error(obj))\n}\n\n/// A structured argument',
                            FROM_PY_PATH + '    Err(type_error(obj))\n}\n\n/// A structured argument',
                            "FromPy Path")
    return text


def patch_shim(text: str) -> str:
    if "pathlib as _pathlib" not in text:
        text = replace_once(text, "import math as _math\n",
                            "import math as _math\nimport pathlib as _pathlib\n", "shim pathlib import")
    if 'return {"$path": str(v)}' not in text:
        text = replace_once(text, '    return {"$repr": repr(v)}\n',
                            '    if isinstance(v, _pathlib.Path):\n        return {"$path": str(v)}\n    return {"$repr": repr(v)}\n',
                            "shim Path encoding")
    if 'return _pathlib.Path(inner)' not in text:
        text = replace_once(text, '        if key == "$bytes":\n            return bytes(inner)\n',
                            '        if key == "$bytes":\n            return bytes(inner)\n        if key == "$path":\n            return _pathlib.Path(inner)\n',
                            "shim Path decoding")
    return text


def patch_lib(crate: Path, text: str) -> str:
    cargo = (crate / "Cargo.toml").read_text()
    if "extension = []" not in cargo:
        return text
    marker = '#[pymodule]\n#[pyo3(name = "_native")]\nfn native_module'
    gated = '#[pymodule]\n#[pyo3(name = "_native")]\n#[cfg(feature = "extension")]\nfn native_module'
    already_gated = (
        '#[pymodule]\n#[pyo3(name = "_native")]\n#[cfg(feature = "extension")]\nfn native_module'
        in text
        or '#[pymodule]\n#[cfg(feature = "extension")]\n#[pyo3(name = "_native")]\nfn native_module'
        in text
    )
    if not already_gated and marker in text:
        text = text.replace(marker, gated, 1)
    return text


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify without writing")
    parser.add_argument("crate", type=Path)
    args = parser.parse_args()
    pyconv = args.crate / "src/pyconv.rs"
    shims = sorted((args.crate / "python").glob("*/__init__.py"))
    if len(shims) != 1:
        raise SystemExit(f"expected one Python package under {args.crate / 'python'}, found {len(shims)}")
    shim = shims[0]
    lib = args.crate / "src/lib.rs"
    updates = {
        pyconv: patch_pyconv(pyconv.read_text()),
        shim: patch_shim(shim.read_text()),
    }
    if lib.exists():
        updated_lib = patch_lib(args.crate, lib.read_text())
        if updated_lib != lib.read_text():
            updates[lib] = updated_lib
    for path in (shim,):
        text = updates[path]
        if HEADER not in text:
            updates[path] = HEADER + text
    for path, expected in updates.items():
        if args.check:
            if not path.exists() or path.read_text() != expected:
                raise SystemExit(f"out of date: {path}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
            if path.read_text() != expected:
                raise SystemExit(f"write verification failed: {path}")
    print(f"{'checked' if args.check else 'applied'} {len(updates)} generated files")


if __name__ == "__main__":
    main()
