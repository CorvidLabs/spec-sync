---
change: ship-status-coverage-selects-the-audit-base-policy-so-the-two-gates-agree
artifact: testing
---

# Testing

All tests drive the real `specsync` binary against a temporary git project in `tests/cmd_change.rs` (the file that already carries the REQ-cmd-change-049 integration test), mirroring the existing harness: `project()`, `answer_interview()`, `write_artifacts()`, full lifecycle to review, then `change audit --strict` and `--json change ship-status` against the same delivery.

Three focused tests for the scenarios the review threads name:

1. `ship_status_coverage_follows_the_base_policy_when_the_delivery_disables_sdd` — base policy enabled with coverage required; the delivery commits `.specsync/sdd.json` with `enabled: false` plus an uncovered `docs/NOTES.md`. Asserts audit exits 1 with its uncovered-meaningful-paths sentence, and ship-status reports the same coverage sentence as a blocker with `ready_to_finalize: false` and exit 1. Fails before the fix (ship-status reported ready), passes after.
2. `ship_status_coverage_follows_the_base_policy_when_the_delivery_turns_off_requirement` — base required coverage; the delivery commits `require_change_for_meaningful_files: false` with another meaningful path uncovered. Same assertions: audit rejects, ship-status must NOT report ready. Fails before the fix, passes after.
3. `ship_status_coverage_is_unchanged_when_base_and_delivery_policies_match` — identical policies at base and delivery with one uncovered meaningful path: audit and ship-status both reject with the same sentence, and ship-status exits 1. Behavior unchanged by the fix (passes before and after; guards the match case).

Each test also confirms the old input still reads correctly: the existing `ship_status_names_uncovered_meaningful_paths_as_a_blocker_and_exits_1` test (matching policies, uncovered path, then rescoped to ready) must keep passing untouched.

Checks run: the focused tests, the full integration suite (833-test baseline), the bin suite, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`, all on the pinned toolchain.
