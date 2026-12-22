# Lesson bundle: find-an-archive-s-own-commit-when-a-squash-copied-the-same-bytes

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Find an archive's own commit when a squash copied the same bytes
- **Kind**: BugFix
- **Specs**: change
- **Paths**: src/change/consider_accepted_evidence_anchor.rs, src/change_tests/fast_archived_reads.rs, specs/change/, changelog.d/
- **Acceptance**: An archive whose bytes reached main by both a squash and a merge of its own branch authenticates against the commit on its own branch.
- **Acceptance**: An archive that only a squash carried still authenticates as before.
- **Acceptance**: Changed archive bytes are still refused.

## Evidence

- Verification commit: `c75555e121108e3fd75b2c9101debd3fa31cb06e`
- Base commit: `6c92c95b2866fe5d34c3db39c892fcca2dba6e37`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

Takes over PR #1169 by 0xGaspar, whose commit is kept with its author. On main at d00f4913 its test fails with "Git
path simplification lost the genuine original archive introduction", and it passes with the fix. PR #1169 was blocked
because it had no change record and reused plane z=2 in `change.3md`.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-archive-ancestry-001 | `archive_introduction_lookup_keeps_treesame_side_branch` failed on main at d00f4913 and passes with the fix. The existing squash-only and changed-bytes archive tests still pass. |

The full suite passed before the latest main was merged in: 4,225 of 4,225 tests, with 2 skipped. The archive tests and clippy were run again afterwards.

## Where these lessons go

- `specs/change/change.3md`
