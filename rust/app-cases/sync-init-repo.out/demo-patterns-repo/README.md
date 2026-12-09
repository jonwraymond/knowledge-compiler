# Shared Architecture & OKF Patterns (`shared-okf-patterns`)

[![OKF v0.2 Compliant](https://img.shields.io/badge/Schema-OKF%20v0.2-blue)](https://github.com/GoogleCloudPlatform/knowledge-compiler)
[![License](https://img.shields.io/badge/License-Apache%202.0-green.svg)](LICENSE)

A curated catalog of enterprise cloud architecture patterns, autonomous agent frameworks, and engineering invariants.

---

## 📚 Pattern Catalog

### 🔬 Core Concepts (`wiki/concepts/`)
- Architecture patterns for multi-agent systems, A2A communication, FinOps, security shift-left, and context engineering.

### 🛠 Invariants & Diagnostic Patterns (`wiki/patterns/`)
- Engineering invariants, process guards, and robust operational techniques discovered during real-world deployments.

---

## 🔄 How to Share and Pull Patterns

Using the `knowledge-compiler` CLI or skills:

```bash
# Audit local concepts and check readiness for sharing
sync-patterns audit

# Share a pattern to shared-okf-patterns
sync-patterns share "wiki/concepts/A2A Protocol & Agent Interoperability.md"

# Pull latest shared patterns into your personal vault
sync-patterns pull
```
