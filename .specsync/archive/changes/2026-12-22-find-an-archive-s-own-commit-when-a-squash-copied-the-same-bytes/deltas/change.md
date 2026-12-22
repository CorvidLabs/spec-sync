---
change: find-an-archive-s-own-commit-when-a-squash-copied-the-same-bytes
artifact: delta
module: change
---

## ADDED

### REQUIREMENT REQ-change-archive-ancestry-001

When Git history adds the same archived package in more than one commit, the archive-introduction lookup SHALL find every one of those commits, including one on a merged branch whose bytes the first parent already carried. When identical accepted evidence is found at more than one commit, authentication SHALL prefer a commit descended from the change's scope base. When no such commit is found, it SHALL authenticate as it did before. The commits found this way SHALL count toward the existing history bound.

Acceptance Criteria

- An archive squashed onto `main`, whose own branch is then merged, authenticates against the commit on its own branch.
- An archive that only a squash carried still authenticates against the squash.
- Changed archive bytes are still refused, and no archived record is rewritten.
