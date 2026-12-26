---
change: keep-a-requirement-s-own-headings-inside-its-block-so-repeated-checks-write-its-criteria-once
artifact: design
---

# Design

`markdown_block_range` takes the item's declared body. A heading at the target level or shallower ends the block unless
the declared body writes the same heading line outside a code fence. A requirement heading always ends it.

Every reader of a block goes through that function: materialization, the already-applied check, validation of ADDED
requirements, the approval-time base digest, the normative-text guard, send-back and the rebase proposal. They all see
the same block, so what is written is read back whole.

Copies an earlier SpecSync left behind repeat the declared heading, so they fall inside the block and the next write
replaces them with one.

## Changes approved by an earlier SpecSync

Their recorded base digested the shorter block, so the shorter reading of the same block still matches it. A block that is
the declared text followed only by repeats of its own criteria is the change's own text, not somebody's edit. Neither
needs another approval, and the next check folds the copies.

## Considered instead

Refuse a `###` heading in a delta body. `deltas.md` already asks authors to use `####` there, but nothing enforced it, and
approved and archived deltas carry such headings, so a refusal would stop work that is already under way.

## Limits

- A REMOVED item has no body, so removing a requirement whose criteria sit under a `###` heading still leaves that
  heading behind.
- Rewriting such a requirement with a body that uses `####` or no heading also leaves the old `###` block behind.
- A recorded base does not say which version recorded it. When the approved text had no criteria and somebody adds some
  under the heading the delta also adds, the shorter reading still matches. The guard against dropped criteria then
  refuses the write if any of them would be lost.
- Copies that differ from the current criteria, because the delta changed between two checks, are not recognized as the
  change's own. The check refuses them as moved text, as it did before.
