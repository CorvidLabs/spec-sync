---
change: fix-1193
artifact: requirements
---

# Requirements

## Why

2026-12-19, Jackdaw work (chough 0.6.8 driving SpecSync 6.4.3/6.4.4-rc.1):
after a review was recorded, committing the chough session record
(`session.md`, or any file under `.chough/sessions/`) marked the review
stale, and `specsync change ship` refused. The workaround was to reopen the
review and close it again with nothing changed. Verification staleness
already ignores `.chough/sessions/` (visible in `change status` output);
review staleness should ignore the same set — session bookkeeping is not the
implementation under review. (Issue #1193.)

## Acceptance criteria (observable outcomes)

- AC1: Review recorded on a clean tree, then a commit touching only
  `.chough/sessions/` → ship does not refuse with a stale-review error.
- AC2: The same for `.chough/archive/` and `.chough/bugs/`.
- AC3: A commit touching any file outside the ignore-set still stales the
  review exactly as today.
- AC4: `change status` shows the review ignore-set equal to the
  verification one.

## Out of scope

- Changing what review staleness compares (only the ignore-set changes).
- The `.specsync/sdd.json` warning noise noted as adjacent in the issue.