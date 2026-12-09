---
id: ship-status-names-the-open-change-that-ship-archives-first
state: verifying
type: bug_fix
base_commit: 778a111a7caccd31e0f9fb52f61601828d84f006
---

# Ship-status names the open change that ship archives first

## Intent

Ship-status names the open change that ship archives first

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- With two open changes, ship-status on the one ship refuses exits 1 and names the earlier change with the same sentence ship prints, and its Next line points at that earlier change.
- That blocker is reported before a review is recorded for the change that cannot ship yet.
- The change that has to be archived first does not get that sentence as a blocker.

## No-spec Rationale

Not applicable
