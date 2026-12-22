---
id: find-an-archive-s-own-commit-when-a-squash-copied-the-same-bytes
state: verifying
type: bug_fix
base_commit: 6c92c95b2866fe5d34c3db39c892fcca2dba6e37
---

# Find an archive's own commit when a squash copied the same bytes

## Intent

Find an archive's own commit when a squash copied the same bytes

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- An archive whose bytes reached main by both a squash and a merge of its own branch authenticates against the commit on its own branch.
- An archive that only a squash carried still authenticates as before.
- Changed archive bytes are still refused.

## No-spec Rationale

Not applicable
