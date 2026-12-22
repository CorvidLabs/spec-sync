---
change: find-an-archive-s-own-commit-when-a-squash-copied-the-same-bytes
artifact: context
---

# Context

Takes over PR #1169 by 0xGaspar, whose commit is kept with its author. On main at d00f4913 its test fails with "Git
path simplification lost the genuine original archive introduction", and it passes with the fix. PR #1169 was blocked
because it had no change record and reused plane z=2 in `change.3md`.
