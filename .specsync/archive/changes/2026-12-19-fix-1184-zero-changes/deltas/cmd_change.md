---
change: fix-1184-zero-changes
artifact: delta
module: cmd_change
---

## Added

### REQUIREMENT REQ-cmd-change-047

The Archive gate SHALL report a pull request that holds no SpecSync change workspace with its own sentence, "No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.", and SHALL exit 0, instead of the all-archived sentence that reads as if the pull request carried changes and they were archived (#1184). The sentence `.github/scripts/archive-readiness.sh` prints when no change workspace is open, and the sentence `pull_request_archive_sentence` in `src/commands/change.rs` returns for the same case, SHALL be word for word the same. `change pr` and `change ship` SHALL keep reading that sentence as "nothing left to archive" and name their ready next action for it.

#### Acceptance Criteria

- With no change workspace, `.github/scripts/test-archive-readiness.sh` runs the gate and gets the zero-workspace sentence with exit 0, and never the all-archived sentence.
- `pull_request_archive_sentence(&[])` equals the zero-workspace sentence exactly; its Rust test pins the sentence and pins that it contains neither "All changes are archived" nor "not finished".
- An empty `deltas/` husk, which is not an open change, also gets the zero-workspace sentence and exit 0.
- With an open change workspace the gate is unchanged: it still refuses with the "This pull request is not finished..." sentence, exits 1, and names one change and one command.
