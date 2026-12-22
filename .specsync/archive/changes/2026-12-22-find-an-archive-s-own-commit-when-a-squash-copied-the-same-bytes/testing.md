---
change: find-an-archive-s-own-commit-when-a-squash-copied-the-same-bytes
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-archive-ancestry-001 | `archive_introduction_lookup_keeps_treesame_side_branch` failed on main at d00f4913 and passes with the fix. The existing squash-only and changed-bytes archive tests still pass. |

The full suite passed before the latest main was merged in: 4,225 of 4,225 tests, with 2 skipped. The archive tests and clippy were run again afterwards.
