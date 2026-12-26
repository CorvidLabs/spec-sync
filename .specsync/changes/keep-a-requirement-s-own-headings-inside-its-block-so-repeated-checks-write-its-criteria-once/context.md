---
change: keep-a-requirement-s-own-headings-inside-its-block-so-repeated-checks-write-its-criteria-once
artifact: context
---

# Context

Issue #1203, seen in CorvidLabs/glyph: `specs/worldgen/requirements.md` grew from 6 to 75 copies of its acceptance
criteria while the delta stayed the same.

The delta bodies there use a `### Acceptance Criteria` heading. A requirement's canonical block ended at the next heading
of level 3 or shallower, so it ended inside the text the item had just written. Every later check then read the block as
not applied, wrote the text and criteria again, and left the old criteria behind it: one more copy for each requirement
on each check. The same short read is why a proposed rebase dropped the criteria. With `#### Acceptance Criteria`, or the
plain `Acceptance Criteria` line, it never happened.

A comment on the issue says a partial fix sits uncommitted in a local clone on a branch named
`fix/1203-ac-materialize-idempotent`. This change was written without seeing it.
