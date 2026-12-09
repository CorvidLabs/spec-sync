---
change: ship-status-names-the-open-change-that-ship-archives-first
artifact: docs
---

# Docs

`change ship-status <id>` is the readiness report for one change. When another open change has to be archived first, the report names that change with the same sentence `change ship` prints, exits 1, and its Next line points at the earlier change. It does this before a review is recorded, so the next step is not to review a change that cannot ship yet.

The changelog line under Unreleased records the same behavior for readers of CHANGELOG.md.
