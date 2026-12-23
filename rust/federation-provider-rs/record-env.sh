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
# federation-provider-rs.
#
#   . rust/federation-provider-rs/record-env.sh
#
# Fixture pattern repository and vault live under the synthetic HOME and are
# rebuilt before each run. Absolute fixture paths are baked into inputs.jsonl.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export FED_RECORD_HOME="${FED_RECORD_HOME:-$PARENT/fed-record-home}"
mkdir -p "$FED_RECORD_HOME"

# Preserve the real rust toolchain homes while isolating HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$FED_RECORD_HOME"
export TMPDIR="${FED_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"
export USER="record-user"
export LOGNAME="record-user"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset OKF_PATTERNS_PATH OKF_PATTERNS_REPO_URL KC_VAULT_PATH OBSIDIAN_VAULT_PATH \
    PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME

rm -rf "$FED_RECORD_HOME/shared-okf-patterns" "$FED_RECORD_HOME/patterns-explicit" \
    "$FED_RECORD_HOME/patterns-empty" "$FED_RECORD_HOME/ObsidianVault" \
    "$FED_RECORD_HOME/plugin-data"
mkdir -p "$FED_RECORD_HOME/plugin-data"
export PLUGIN_DATA="$FED_RECORD_HOME/plugin-data"

for REPO_DIR in "$FED_RECORD_HOME/shared-okf-patterns" "$FED_RECORD_HOME/patterns-explicit"; do
    mkdir -p "$REPO_DIR/wiki/concepts" "$REPO_DIR/wiki/patterns"
    cat > "$REPO_DIR/GEMINI.md" <<'MD'
# Shared Patterns
MD
    cat > "$REPO_DIR/wiki/patterns/Release Pattern.md" <<'MD'
---
title: "Release Pattern"
type: pattern
status: stable
updated: 2026-01-02
tags:
  - release
  - gcp
  - 42
---
# Release Pattern

Use Cloud Run and BigQuery for releases. See [[Clean Concept|the concept]].

Link https://cloud.google.com/run and https://evil.example.com/path and http://insecure.example.com.

Local path /home/alice/work/file.txt. Contact AcmeCorp or Northwind.
MD
    cat > "$REPO_DIR/wiki/concepts/Clean Concept.md" <<'MD'
---
title: "Clean Concept"
type: concept
status: draft
created: 2026-01-01
tags:
  - architecture
---
# Clean Concept

Generic pattern with [spanner link](https://spanner.google.com/x) and
[bad](https://bad.example.org/x). AcmeCorp performance rating details.

```
[[Not Unwrapped]] https://in.code.example.com
```
MD
    cat > "$REPO_DIR/wiki/patterns/No Title.md" <<'MD'
No frontmatter here. GKE and Kubernetes and Vertex AI.
MD
done
rm -rf "$FED_RECORD_HOME/patterns-empty"
mkdir -p "$FED_RECORD_HOME/patterns-empty/wiki/concepts" "$FED_RECORD_HOME/patterns-empty/wiki/patterns"

V="$FED_RECORD_HOME/ObsidianVault"
mkdir -p "$V/wiki/entities" "$V/wiki/concepts" "$V/tables" "$V/.knowledge-compiler"
printf '# Vault\n' > "$V/GEMINI.md"
cat > "$V/tables/customers.md" <<'MD'
| Customer Account | Industry |
| :--- | :--- |
| [[wiki/entities/Grand Trunk|Grand Trunk Co]] | Logistics |
| [[Cloud Run]] | Cloud |
| Plain Customer | /industry/healthcare-provider |
MD
cat > "$V/wiki/entities/Grand Trunk.md" <<'MD'
---
title: "Grand Trunk"
type: entity
tags:
  - entity/customer
aliases: [GT Freight]
---
# Grand Trunk
MD
cat > "$V/wiki/concepts/Note One.md" <<'MD'
---
title: "Note One"
type: concept
---
# Note One

AcmeCorp mention and [[Cloud Run]].
MD
cat > "$V/.knowledge-compiler/denylist.json" <<'JSON'
{"denylist": ["Local Customer"]}
JSON

cd "$REPO" || return 1
