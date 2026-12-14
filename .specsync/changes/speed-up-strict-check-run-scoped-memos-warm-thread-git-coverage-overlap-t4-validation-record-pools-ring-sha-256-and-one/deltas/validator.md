---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: delta
module: validator
---

## MODIFIED

### SPEC SECTION Purpose

Core validation engine for spec-sync. It validates specs and companions bidirectionally against
source, compares schema declarations through canonical checked-snapshot identities, computes
non-vacuous retained-capability coverage, and preserves malformed discovery as an inconclusive gate
instead of a false success.
