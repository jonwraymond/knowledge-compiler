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
# vault-query-rs.
#
#   . rust/vault-query-rs/record-env.sh
#
# Why it exists: `scripts/vault_query.py` reads a vault tree for BM25 search
# and duplicate checks, and never mutates it. The fixture lives under the
# synthetic HOME and is rebuilt before each run. The absolute fixture paths
# are baked into `inputs.jsonl`; re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export VQ_RECORD_HOME="${VQ_RECORD_HOME:-$PARENT/vq-record-home}"
mkdir -p "$VQ_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$VQ_RECORD_HOME"
export TMPDIR="${VQ_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset KC_VAULT_PATH OBSIDIAN_VAULT_PATH PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME

rm -rf "$VQ_RECORD_HOME/vault" "$VQ_RECORD_HOME/empty-vault" \
    "$VQ_RECORD_HOME/cwd"
mkdir -p "$VQ_RECORD_HOME/cwd" "$VQ_RECORD_HOME/empty-vault"

V="$VQ_RECORD_HOME/vault"
mkdir -p "$V/wiki/concepts" "$V/wiki/patterns" "$V/wiki/entities" "$V/raw" \
    "$V/.obsidian" "$V/archive"
printf '# Vault\n' > "$V/GEMINI.md"
cat > "$V/wiki/patterns/Release Pattern.md" <<'MD'
---
title: "Release Pattern"
type: pattern
status: stable
tags:
  - release
  - deployment
aliases: [RP, "Release Playbook"]
created: 2026-01-01
updated: 2026-01-02
---
# Release Pattern

## Deployment Checklist

Use Cloud Run and BigQuery for releases.

See [[wiki/concepts/Clean Note]] and [[Cloud Run|the runtime]].

```bash
kubectl apply -f release.yaml
```

<!-- hidden comment -->
MD
cat > "$V/wiki/concepts/BigQuery Table.md" <<'MD'
---
title: "BigQuery Table"
type: concept
status: deprecated
tags: [data, gcp]
aliases:
  - BQ Table
updated: 2020-01-01
---
# BigQuery Table

## Partitioning

AcmeCorp uses /home/alice/raw/note.md and HTTPServerV2.

## 日本語の見出し

BigQueryTable and cloud spanner references.
MD
cat > "$V/wiki/concepts/Clean Note.md" <<'MD'
---
type: concept
tags:
  - architecture
---
# Clean Note

Generic pattern with [[Release Pattern]] and [[wiki/entities/Grand Trunk]].
MD
cat > "$V/wiki/concepts/Archive Old.md" <<'MD'
---
title: "Archive Old"
type: pattern
status: superseded
tags: [archive]
---
# Archive Old

Superseded release notes.
MD
cat > "$V/wiki/concepts/No Frontmatter.md" <<'MD'
# No Frontmatter

Just prose about BigQuery and Cloud Run.
MD
cat > "$V/wiki/entities/Grand Trunk.md" <<'MD'
---
title: "Grand Trunk"
type: entity
status: stable
tags:
  - customer
---
# Grand Trunk
MD
cat > "$V/wiki/concepts/Acme Notes.md" <<'MD'
---
title: "Acme Notes"
type: concept
status: stable
tags: [notes]
aliases: [ACME, AcmeCorp Notes]
---
# Acme Notes

AcmeCorp notes with Northwind mention.
MD
cat > "$V/raw/note.md" <<'MD'
# Raw Note

Unfenced raw content with AcmeCorp and <b>tags</b>.
MD
cat > "$V/.obsidian/ignored.md" <<'MD'
# Ignored

AcmeCorp ignored.
MD
cat > "$V/archive/old.md" <<'MD'
# Old Archive

Archived content.
MD

cd "$REPO" || return 1
