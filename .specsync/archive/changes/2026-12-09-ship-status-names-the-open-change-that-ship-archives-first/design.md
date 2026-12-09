---
change: ship-status-names-the-open-change-that-ship-archives-first
artifact: design
---

# Design

`change ship` already refuses a change that is not `ordered_archive_id` by returning `pull_request_archive_sentence` before it looks at readiness. `change ship-status` asks that same pair.

When the change is still open and is not the one that has to be archived first, the report gains that sentence as a blocker. `ready_to_finalize` stays false because the blocker list is not empty, so the command exits 1. `ship_next`, which the text `Next:` line prints, is `run` plus the command inside the sentence (`specsync change ship <earlier>` when that change can ship, otherwise `specsync change status <earlier>`).

This is computed before a review exists, so the next step is the earlier change rather than `change review` or `change ship` of the one that cannot ship yet. The review stage does not tell the operator to record that review while the hold applies.

An archived or retired change does not gain the blocker: `change ship` on an archived change does not refuse with that sentence. The change that sorts first does not gain it either. A sequence-ledger freeze, an upstream archive, an ownership hold, or a ledger refusal that already names its own way out still leads the next step, as those reports already require. Archive order leads before check, review, or ship of this change.

The sibling warning about finalizing one at a time stays. It does not name the change that has to go first; the blocker does.
