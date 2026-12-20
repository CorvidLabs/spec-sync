---
change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
artifact: testing
---

# Testing

| Case | Target | Evidence |
|------|--------|----------|
| TC-cmd_change-carried-archive-gets-its-own-sentence | tests/cmd_change.rs + test-archive-readiness.sh | pending |
| TC-cmd_change-genuine-zero-change-keeps-advice | tests/cmd_change.rs | pending |

Red-first required before implementation. Shell+Rust sentence parity asserted in both.
