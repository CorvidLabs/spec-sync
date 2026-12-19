---
change: fix-1184-zero-changes
artifact: requirements
---

# Requirements

The Archive gate SHALL report a pull request that holds no SpecSync change workspace with its own sentence — "No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine." — and SHALL exit 0, instead of the all-archived sentence that reads as if the pull request carried changes and they were archived. The sentence `.github/scripts/archive-readiness.sh` prints and the sentence `pull_request_archive_sentence` in `src/commands/change.rs` returns for the zero-workspace case SHALL be word for word the same. `change pr` and `change ship` SHALL keep reading that sentence as ready.

The canonical wording is REQ-cmd-change-047 in `deltas/cmd_change.md`.
