# WikiSkill Diff-Only Evolution Proposals

Review and evaluate with `vault-wikiskill-eval` before editing any `SKILL.md` manually.

## prop-001-transcript (`tool-error-guardrail`, count=1)
- **Proposed Guardrail**: Before calling `transcript`, validate inputs and pre-check error conditions (observed trigger: Permission error again with [REDACTED_API_KEY]).
- **Evidence**:
  - `Permission error again with [REDACTED_API_KEY]`

```diff
--- baseline/SKILL.md
+++ candidate/SKILL.md
@@ -0,0 +1,2 @@
+### Guardrail: `transcript`
+- Before calling `transcript`, validate inputs and pre-check error conditions (observed trigger: Permission error again with [REDACTED_API_KEY]).
```

## prop-002-transcript (`tool-error-guardrail`, count=1)
- **Proposed Guardrail**: Before calling `transcript`, validate inputs and pre-check error conditions (observed trigger: Permission error with [REDACTED_API_KEY] and Bearer [REDACTED]).
- **Evidence**:
  - `Permission error with [REDACTED_API_KEY] and Bearer [REDACTED]`

```diff
--- baseline/SKILL.md
+++ candidate/SKILL.md
@@ -0,0 +1,2 @@
+### Guardrail: `transcript`
+- Before calling `transcript`, validate inputs and pre-check error conditions (observed trigger: Permission error with [REDACTED_API_KEY] and Bearer [REDACTED]).
```

## prop-003-user-correction (`user-correction-directive`, count=1)
- **Proposed Guardrail**: Enforce user-specified workflow constraint derived from explicit feedback: No, always use `--json` flag instead of plain text parsing.
- **Evidence**:
  - `No, always use `--json` flag instead of plain text parsing.`

```diff
--- baseline/SKILL.md
+++ candidate/SKILL.md
@@ -0,0 +1,2 @@
+### Guardrail: User Correction
+- Enforce user-specified workflow constraint derived from explicit feedback: No, always use `--json` flag instead of plain text parsing.
```
