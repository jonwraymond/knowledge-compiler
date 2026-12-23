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
# sync-patterns-rs.
#
#   . rust/sync-patterns-rs/record-env.sh
#
# Why it exists: `scripts/sync_patterns.py` reads `PLUGIN_DATA` (for
# `get_plugin_data_dir`), the vault fixtures for entity discovery and
# sanitization, and mutates target repositories for share/pull/init. Every
# fixture lives under the synthetic HOME and is rebuilt before each run. The
# absolute fixture paths are baked into `inputs.jsonl`; re-record after moving
# the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export SS_RECORD_HOME="${SS_RECORD_HOME:-$PARENT/ss-record-home}"
mkdir -p "$SS_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$SS_RECORD_HOME"
export TMPDIR="${SS_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset OKF_PATTERNS_PATH OKF_PATTERNS_REPO_URL KC_DATA_DIR KC_VAULT_PATH \
    OBSIDIAN_VAULT_PATH PLUGIN_DATA ANTIGRAVITY_EXECUTABLE_DATA_DIR \
    XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME

export PLUGIN_DATA="$SS_RECORD_HOME/plugin-data"
rm -rf "$PLUGIN_DATA" "$SS_RECORD_HOME/vault" "$SS_RECORD_HOME/shared-repo" \
    "$SS_RECORD_HOME/share-target" "$SS_RECORD_HOME/new-repo" \
    "$SS_RECORD_HOME/pull-src" "$SS_RECORD_HOME/pull-dest" \
    "$SS_RECORD_HOME/empty-vault" "$SS_RECORD_HOME/blocked-vault" \
    "$SS_RECORD_HOME/nested" "$SS_RECORD_HOME/cwd" "$SS_RECORD_HOME/gitrepo"
mkdir -p "$PLUGIN_DATA" "$SS_RECORD_HOME/cwd" "$SS_RECORD_HOME/nested/a/b"

# User-level denylist read when vault_root is None (with a trailing comma).
cat > "$PLUGIN_DATA/denylist.json" <<'JSON'
{
  "customer_archetypes": {"Vandelay Industries": "Import/Export Enterprise",},
  "denylist": ["Soylent Corp", 42]
}
JSON

V="$SS_RECORD_HOME/vault"
mkdir -p "$V/tables" "$V/wiki/entities" "$V/wiki/concepts" "$V/wiki/patterns" \
    "$V/wiki/sources" "$V/wiki/synthesis" "$V/.knowledge-compiler"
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
type: entity
tags:
  - entity/customer
  - customer
title: "Grand Trunk"
aliases: [GT Freight, "Grand Trunk Co"]
---
# Grand Trunk
MD
cat > "$V/wiki/entities/Cloud Run.md" <<'MD'
---
type: entity
tags:
  - entity/public
title: "Cloud Run"
---
# Cloud Run
MD
cat > "$V/wiki/entities/Private Sponsor.md" <<'MD'
---
type: entity
tags:
  - private-equity
title: "Private Sponsor"
---
# Sponsor
MD
cat > "$V/wiki/entities/Industry Note.md" <<'MD'
---
type: entity
tags:
  - industry/saas-platform
title: "Industry Note"
---
# SaaS
MD
cat > "$V/wiki/entities/Other Team.md" <<'MD'
---
type: entity
title: "Other Team"
---
# Internal team
MD
cat > "$V/wiki/entities/Hidden.md" <<'MD'
---
tags: ["entity/customer", "other"]
title: "Hidden"
---
# Hidden
MD
cat > "$V/wiki/sources/Source One.md" <<'MD'
---
type: source
---
# Source One
MD
cat > "$V/wiki/synthesis/Synthesis One.md" <<'MD'
---
type: synthesis
---
# Synthesis One
MD
cat > "$V/wiki/concepts/Clean Note.md" <<'MD'
---
type: concept
tags:
  - architecture
---
# Clean Note

This note describes a generic pattern.
MD
cat > "$V/wiki/concepts/Customer Mention.md" <<'MD'
---
type: concept
---
# Customer Note

AcmeCorp uses a local path /home/alice/vault/raw/note.md and links [[wiki/entities/Grand Trunk|GT]].
MD
cat > "$V/wiki/concepts/Blocked Content.md" <<'MD'
---
type: concept
---
# Blocked

This contains a base salary discussion.
MD
cat > "$V/wiki/patterns/Release Pattern.md" <<'MD'
---
type: pattern
title: Release Pattern
updated: 2026-01-02
sources:
  - raw/note.md
  - wiki/entities/Grand Trunk.md
authors:
  - human:jdoe
aliases:
  - RT
---
# Release Pattern

See [[wiki/entities/Grand Trunk]] and [[wiki/sources/Source One|the source]].
Also [[Cloud Run]] and [[Missing Public]] plus [[Private Sponsor]].
Path /home/bob/project/file.md and /usr/local/google/home/carol/x/y.md.
<!-- hidden comment -->
Zero width: a\u200bb.
MD
cat > "$V/wiki/patterns/Clean Pattern.md" <<'MD'
---
type: pattern
title: Clean Pattern
sources: []
---
# Clean Pattern

Generic content with [[Clean Note]].
MD
cat > "$V/.knowledge-compiler/denylist.json" <<'JSON'
{"denylist": ["Local Customer"]}
JSON

S="$SS_RECORD_HOME/shared-repo"
mkdir -p "$S/wiki/concepts" "$S/wiki/patterns"
printf '# Shared\n' > "$S/GEMINI.md"
cat > "$S/index.md" <<'MD'
---
okf_version: "0.3"
---
# Master Index

## 🔬 Core Concepts & Frameworks
- Existing.

## 🛠 Invariants & Engineering Patterns
- Existing pattern.
MD
cat > "$S/log.md" <<'MD'
# Operations Log

## 2026-01-01
- **init** | Repository Initialized.
MD

T="$SS_RECORD_HOME/share-target"
mkdir -p "$T/wiki/concepts"
cat > "$T/index.md" <<'MD'
# Target Index

## 🔬 Core Concepts & Frameworks
MD
cat > "$T/log.md" <<'MD'
# Target Log
MD

mkdir -p "$SS_RECORD_HOME/pull-src/wiki/concepts" "$SS_RECORD_HOME/pull-src/wiki/patterns"
cat > "$SS_RECORD_HOME/pull-src/wiki/concepts/New Pattern.md" <<'MD'
---
title: New Pattern
updated: 2026-02-02
---
# New Pattern
MD
cat > "$SS_RECORD_HOME/pull-src/wiki/patterns/Fresh Pattern.md" <<'MD'
---
title: Fresh Pattern
updated: 2026-02-02
---
# Fresh Pattern
MD
P="$SS_RECORD_HOME/pull-dest"
mkdir -p "$P/wiki/concepts" "$P/wiki/patterns"
printf '# Vault\n' > "$P/GEMINI.md"
cat > "$P/wiki/concepts/New Pattern.md" <<'MD'
---
title: New Pattern
updated: 2026-01-01
---
# Older Local Copy
MD
cat > "$P/index.md" <<'MD'
# Vault Index

## 🔬 Core Concepts & Frameworks
MD
cat > "$P/log.md" <<'MD'
# Vault Log
MD

# An empty existing vault and a nested start path for find_vault_root.
mkdir -p "$SS_RECORD_HOME/empty-vault" "$SS_RECORD_HOME/nested/a/b"

# A real (empty) git repository for the branch-name validation paths.
G="$SS_RECORD_HOME/gitrepo"
mkdir -p "$G/wiki/concepts"
git -C "$G" init -q

cd "$REPO" || return 1
