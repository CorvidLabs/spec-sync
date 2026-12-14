---
change: read-memo-aggregate-byte-budget-1174
artifact: requirements
---

# Requirements

Adds REQ-util-012 to specs/util/requirements.md (see deltas/util.md): the run-scoped read
memo stops memoising past an aggregate byte budget; published slots keep serving, so the
span's one-view guarantee holds for already-published paths. No existing requirement is
modified; the fast-path invariants (decline-on-uncertainty, one-published-view-per-path)
are untouched.
