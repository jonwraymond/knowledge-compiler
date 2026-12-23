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
# vault-correct-rs.
#
#   . rust/vault-correct-rs/record-env.sh
#
# Why it exists: `scripts/vault_correct.py` sweeps and rewrites a vault tree
# (authoritative update, restatement refactor, log.md entry) with SHA-256 CAS
# and atomic writes. Every fixture lives under the synthetic HOME and is
# rebuilt before each run. The absolute fixture paths are baked into
# `inputs.jsonl`; re-record after moving the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export VC_RECORD_HOME="${VC_RECORD_HOME:-$PARENT/vc-record-home}"
mkdir -p "$VC_RECORD_HOME"

# rust-anything gate invokes cargo; rustup stores the default toolchain in
# HOME, so preserve the real toolchain home while we override HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$VC_RECORD_HOME"
export TMPDIR="${VC_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset KC_VAULT_PATH OBSIDIAN_VAULT_PATH PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME

rm -rf "$VC_RECORD_HOME/vault" "$VC_RECORD_HOME/missing-vault" \
    "$VC_RECORD_HOME/empty-vault" "$VC_RECORD_HOME/apply"* "$VC_RECORD_HOME/cwd"
mkdir -p "$VC_RECORD_HOME/cwd" "$VC_RECORD_HOME/empty-vault"

V="$VC_RECORD_HOME/vault"
mkdir -p "$V/wiki/entities" "$V/wiki/concepts" "$V/wiki/patterns" "$V/wiki/sources" \
    "$V/raw" "$V/archive" "$V/rules"
printf '# Vault\n' > "$V/GEMINI.md"
printf '# Index\n' > "$V/index.md"
cat > "$V/log.md" <<'MD'
# Operations Log

## [2026-01-01] init | Repository Initialized
- **Fact**: Initial state.
MD
cat > "$V/wiki/entities/Release Pattern.md" <<'MD'
---
title: "Release Pattern"
type: pattern
status: stable
updated: 2020-01-01
tags:
  - release
---
# Release Pattern

The old claim is still in the body.

```bash
old claim inside code
```
MD
cat > "$V/wiki/concepts/Restatement One.md" <<'MD'
---
title: "Restatement One"
type: concept
status: stable
updated: 2020-01-01
---
# Restatement One

This note repeats the old claim in prose.

The old claim also appears with a link [[Clean Note]] and URL https://example.com/old-claim.

> [!NOTE]
> The old claim in a callout.

`old claim in inline code`

```
old claim in fenced code
```
MD
cat > "$V/wiki/concepts/Restatement Code.md" <<'MD'
---
title: "Restatement Code"
type: concept
status: stable
updated: 2020-01-01
---
# Restatement Code

Only inside code:

```text
old claim
```

    old claim indented code
MD
cat > "$V/wiki/concepts/Clean Note.md" <<'MD'
---
title: "Clean Note"
type: concept
status: stable
updated: 2020-01-01
---
# Clean Note

No stale text here.
MD
cat > "$V/wiki/concepts/Unclosed.md" <<'MD'
---
title: "Unclosed"
type: concept
status: stable
updated: 2020-01-01
---
# Unclosed

The old claim is here.

```text
never closed
MD
cat > "$V/wiki/concepts/Historical Dated.md" <<'MD'
---
title: "Historical Dated"
type: concept
status: stable
---
# Historical Dated

The old claim is recorded on 2024-01-02.
MD
cat > "$V/wiki/concepts/Deprecated Note.md" <<'MD'
---
title: "Deprecated Note"
type: concept
status: deprecated
---
# Deprecated Note

The old claim is deprecated.
MD
cat > "$V/wiki/sources/Source One.md" <<'MD'
---
title: "Source One"
type: source
---
# Source One

The old claim came from this source.
MD
cat > "$V/raw/note.md" <<'MD'
# Raw Note

The old claim is raw evidence.
MD
cat > "$V/archive/old.md" <<'MD'
# Old Archive

The old claim is archived.
MD
cat > "$V/rules/rule.md" <<'MD'
# Rule

The old claim is a rule.
MD
cat > "$V/wiki/patterns/Wikilink Body.md" <<'MD'
---
title: "Wikilink Body"
type: pattern
status: stable
updated: 2020-01-01
---
# Wikilink Body

The old claim is inside [[old claim]] and an HTML comment <!-- old claim -->.
MD

# Fresh copies for the --apply cases (each case gets its own vault).
cp -a "$V" "$VC_RECORD_HOME/apply-basic"
cp -a "$V" "$VC_RECORD_HOME/apply-replacement"
cp -a "$V" "$VC_RECORD_HOME/apply-target"
cp -a "$V" "$VC_RECORD_HOME/apply-auto"
cp -a "$V" "$VC_RECORD_HOME/apply-restatement"
cp -a "$V" "$VC_RECORD_HOME/apply-conflict"

cd "$REPO" || return 1
