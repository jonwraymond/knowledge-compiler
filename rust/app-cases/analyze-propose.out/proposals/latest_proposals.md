# WikiSkill Diff-Only Evolution Proposals

Review and evaluate with `vault-wikiskill-eval` before editing any `SKILL.md` manually.

## prop-001-transcript (`tool-error-guardrail`, count=1)
- **Proposed Guardrail**: Before calling `transcript`, validate inputs and pre-check error conditions (observed trigger: Encountered error in tool execution).
- **Evidence**:
  - `Encountered error in tool execution`

```diff
--- baseline/SKILL.md
+++ candidate/SKILL.md
@@ -0,0 +1,2 @@
+### Guardrail: `transcript`
+- Before calling `transcript`, validate inputs and pre-check error conditions (observed trigger: Encountered error in tool execution).
```

## prop-002-user-correction (`user-correction-directive`, count=1)
- **Proposed Guardrail**: Enforce user-specified workflow constraint derived from explicit feedback: That failed, use gcloud run deploy instead
- **Evidence**:
  - `That failed, use gcloud run deploy instead`

```diff
--- baseline/SKILL.md
+++ candidate/SKILL.md
@@ -0,0 +1,2 @@
+### Guardrail: User Correction
+- Enforce user-specified workflow constraint derived from explicit feedback: That failed, use gcloud run deploy instead
```
