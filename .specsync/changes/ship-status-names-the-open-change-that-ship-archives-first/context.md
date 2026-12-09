---
change: ship-status-names-the-open-change-that-ship-archives-first
artifact: context
---

# Context

Issue #1164. With several changes open, `change ship` archives them in a fixed order (by state, then by change id) and refuses any other change with the sentence from `pull_request_archive_sentence`. `change ship-status` did not know that order. It could report a later change as ready and name `change ship <later>` as the next step, and `ship` then refused it. Before the review it only warned that other active changes remain, without saying which change has to go first.

The cost is a review. `change review` binds the workspace, so a review recorded for a change that cannot ship yet goes stale as soon as the earlier changes are archived.

Authority for this fix is Leif's 2026-12-09 request to fix #1164. The expected behavior is the one he wrote on the issue. No approval is recorded in his name. Existing criteria SHIP-4.a, SHIP-9.a, and SHIP-10 already say the readiness answer names the one thing holding the change, and that more than one open change is told which one to archive first.

The order already lives in `ordered_archive_id` and `pull_request_archive_sentence` in `src/commands/change.rs`. Ship-status has to use those, not a second ordering.
