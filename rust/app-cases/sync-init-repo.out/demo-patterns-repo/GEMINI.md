# Shared Architecture & Patterns Protocol (GEMINI.md)

Welcome to the **Shared Architecture & Patterns** repository (`shared-okf-patterns`).
This repository serves as the shared, federated architectural pattern exchange for engineering teams.

---

## 🏛 Privacy & Anonymization Invariants

1. **Air-Gapped Privacy**:
   - Customer-specific dossiers, pricing, deal terms, and internal performance ratings are strictly forbidden in this repository.
   - All contributions MUST be processed and validated via `scripts/sync_patterns.py` from `knowledge-compiler`.

2. **OKF v0.2 Compliance**:
   - All patterns in `wiki/concepts/` and `wiki/patterns/` adhere to the Open Knowledge Format (OKF v0.2) frontmatter standards.
   - Run `vault-lint` before submitting Pull Requests.

3. **Reciprocal Wikilinking**:
   - Ensure all concept references use standard `[[wikilinks]]`.
