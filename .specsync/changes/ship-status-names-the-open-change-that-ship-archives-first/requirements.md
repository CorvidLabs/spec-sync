---
change: ship-status-names-the-open-change-that-ship-archives-first
artifact: requirements
---

# Requirements

`change ship-status <id>` SHALL name the change that has to be archived first, with the same sentence `change ship` prints, as a blocker, and SHALL exit 1, before a review is recorded for a change that cannot ship yet. Its `Next:` line SHALL point at that earlier change. `ready_to_finalize` SHALL be false while the blocker holds.

The change that is first in the archive order, and an archived or retired change, SHALL NOT gain this blocker.

The canonical wording is REQ-cmd-change-046 in `deltas/cmd_change.md`.
