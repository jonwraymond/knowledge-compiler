#!/usr/bin/env python3
# rust-anything harness for the knowledge-compiler console scripts.
#
# `rust-anything app record` and `app replay` run ONE command per repository, and this package
# installs twelve console scripts. `kc_run.py <script> [args...]` runs one of them the way the
# launcher pip generates does, so a recorded case is the console script's real behavior:
#
#   * the entry point is imported from the `scripts` package and called with no arguments;
#   * `sys.argv[0]` is a path whose basename is the script name, so argparse prints
#     `usage: vault-lint ...` rather than `usage: kc_run.py ...`;
#   * the process exits with the entry point's return value.
#
# It reads the entry points from pyproject.toml, the single source of truth, instead of
# keeping its own copy. An unknown script name is a harness error (exit 2), not app behavior.
"""Run one knowledge-compiler console script exactly as pip's launcher does."""
from __future__ import annotations

import importlib
import os
import sys
import tomllib
from pathlib import Path


def entry_points() -> dict[str, str]:
    """Map every console script name in pyproject.toml to its `module:function`."""
    pyproject = Path(__file__).resolve().parents[2] / "pyproject.toml"
    with pyproject.open("rb") as handle:
        return dict(tomllib.load(handle)["project"]["scripts"])


def main(argv: list[str] | None = None) -> int:
    args = sys.argv[1:] if argv is None else argv
    scripts = entry_points()
    if not args or args[0] not in scripts:
        known = ", ".join(sorted(scripts))
        name = args[0] if args else "<none>"
        sys.stderr.write(f"kc_run: unknown script {name!r}; expected one of: {known}\n")
        return 2
    name = args[0]
    module_name, function = scripts[name].split(":", 1)
    # The launcher lives beside the interpreter, and pip strips any `-script.pyw` suffix.
    sys.argv = [os.path.join(os.path.dirname(os.path.abspath(sys.executable)), name), *args[1:]]
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
    function_object = getattr(importlib.import_module(module_name), function)
    return function_object()


if __name__ == "__main__":
    sys.exit(main())
