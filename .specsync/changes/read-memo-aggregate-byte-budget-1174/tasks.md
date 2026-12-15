---
change: read-memo-aggregate-byte-budget-1174
artifact: tasks
---

# Tasks

- [x] Red-first unit pins for the aggregate budget (stop-memoising, live fallback, published slots keep serving, exact accounting)
- [x] Implement the budget in src/util.rs memo claim/publish paths
- [x] fmt + clippy clean; full suite cargo test --release all targets (pinned 1.89.0 toolchain binary, --skip fsmonitor, git-signing workaround)
- [x] specsync change check <id> --commit

The implementation review, ship, CI, the push and the merge are human-gated and happen
after verification; per the 2026-10-31 lesson they are plain text, not checkboxes.
