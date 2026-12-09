# Vault Schema & Knowledge Compiler Protocol (GEMINI.md)

Welcome to the **Knowledge Compiler** vault. This repository is maintained collaboratively where **Obsidian is the IDE, the LLM is the maintenance programmer, and the markdown wiki is the persistent codebase**.

This vault follows the open standard defined by the **Open Knowledge Format (OKF v0.3)** and Andrej Karpathy's compiled LLM-wiki paradigm.

---

## 🏛 Architecture & Layering

1. **`raw/` (Raw Sources)**:
   - Immutable source materials (clipped web articles, papers, transcripts, PDFs, raw notes).
   - The LLM reads from these files as the source of truth, but **never modifies them**.
   - `raw/assets/`: Downloaded local images, diagrams, and attachments.

2. **`wiki/` (Persistent Knowledge Base)**:
   - Structured, interlinked markdown pages completely maintained by the LLM.
   - `wiki/sources/`: Distilled summaries of ingested sources with key takeaways, quotes, and metadata.
   - `wiki/entities/`: Entity dossiers (people, organizations, platforms, products, tools).
   - `wiki/concepts/`: Topic/concept deep-dives, theories, architectural patterns.
   - `wiki/synthesis/`: Cross-cutting analyses, comparisons, thesis documents, and durable query answers.

3. **Navigation & Audit**:
   - `index.md`: Content-oriented master index declaring `okf_version: "0.3"` and categorizing all wiki pages with one-line summaries (supporting progressive disclosure).
   - `log.md`: Chronological audit log (no frontmatter, `## YYYY-MM-DD` date headings newest-first per OKF v0.3 §9) tracking all vault operations (`ingest`, `query`, `lint`, `refactor`).

---

## 📐 Note Formatting & OKF v0.3 Metadata Standard

Every note created in `wiki/` must include YAML frontmatter compliant with **OKF v0.3**:

```yaml
---
title: "Note Title"
type: entity | concept | source-summary | synthesis
description: "One-sentence summary of this concept."
created: "YYYY-MM-DD"
updated: "YYYY-MM-DD"
tags:
  - domain/topic
status: stable # draft | stable | deprecated (add superseded_by: "/wiki/..." when deprecated)
sources:
  - id: source-slug
    resource: "/raw/source.md"
generated: { by: knowledge-compiler/gemini-pro, at: YYYY-MM-DDTHH:MM:SSZ }
aliases: []
---
```

> **Trust-Tier Integrity (OKF v0.3 §5.3)**: Omit `verified:` on agent-authored notes until explicit human review (`vault-lint --approve-human <note>`). Only verification events with `verified[].at >= generated.at` confer `human-reviewed` or `machine-confirmed` trust.

### Linking Rules
- Prefer standard **OKF v0.3 relative Markdown links** (`[Label](../concepts/Target%20Name.md)`) for cross-tool portability across generic OKF consumers, GitHub, and Obsidian. Obsidian `[[wikilinks]]` remain fully supported and can be converted deterministically via `vault-lint --fix --portable-links`.
- For typed epistemic relationships in frontmatter, use OKF v0.3 §4.1 `x-kc-*` extension keys (`x-kc-corroborates`, `x-kc-complements`, `x-kc-extends`, `x-kc-contradicts`, `x-kc-supersedes`) with bundle-root paths (`"/wiki/concepts/Target.md"`).
- For OKF path fields (`resource`, `sources[].resource`, `superseded_by`, `computation`, `executor.resource`, `attester.resource`), start bundle-root paths with `/` (e.g. `"/raw/deck.pptx"`).
- Ensure reciprocal connections: when note A links to note B as a key dependency/relation, verify note B reflects the relationship.
- **Table Formatting Invariant**: Inside Markdown tables, NEVER escape the pipe character within a wikilink alias (always use `[[Target|Alias]]`, never `[[Target\|Alias]]`). Escaped pipes break Obsidian link graph resolution and vault linters.
