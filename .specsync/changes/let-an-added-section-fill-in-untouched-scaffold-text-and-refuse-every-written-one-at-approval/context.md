---
change: let-an-added-section-fill-in-untouched-scaffold-text-and-refuse-every-written-one-at-approval
artifact: context
---

# Context

Issue #1198, seen in CorvidLabs/glyph on 2026-12-19. `specsync scaffold` writes every required section as template text,
and a spec without those sections fails validation. A new module's contract is naturally written as `## ADDED` sections,
and each of those met a block that was already there: `cannot add existing block`. The refusal came from `change check`,
so a person had already approved the delta, and it named one section per run. Changing the heading to `## MODIFIED`
changed the approved delta and needed a new approval.

A comment on the issue says an implementation of the same idea sits uncommitted in a local clone on a branch named
`fix/1198`. This change was written without seeing it.
