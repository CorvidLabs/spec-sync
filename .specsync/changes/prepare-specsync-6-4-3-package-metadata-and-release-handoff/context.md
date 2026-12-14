---
change: prepare-specsync-6-4-3-package-metadata-and-release-handoff
artifact: context
---

# Context

Main already contains the check speedup (#1172) and the frontmatter memo bound (#1175, #1176). `CHANGELOG.md` on `origin/main` did not name them, and Cargo was still 6.4.2. Pull request 1177 moved those notes into a 6.4.3 section and pinned the candidate examples. The lifecycle gate then failed `specsync change audit --strict` because those paths were not covered by a change.

The published Action default stays 6.4.2 until the 6.4.3 binary exists. An annotated `v6.4.3-rc.1` is refused until this commit is an ancestor of `origin/main`. This draft is not pushed: an open change fails the archive job and skips the product lane.
