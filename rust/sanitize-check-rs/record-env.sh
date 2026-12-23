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
# sanitize-check-rs.
#
#   . rust/sanitize-check-rs/record-env.sh
#
# Why it exists: `scripts/sanitize_check.py` reads a shared pattern repository
# and an optional ObsidianVault (entity discovery, archetypes, private links),
# and `--fix` rewrites files. Every fixture lives under the synthetic HOME and
# is rebuilt before each run. The absolute fixture paths are baked into
# `inputs.jsonl`; re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export SC_RECORD_HOME="${SC_RECORD_HOME:-$PARENT/sc-record-home}"
mkdir -p "$SC_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$SC_RECORD_HOME"
export TMPDIR="${SC_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset PLUGIN_DATA KC_DATA_DIR KC_VAULT_PATH OBSIDIAN_VAULT_PATH XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME

rm -rf "$SC_RECORD_HOME/vault" "$SC_RECORD_HOME/shared-repo" \
    "$SC_RECORD_HOME/scan-repo" "$SC_RECORD_HOME/cwd"
mkdir -p "$SC_RECORD_HOME/cwd"

V="$SC_RECORD_HOME/vault"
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

AcmeCorp uses /home/alice/vault/raw/note.md and links [[wiki/entities/Grand Trunk|GT]].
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
printf 'raw\n' > "$V/raw_note.md"

# Shared pattern repository: valid link targets and a few private links to scan.
R="$SC_RECORD_HOME/shared-repo"
mkdir -p "$R/wiki/concepts" "$R/wiki/patterns" "$R/wiki/entities"
printf '# Shared\n' > "$R/GEMINI.md"
cat > "$R/index.md" <<'MD'
---
okf_version: "0.3"
---
# Master Index

## 🔬 Core Concepts & Frameworks
- Existing.

## 🛠 Invariants & Engineering Patterns
- Existing pattern.
MD
printf '# Operations Log\n\n## 2026-01-01\n- **init** | Repository Initialized.\n' > "$R/log.md"
printf '# Readme\n' > "$R/README.md"
cat > "$R/wiki/concepts/Clean Note.md" <<'MD'
---
title: "Clean Note"
type: concept
status: stable
tags:
  - architecture
created: 2026-01-01
updated: 2026-01-02
---
# Existing
MD
cat > "$R/wiki/patterns/Release Pattern.md" <<'MD'
---
title: "Release Pattern"
type: pattern
status: draft
tags:
  - release
created: 2026-01-01
updated: 2026-01-02
---
# Release Pattern

See [[wiki/entities/Grand Trunk|GT]] and [[wiki/entities/Grand Trunk]].
Also [[wiki/sources/Source One]] and [[wiki/synthesis/Synthesis One]].
Public: [[Cloud Run]] and [[Clean Note]] and [[Missing Public]].
Bare: [[Grand Trunk]] and [[Source One]] and [[Synthesis One]].
Private: [[raw/note]] and [[wiki/skill-impact]] and [[Private Sponsor]].
Table row with escaped pipe: | [[wiki/entities/Grand Trunk\|GT]] | x |
Code: `[[wiki/entities/Grand Trunk]]` and
```
[[wiki/entities/Grand Trunk]]
```
Path /home/bob/x and AcmeCorp and base salary.
MD
cat > "$R/wiki/entities/Grand Trunk.md" <<'MD'
---
title: "Grand Trunk"
type: entity
status: stable
tags:
  - customer
created: 2026-01-01
updated: 2026-01-02
---
# Grand Trunk
MD
cat > "$R/wiki/patterns/Broken Frontmatter.md" <<'MD'
---
title: "Broken"
type: pattern
status: weird
tags: scalar
---
# Broken
MD

# Repository scanned by `scan_markdown_file`/`run_sanitize_check` value checks.
S="$SC_RECORD_HOME/scan-repo"
mkdir -p "$S/wiki/concepts" "$S/wiki/patterns"
printf '# Scan\n' > "$S/GEMINI.md"
cp "$R/wiki/patterns/Release Pattern.md" "$S/wiki/patterns/Release Pattern.md"
cp "$R/wiki/patterns/Broken Frontmatter.md" "$S/wiki/patterns/Broken Frontmatter.md"
cp "$R/wiki/concepts/Clean Note.md" "$S/wiki/concepts/Clean Note.md"

cd "$REPO" || return 1
