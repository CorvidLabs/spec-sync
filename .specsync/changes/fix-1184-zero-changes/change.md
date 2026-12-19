---
id: fix-1184-zero-changes
state: verifying
type: bug_fix
base_commit: 83187ad5616f415431900fbaf4ad05621b79999e
---

# Fix-1184-zero-changes

## Intent

fix-1184-zero-changes

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- A pull request with zero change workspaces is reported distinctly by the archive gate: .github/scripts/archive-readiness.sh prints 'No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.' and still exits 0, never the all-archived sentence; pull_request_archive_sentence in src/commands/change.rs returns the same sentence for the zero case, word for word; a Rust test and the shell test both pin it, and change pr / change ship still read the zero-workspace sentence as ready.

## No-spec Rationale

Not applicable
