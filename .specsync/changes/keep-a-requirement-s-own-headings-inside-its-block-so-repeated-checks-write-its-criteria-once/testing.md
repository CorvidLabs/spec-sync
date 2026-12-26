---
change: keep-a-requirement-s-own-headings-inside-its-block-so-repeated-checks-write-its-criteria-once
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-declared-heading-block-001 | `src/change_tests/declared_heading_block_end.rs`. Six of its first seven tests failed on main at 42016d23 and pass with the fix; the seventh guards what must not change. Three more cover changes approved by an earlier version and criteria somebody adds after approval. |

## Tried on the reported case

CorvidLabs/glyph at a1ce061 holds 36 criteria headings for three requirements. Each `change check` with 6.6.0 adds three
more. One check with this change brings them to 3, a second leaves them at 3, and no new approval is asked for.
