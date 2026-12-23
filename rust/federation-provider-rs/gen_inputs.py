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

"""Curated deterministic inputs for `rust-anything record` on federation-provider-rs.

    . rust/federation-provider-rs/record-env.sh
    python3 rust/federation-provider-rs/gen_inputs.py > rust/federation-provider-rs/inputs.jsonl
    rust-anything record rust/federation-provider-rs --count 0 --inputs rust/federation-provider-rs/inputs.jsonl

Path parameters that call ``Path(...)`` accept strings; functions calling
methods directly on a Path (``verify_ce_patterns_isolation`` and
``sanitize_query_for_federation``'s vault root) record their real
``AttributeError`` contract for string inputs, with value-level Path parity in
``kc_verify_federation_provider.py``.
"""

from __future__ import annotations

import json
import os
from pathlib import Path

OUT: list[dict[str, object]] = []


def add(fn: str, *args: object, **kwargs: object) -> None:
    case: dict[str, object] = {"fn": fn, "args": list(args)}
    if kwargs:
        case["kwargs"] = kwargs
    OUT.append(case)


def main() -> int:
    home = Path(
        os.path.abspath(
            os.environ.get(
                "FED_RECORD_HOME",
                str(Path(__file__).resolve().parents[2] / "fed-record-home"),
            )
        )
    )
    shared = str(home / "shared-okf-patterns")
    explicit = str(home / "patterns-explicit")
    empty = str(home / "patterns-empty")
    missing = str(home / "missing-patterns")
    vault = str(home / "ObsidianVault")

    texts = [
        "",
        "No products mentioned here.",
        "Use BigQuery and Cloud Run.",
        "Google Kubernetes Engine and GKE and kubernetes.",
        "Vertex AI and ADK and Gemini and Model Armor.",
        "Cloud SQL, AlloyDB, Spanner, Cloud Spanner.",
        "PUB/SUB and Memorystore and Cloud Storage and GCS.",
        "Apigee and DMS and Migration Center and Security Command Center.",
        "Cloud Workstations and Cloud KMS.",
        "bigquery on a boundary: BigQueryTable and xBigQuery and BigQuery.",
        "Public with Kubernetes.",
    ]
    for text in texts:
        add("detect_canonical_products", text)

    for explicit_path in (None, explicit, missing, ""):
        add("resolve_ce_patterns_root", explicit_path)

    for root in (None, shared, explicit, empty, missing):
        add("list_ce_patterns_catalog", root)

    for name in [
        "",
        "Clean Concept",
        "Clean Concept.md",
        "  [Alias] Not a Link  ",
        "Release Pattern [draft]",
        "McKinsey & Co. / 2026",
        "UPPER CASE",
        "!!!",
        "a.md.md",
    ]:
        add("normalize_okf_concept_id", name)

    md_samples = [
        "",
        "Plain text with no links.",
        "[ok](https://cloud.google.com/x) and [bad](https://evil.example.com/x)",
        "[insecure](http://example.com/x) and [bad2](https://bad.example.org/y)",
        "Bare https://github.com/a/b and https://evil.example.com/c.",
        "Bare http://insecure.example.com/path, and (https://docs.google.com/x).",
        "Domain suffix https://sub.cloud.google.com/x and https://notcloud.google.com/x.",
        "[label](https://okf.md/x) plus bare https://okf.md/y.",
        "[trail](https://example.com/a.b,c;d:)",
        "[ftp](ftp://example.com/x)",
    ]
    for md in md_samples:
        add("defang_non_allowlisted_links", md)
    add(
        "defang_non_allowlisted_links",
        "[custom](https://custom.example.com/x) and [ok](https://allowed.test/y)",
        ["allowed.test"],
    )

    polish_samples = [
        "",
        "Body text with [[Target|Alias]] and [[Other]].",
        "Body text with [[folder/Deep Note]] and `code`.",
        "Keep this.\n\n---\n## 🔗 Related Notes\n- [[One]]\n- [[Two]]\n",
        "Before\n## Related Notes and Vault Assets\nstuff",
        "Code ```\n[[Inside Fence|Fence Alias]]\n``` and [[Outside|Alias]].",
        "### Related notes\nall gone",
        "Nothing to polish here.",
    ]
    for body in polish_samples:
        add("polish_markdown_for_okf_export", body)

    add("resolve_caller_ldap")

    queries = [
        "",
        "AcmeCorp releases Cloud Run patterns",
        "Northwind data and Contoso notes",
        "secret base salary details",
        "check /home/alice/work/file.txt and /Users/bob/x",
        "AcmeCorp and Cloud Run at /home/alice/work/file.txt with base salary",
        "No sensitive terms here.",
        "Fabrikam, Soylent Corp, BigQuery",
    ]
    for q in queries:
        add("sanitize_query_for_federation", q)
    add("sanitize_query_for_federation", "AcmeCorp notes", vault)
    add("sanitize_query_for_federation", "AcmeCorp notes", None)

    # verify_ce_patterns_isolation: string Path params record the AttributeError contract.
    for note in (shared + "/wiki/concepts/Clean Concept.md", vault + "/wiki/concepts/Note One.md", ""):
        add("verify_ce_patterns_isolation", note, shared, vault)
    add("verify_ce_patterns_isolation", None, None, None)

    for case in OUT:
        print(json.dumps(case, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
