---
change: ship-status-names-the-open-change-that-ship-archives-first
artifact: delta
module: cmd_change
---

## ADDED

### REQUIREMENT REQ-cmd-change-046

When `change ship <id>` would refuse because another open change has to be archived first, `change ship-status <id>` SHALL list that refusal's sentence as a blocker and SHALL exit 1. The sentence SHALL be the one `change ship` prints, naming the change to archive first and the one command. `ready_to_finalize` SHALL be false while the blocker holds. This SHALL hold before a review is recorded for the change that cannot ship yet. The `Next:` line SHALL name that same command, so it points at the earlier change, and SHALL NOT name `change ship` or `change review` for the change that cannot ship yet. A change that is the one to archive first, and an archived or retired change, SHALL NOT gain this blocker (#1164).

#### Acceptance Criteria

- Two open changes, the later one checked with `--commit` and not yet reviewed: `change ship-status <later>` exits 1, a blocker equals the sentence `change ship <later> --dry-run` prints, and `Next:` names the earlier change rather than `change review <later>`.
- After that review is recorded and the later change would otherwise be ready to finalize, `change ship-status <later>` still exits 1, `ready_to_finalize` is false, the blocker is still that sentence, and `Next:` still names the earlier change rather than `change ship <later>`.
- `change ship-status` of the change that has to be archived first does not list that sentence as a blocker.
