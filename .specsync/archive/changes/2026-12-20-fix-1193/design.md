---
change: fix-1193
artifact: design
---

# Design

- Single source of truth for the staleness ignore-set: the verification
  check's existing set (`.chough/archive/`, `.chough/bugs/`,
  `.chough/sessions/`) becomes the shared constant the review staleness
  comparison reads. No second list.
- Review staleness semantics otherwise unchanged: any working-tree change
  outside the ignored set stales the review; ship/finalize refuse on a stale
  review exactly as today.
- `change status` prints both ignore-sets from the same constant so equality
  is visible and testable.