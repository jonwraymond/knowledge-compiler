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
# vault-lint-rs.
#
#   . rust/vault-lint-rs/record-env.sh
#
# The fixture lives under the synthetic HOME and is rebuilt before each run.
# Absolute fixture paths are baked into `inputs.jsonl`; re-record after moving
# the checkout.
REPO="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PARENT="$(dirname "$REPO")"

export VL_RECORD_HOME="${VL_RECORD_HOME:-$PARENT/vl-record-home}"
mkdir -p "$VL_RECORD_HOME"

# Preserve the real rust toolchain homes while isolating HOME.
: "${RUSTUP_HOME:=${HOME}/.rustup}"
: "${CARGO_HOME:=${HOME}/.cargo}"
export RUSTUP_HOME CARGO_HOME

export HOME="$VL_RECORD_HOME"
export TMPDIR="${VL_RECORD_TMPDIR:-$PARENT/tmp-engineer}"
mkdir -p "$TMPDIR"
export USER="record-user"
export LOGNAME="record-user"

if [ -d "$PARENT/venv/bin" ]; then
    export PATH="$PARENT/venv/bin:$PATH"
fi

unset OBSIDIAN_VAULT_PATH KC_VAULT_PATH PLUGIN_DATA KC_DATA_DIR XDG_STATE_HOME \
    XDG_DATA_HOME XDG_CACHE_HOME

rm -rf "$VL_RECORD_HOME"/vault-* "$VL_RECORD_HOME"/out-* \
    "$VL_RECORD_HOME"/empty-vault "$VL_RECORD_HOME"/no-wiki \
    "$VL_RECORD_HOME"/manifest-*.json "$VL_RECORD_HOME"/cwd
mkdir -p "$VL_RECORD_HOME/cwd" "$VL_RECORD_HOME/empty-vault" \
    "$VL_RECORD_HOME/no-wiki"

V="$VL_RECORD_HOME/vault-base"
mkdir -p "$V/wiki/concepts" "$V/wiki/patterns" "$V/wiki/entities" \
    "$V/wiki/synthesis" "$V/wiki/sources" "$V/raw" "$V/archive"
cat > "$V/index.md" <<'MD'
---
okf_version: "0.3"
title: Fixture Vault
description: Lint fixture vault.
---
# Fixture Vault

- [[Clean Note]]
- [[Release Pattern]]
- [[Entities Note]]
MD
cat > "$V/log.md" <<'MD'
---
title: Legacy Log
---
# Audit Log

## [2026-01-01] init | Repository Initialized
- **Fact**: Initial state.

## 2026-02-01
- Second entry.
MD
cat > "$V/GEMINI.md" <<'MD'
# Instructions

Do not lint-fix this file.
MD
cat > "$V/wiki/concepts/Clean Note.md" <<'MD'
---
title: "Clean Note"
type: concept
status: stable
updated: 2026-01-01
tags:
  - architecture
---
# Clean Note

Links to [[Release Pattern]] and [Other](../patterns/Release Pattern.md).

```bash
[[Not A Link]]
```
MD
cat > "$V/wiki/patterns/Release Pattern.md" <<'MD'
---
title: "Release Pattern"
type: pattern
status: stable
updated: 2026-01-02
aliases: [RP, "Release Playbook"]
tags:
  - release
  - deployment
sources:
  - id: s1
    resource: raw/note.md
---
# Release Pattern

Deployment checklist with AcmeCorp mention and footnote[^s1].

| Col | Value |
| --- | --- |
| A | [[Broken\|Pipe Target]] |

> [!NOTE]
> Callout body.

<!-- hidden comment -->
MD
cat > "$V/wiki/concepts/Broken Link Note.md" <<'MD'
---
title: "Broken Link Note"
type: concept
status: draft
---
# Broken Link Note

See [[Missing Page]] and [[Another Missing]].

Mentions Release Pattern in plain prose.
MD
cat > "$V/wiki/concepts/No Frontmatter.md" <<'MD'
# No Frontmatter

Plain prose without YAML.
MD
cat > "$V/wiki/entities/Entities Note.md" <<'MD'
---
title: "Entities Note"
type: entity
status: deprecated
stale_after: 2020-01-01
---
# Entities Note

Deprecated entity.
MD
cat > "$V/wiki/synthesis/Synthesis One.md" <<'MD'
---
title: "Synthesis One"
type: synthesis
status: stable
generated:
  at: 2026-01-01
sources:
  - resource: wiki/patterns/Release Pattern.md
---
# Synthesis One

Synthesizes [[Release Pattern]].
MD
cat > "$V/wiki/sources/Source One.md" <<'MD'
---
title: "Source One"
type: source
---
# Source One

Source summary.
MD
cat > "$V/raw/note.md" <<'MD'
# Raw Note

Raw evidence with [[Missing Raw Link]].
MD
cat > "$V/archive/old.md" <<'MD'
# Old Archive

Archived content.
MD

# Copies for the mutating operations.
cp -a "$V" "$VL_RECORD_HOME/vault-approve"
cp -a "$V" "$VL_RECORD_HOME/vault-apply"
cp -a "$V" "$VL_RECORD_HOME/vault-convert"
cp -a "$V" "$VL_RECORD_HOME/vault-migrate"
cp -a "$V" "$VL_RECORD_HOME/vault-fix-sources"
cp -a "$V" "$VL_RECORD_HOME/vault-fix-v03"
cp -a "$V" "$VL_RECORD_HOME/vault-fix-portable"

# Additional vault with richer wiki layouts for sub-index creation.
W="$VL_RECORD_HOME/vault-migrate/wiki"
cat > "$W/concepts/Extra Concept.md" <<'MD'
---
title: "Extra Concept"
type: concept
description: A concept for the sub-index.
---
# Extra Concept

Body.
MD
cat > "$W/patterns/Bare Pattern.md" <<'MD'
---
title: "Bare Pattern"
type: pattern
aliases: []
---
# Bare Pattern

Body.
MD
cat > "$W/synthesis/Stale Synthesis.md" <<'MD'
---
title: "Stale Synthesis"
type: synthesis
generated:
  at: 2026-01-01
---
# Stale Synthesis

Old.
MD

# Approved dedup manifest for vault-apply: merge the copy pattern into the base one.
python3 - "$VL_RECORD_HOME" <<'PY'
import hashlib, json, sys
from pathlib import Path
home = Path(sys.argv[1])
root = home / "vault-apply"
keep = "wiki/patterns/Release Pattern.md"
merge = "wiki/concepts/Broken Link Note.md"
# Use a same-title pair added just for the manifest.
dup_dir = root / "wiki/concepts"
dup = dup_dir / "Release Pattern.md"
dup.write_text("---\ntitle: \"Release Pattern\"\ntype: concept\nstatus: draft\n---\n# Release Pattern Duplicate\n\nSee [[Release Pattern]].\n")
keep_p = root / keep
keep_b = keep_p.read_bytes()
merge_b = dup.read_bytes()
manifest = {
    "version": "1.0",
    "vault_path": str(root),
    "proposals": [
        {
            "id": "dedup-001",
            "keep_target": keep,
            "merge_source": "wiki/concepts/Release Pattern.md",
            "reason": "normalized_stem_or_title_collision",
            "similarity": 1.0,
            "approved": True,
            "keep_sha256": hashlib.sha256(keep_b).hexdigest(),
            "merge_sha256": hashlib.sha256(merge_b).hexdigest(),
        }
    ],
}
(home / "manifest-approved.json").write_text(json.dumps(manifest, indent=2) + "\n")
manifest_false = dict(manifest)
manifest_false["proposals"] = [dict(manifest["proposals"][0], approved=False)]
(home / "manifest-not-approved.json").write_text(json.dumps(manifest_false, indent=2) + "\n")
# Manifest whose CAS digest no longer matches.
manifest_bad = dict(manifest)
manifest_bad["proposals"] = [dict(manifest["proposals"][0], keep_sha256="0" * 64)]
(home / "manifest-bad-sha.json").write_text(json.dumps(manifest_bad, indent=2) + "\n")
PY

cd "$REPO" || return 1
