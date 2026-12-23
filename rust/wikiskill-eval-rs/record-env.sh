#!/usr/bin/env bash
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

# Deterministic environment for `rust-anything record|diff|gate` on
# wikiskill-eval-rs.
#
#   . rust/wikiskill-eval-rs/record-env.sh
#
# Why it exists: `scripts/wikiskill_eval.py` reads the baseline/candidate
# SKILL.md files and the eval suite, and `apply_impact=True` appends to
# `<vault>/wiki/skill-impact.md` with a SHA-256 CAS. Every fixture lives under
# the synthetic HOME and is rebuilt before each run. The absolute fixture paths
# are baked into `inputs.jsonl`; re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export WE_RECORD_HOME="${WE_RECORD_HOME:-$PARENT/we-record-home}"
mkdir -p "$WE_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$WE_RECORD_HOME"
export TMPDIR="${WE_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset PLUGIN_DATA KC_DATA_DIR KC_VAULT_PATH OBSIDIAN_VAULT_PATH XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME

rm -rf "$WE_RECORD_HOME/baseline" "$WE_RECORD_HOME/candidate" \
    "$WE_RECORD_HOME/candidate_isolation" "$WE_RECORD_HOME/candidate_invalid_fm" \
    "$WE_RECORD_HOME/candidate_big" "$WE_RECORD_HOME/candidate_no_fm" \
    "$WE_RECORD_HOME/suites" "$WE_RECORD_HOME/vault" \
    "$WE_RECORD_HOME/vault_new" "$WE_RECORD_HOME/vault_nowiki" \
    "$WE_RECORD_HOME/vault_symwiki" "$WE_RECORD_HOME/vault_symlink" \
    "$WE_RECORD_HOME/vault_symledger" "$WE_RECORD_HOME/vault_link" \
    "$WE_RECORD_HOME/link-baseline.md" "$WE_RECORD_HOME/not-a-file" \
    "$WE_RECORD_HOME/vault_new/wiki" "$WE_RECORD_HOME/vault_no_wiki" \
    "$WE_RECORD_HOME/cwd"
mkdir -p "$WE_RECORD_HOME/cwd"

mkdir -p "$WE_RECORD_HOME/baseline" "$WE_RECORD_HOME/candidate" \
    "$WE_RECORD_HOME/candidate_isolation" "$WE_RECORD_HOME/candidate_invalid_fm" \
    "$WE_RECORD_HOME/candidate_big" "$WE_RECORD_HOME/candidate_no_fm" \
    "$WE_RECORD_HOME/suites"

cat > "$WE_RECORD_HOME/baseline/SKILL.md" <<'MD'
---
name: knowledge-compiler
description: Baseline skill.
---
# Skill

Line one.
Line two.
Line three.
Line four.
Line five.
Line six.
Line seven.
Line eight.
MD

cat > "$WE_RECORD_HOME/candidate/SKILL.md" <<'MD'
---
name: knowledge-compiler
description: Candidate skill with a change.
---
# Skill

Line one.
Line two changed.
Line three.
Line four.
Line five.
Line six.
Line seven.
Line eight.
MD

cat > "$WE_RECORD_HOME/candidate_isolation/SKILL.md" <<'MD'
---
name: knowledge-compiler
description: Candidate that cheats.
---
# Skill

See [[wiki/patterns/Secret]] and [x](../wiki/concepts/Y.md).
MD

cat > "$WE_RECORD_HOME/candidate_invalid_fm/SKILL.md" <<'MD'
---
name: ""
description: ""
---
# Skill
MD

cat > "$WE_RECORD_HOME/candidate_no_fm/SKILL.md" <<'MD'
# Skill without frontmatter
MD

python3 - "$WE_RECORD_HOME/candidate_big/SKILL.md" <<'PY'
import sys
from pathlib import Path

body = "x" * 400
Path(sys.argv[1]).write_text(
    "---\nname: knowledge-compiler\ndescription: Big skill.\n---\n" + body + "\n",
    encoding="utf-8",
)
PY

cat > "$WE_RECORD_HOME/suites/good.json" <<'JSON'
{
  "cases": [
    {"id": "one", "required_patterns": ["Line one"], "forbidden_patterns": ["Nope"], "target_error_signature": "sig-1"},
    {"id": "two", "required_patterns": ["Line three", "Line five"], "forbidden_patterns": []},
    {"required_patterns": ["Line eight"], "forbidden_patterns": ["Candidate skill"], "target_error_signature": "sig-2"}
  ]
}
JSON

cat > "$WE_RECORD_HOME/suites/regress.json" <<'JSON'
[
  {"id": "regress-case", "required_patterns": ["Line two"], "forbidden_patterns": []},
  {"id": "keep-case", "required_patterns": ["Line one"], "forbidden_patterns": []}
]
JSON

cat > "$WE_RECORD_HOME/suites/none.json" <<'JSON'
{"cases": []}
JSON

cat > "$WE_RECORD_HOME/suites/missing_cases.json" <<'JSON'
{"other": 1}
JSON

cat > "$WE_RECORD_HOME/suites/bad_cases.json" <<'JSON'
{"cases": "nope"}
JSON

cat > "$WE_RECORD_HOME/suites/bad_case.json" <<'JSON'
{"cases": ["not-an-object"]}
JSON

cat > "$WE_RECORD_HOME/suites/bad_patterns.json" <<'JSON'
{"cases": [{"id": "p", "required_patterns": "not-a-list"}]}
JSON

cat > "$WE_RECORD_HOME/suites/bad_regex.json" <<'JSON'
{"cases": [{"id": "re", "required_patterns": ["[unclosed"], "forbidden_patterns": []}]}
JSON

cat > "$WE_RECORD_HOME/suites/empty_pattern.json" <<'JSON'
{"cases": [{"id": "", "required_patterns": [""], "forbidden_patterns": []}]}
JSON

cat > "$WE_RECORD_HOME/suites/scalar.json" <<'JSON'
JSON

mkdir -p "$WE_RECORD_HOME/vault/wiki" "$WE_RECORD_HOME/vault_new/wiki" \
    "$WE_RECORD_HOME/vault_nowiki" "$WE_RECORD_HOME/vault_symwiki" \
    "$WE_RECORD_HOME/vault_symledger/wiki" "$WE_RECORD_HOME/vault_symlink"
cat > "$WE_RECORD_HOME/vault/wiki/skill-impact.md" <<'MD'
---
title: "Skill Impact & Evolution Ledger"
type: meta
created: 2026-01-01
updated: 2026-01-01
tags:
  - skill-evolution/ledger
status: stable
---

# 📈 Skill Impact & Negative-Knowledge Ledger

## 📜 Evolutionary History
| Iteration | Target Skill | Patch Summary | Validation Delta | Status | Failure / Success Rationale |
| :---: | :--- | :--- | :--- | :---: | :--- |
| **001** | `knowledge-compiler` | Initial | High | ✅ Accepted | Baseline. |
MD
# vault_symwiki has a symlinked wiki/ directory.
ln -s "$WE_RECORD_HOME/vault/wiki" "$WE_RECORD_HOME/vault_symwiki/wiki"
# vault_symledger has a symlinked wiki/skill-impact.md.
ln -s "$WE_RECORD_HOME/vault/wiki/skill-impact.md" \
    "$WE_RECORD_HOME/vault_symledger/wiki/skill-impact.md"
# vault_link is a symlinked vault root.
ln -s "$WE_RECORD_HOME/vault" "$WE_RECORD_HOME/vault_symlink/vault"
# A symlinked baseline SKILL.md and a file where a directory is expected.
ln -s "$WE_RECORD_HOME/baseline/SKILL.md" "$WE_RECORD_HOME/link-baseline.md"
printf 'not a file\n' > "$WE_RECORD_HOME/not-a-file"

cd "$REPO" || return 1
