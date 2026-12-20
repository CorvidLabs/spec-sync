---
change: fix-1190
artifact: requirements
---

# Requirements

## Why

Twice on 2026-12-19, `affected_paths` was recorded as prose or as paths that
do not exist, and nothing refused it at creation, approval, or verification.
Both failures surfaced at `specsync change audit` — after review, at the gate
that blocks merge/release. One needed an edit to an archived (immutable)
change's state.json plus a repair commit. `change ship-status` said "ready to
finalize" while audit would refuse: the handoff message lied. (Issue #1190.)

## Acceptance criteria (observable outcomes)

- AC1: `change new` with an affected_paths entry that is not an existing
  repo-relative path or an allowed existing directory prefix refuses, quoting
  the entry.
- AC2: `change ready` on a draft with such an entry names a finding quoting
  the entry, before any approval.
- AC3: `change ship-status` runs audit's meaningful-paths coverage comparison
  and reports ready only when coverage passes; uncovered paths are named as a
  blocker with audit's sentence, exit 1.
- AC4: A prose-looking entry (spaces followed by words, semicolons,
  parentheses) draws a warning at approve/check naming the entry.
- AC5: Real paths and allowed directory prefixes keep working unchanged.

## Out of scope

- Editing or re-validating archived (immutable) changes.
- Changing audit's own semantics — ship-status reuses them.