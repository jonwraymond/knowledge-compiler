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
"""Direct Python/Rust path-value parity checks, including real pathlib arguments.

The generated corpus compares encoded values, but a separately executed check
makes the expected absolute path explicit and catches type-name-only masking.
No files are created at the returned paths. Values are synthetic test paths.
"""
from __future__ import annotations

import argparse
import importlib.util
import os
from pathlib import Path
from unittest.mock import patch

VARIABLES = (
    "XDG_STATE_HOME",
    "PLUGIN_DATA",
    "ANTIGRAVITY_EXECUTABLE_DATA_DIR",
    "KC_DATA_DIR",
    "HOME",
)
CASES = (
    ("plugin-data", {"HOME": "/synthetic/kc-home", "PLUGIN_DATA": "/synthetic/kc-data"},
     "/synthetic/kc-data", "/synthetic/kc-data/logs/error_traces.jsonl"),
    ("antigravity", {"HOME": "/synthetic/kc-home", "ANTIGRAVITY_EXECUTABLE_DATA_DIR": "/synthetic/kc-ag"},
     "/synthetic/kc-ag", "/synthetic/kc-ag/logs/error_traces.jsonl"),
    ("kc-data", {"HOME": "/synthetic/kc-home", "KC_DATA_DIR": "/synthetic/kc-kc"},
     "/synthetic/kc-kc", "/synthetic/kc-kc/logs/error_traces.jsonl"),
    ("home", {"HOME": "/synthetic/kc-home"},
     "/synthetic/kc-home/.local/share/knowledge-compiler",
     "/synthetic/kc-home/.local/share/knowledge-compiler/logs/error_traces.jsonl"),
    ("relative-plugin", {"HOME": "/synthetic/kc-home", "PLUGIN_DATA": "relative-data"},
     "/synthetic/kc-home/.local/share/knowledge-compiler",
     "/synthetic/kc-home/.local/share/knowledge-compiler/logs/error_traces.jsonl"),
    ("xdg-wins", {"HOME": "/synthetic/kc-home", "XDG_STATE_HOME": "/synthetic/kc-xdg",
                  "PLUGIN_DATA": "/synthetic/kc-data"},
     "/synthetic/kc-data", "/synthetic/kc-xdg/knowledge-compiler/logs/error_traces.jsonl"),
    ("relative-xdg", {"HOME": "/synthetic/kc-home", "XDG_STATE_HOME": "relative-xdg",
                      "PLUGIN_DATA": "/synthetic/kc-data"},
     "/synthetic/kc-data", "/synthetic/kc-data/logs/error_traces.jsonl"),
)


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", type=Path, required=True)
    parser.add_argument("--native", type=Path, required=True, help="generated package __init__.py")
    args = parser.parse_args()
    old = load("kc_original_path_check", args.original)
    import sys
    sys.path.insert(0, str(args.native.parent.parent.resolve()))
    new = importlib.import_module(args.native.parent.name)
    for label, environment, data_dir, trace_file in CASES:
        with patch.dict(os.environ, environment, clear=False):
            for key in VARIABLES:
                if key not in environment:
                    os.environ.pop(key, None)
            expected_data = old.get_plugin_data_dir()
            actual_data = new.get_plugin_data_dir()
            expected_trace = old.resolve_default_trace_file()
            actual_trace = new.resolve_default_trace_file()
        assert str(expected_data) == data_dir, (label, "original data", str(expected_data))
        assert str(actual_data) == data_dir, (label, "Rust data", str(actual_data))
        assert str(expected_trace) == trace_file, (label, "original trace", str(expected_trace))
        assert str(actual_trace) == trace_file, (label, "Rust trace", str(actual_trace))
        print(f"PASS {label}: exact path values")
    with patch.dict(os.environ, {"HOME": "/synthetic/kc-home"}, clear=False):
        for key in VARIABLES[:4]:
            os.environ.pop(key, None)
        for value in (None, Path("/synthetic/ignored-cwd")):
            expected = str(old.resolve_default_trace_file(value))
            actual = str(new.resolve_default_trace_file(value))
            assert actual == expected == "/synthetic/kc-home/.local/share/knowledge-compiler/logs/error_traces.jsonl"
            print(f"PASS cwd={value!r}: real Path accepted, exact trace value")


if __name__ == "__main__":
    main()
