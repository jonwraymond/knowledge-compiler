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

"""Curated inputs for `rust-anything record` on install-plugin-rs.

    . rust/install-plugin-rs/record-env.sh
    python3 rust/install-plugin-rs/gen_inputs.py > rust/install-plugin-rs/inputs.jsonl
    rust-anything record rust/install-plugin-rs --count 0 --inputs rust/install-plugin-rs/inputs.jsonl

The recorder passes decoded JSON arguments, so the `Path` parameters arrive as
plain strings there: `install_global_plugin` calls `repo_root.resolve()` and
`target_plugin_dir.expanduser()` directly, so those cases record the
`AttributeError` contract, and `detect_installed_harnesses` records both the
string contract and the real HOME-driven detection. The success paths (a real
install, hook toggles, the marketplace bundle) are proven value-by-value by
`kc_verify_install_plugin.py`, which passes real `Path` objects through the
bridge into fresh throwaway trees.

The order of the cases is the order the fixture HOME is mutated in; replay
rebuilds the same fixtures and walks the same sequence.

Deterministic (no randomness). The fixture HOME is baked into the corpus;
re-record after moving the checkout.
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


def detection() -> None:
    add("detect_installed_harnesses")
    add("detect_installed_harnesses", None)
    add("detect_installed_harnesses", "~/harness-home")
    add("detect_installed_harnesses", 5)
    add("detect_installed_harnesses", True)
    add("detect_installed_harnesses", ["~/harness-home"])


def installs() -> None:
    # The first install reads the fixture's pre-installed hooks.json.
    add("install_global_plugin")
    add("install_global_plugin", None, None, None, True)
    # Forgetting to preserve replaces the flags with the defaults.
    add("install_global_plugin", None, None, None, False)
    add("install_global_plugin", None, None, None, True, "sync")
    add("install_global_plugin", None, None, None, True, "wikiskill")
    add("install_global_plugin", None, None, None, True, "bogus")
    add("install_global_plugin", None, None, None, True, None, "sync")
    add("install_global_plugin", None, None, None, True, True)
    add("install_global_plugin", None, None, None, True, False, True)

    # `Path` arguments arrive as plain strings or other values.
    add("install_global_plugin", "~/some-repo")
    add("install_global_plugin", None, "/tmp/some-target")
    add("install_global_plugin", None, None, "~/some-home")
    add("install_global_plugin", 5)
    add("install_global_plugin", None, 5)


def bundle() -> None:
    # `repo_root=None` would rewrite this checkout, so the corpus only records
    # the argument contract; the real bundle is proven in kc_verify.
    add("sync_repo_marketplace_bundle", "~/some-repo")
    add("sync_repo_marketplace_bundle", 5)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--record-home", default=None)
    opts = parser.parse_args()
    if opts.record_home is None and "IP_RECORD_HOME" not in os.environ:
        sys.stderr.write("run inside `. rust/install-plugin-rs/record-env.sh`\n")
        return 2

    detection()
    installs()
    bundle()

    for case in OUT:
        sys.stdout.write(json.dumps(case, ensure_ascii=True) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
