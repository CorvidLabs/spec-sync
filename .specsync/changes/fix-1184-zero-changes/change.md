---
id: fix-1184-zero-changes
state: draft
type: bug_fix
base_commit: 83187ad5616f415431900fbaf4ad05621b79999e
---

# Fix-1184-zero-changes

## Intent

Fix #1184: the archive-readiness gate passes a pull request with zero change
workspaces with "All changes are archived. Ready to merge when the other checks
are green.", indistinguishable from a genuinely finished pull request. A pull
request that never carried a change (docs-only, CI-only) must get its own
sentence, and the gate must still pass it. The sentence lives in two places that
stay in step: `.github/scripts/archive-readiness.sh` and
`pull_request_archive_sentence` in `src/commands/change.rs`; both change
together, with a test on each side (CHANGE-18).

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- A pull request with zero change workspaces is reported distinctly by the archive gate: .github/scripts/archive-readiness.sh prints 'No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.' and still exits 0, never the all-archived sentence; pull_request_archive_sentence in src/commands/change.rs returns the same sentence for the zero case, word for word; a Rust test and the shell test both pin it, and change pr / change ship still read the zero-workspace sentence as ready.

## No-spec Rationale

Not applicable
