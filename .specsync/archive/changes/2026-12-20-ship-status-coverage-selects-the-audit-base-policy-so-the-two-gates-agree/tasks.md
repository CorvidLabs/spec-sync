---
change: ship-status-coverage-selects-the-audit-base-policy-so-the-two-gates-agree
artifact: tasks
---

# Tasks

- [x] Reproduce the inconsistency pre-fix with the built binary (delivery flips the policy; audit rejects, ship-status reports ready).
- [x] Extract the policy selection audit uses into one shared helper (`governing_policy` next to `policy_at_comparison_base`) and route `check_project_with_command_output` through it, preserving the delivery-policy-coverage side effect and both skip branches byte-for-byte.
- [x] Route `meaningful_paths_coverage_blocker` through the same helper: current policy plus `policy_at_comparison_base`, governed policy decides whether coverage runs; blocker sentence unchanged.
- [x] Add the three focused tests to `tests/cmd_change.rs` (disable, require-off, match).
- [x] Run the focused tests, full integration suite, bin suite, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`; all green.
- [x] Commit locally on `fix/1190-affected-paths-real-paths`; stop at the approval gate — no approve, no review, no ship, nothing recorded.
