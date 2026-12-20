---
spec: cmd_change
---

# Delta: cmd_change

## Added

### REQUIREMENT REQ-cmd-change-050

Review staleness ignores Chough session bookkeeping. The review staleness
check SHALL ignore the same path set that verification staleness ignores:
`.chough/archive/`, `.chough/bugs/` and `.chough/sessions/`. Committing or
modifying files only under those paths after a review is recorded SHALL NOT
mark the review stale, and `change ship` and `change finalize` SHALL proceed
when the reviewed implementation files are untouched. Any file outside the
ignored set keeps marking the review stale exactly as today.

#### Acceptance Criteria

- Record a review on a clean tree, then commit a change only under `.chough/sessions/` (for example a session record or evidence file): `change ship <id>` does not refuse with a stale-review error.
- The same holds for files under `.chough/archive/` and `.chough/bugs/`.
- Committing a file outside the ignored set still marks the review stale and ship refuses, as today.
- `change status` shows the review staleness ignore-set equal to the verification one.

## Modified

None.