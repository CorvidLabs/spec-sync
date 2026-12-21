# Lesson bundle: ship-status-coverage-selects-the-audit-base-policy-so-the-two-gates-agree

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Ship-status coverage selects the audit base policy so the two gates agree
- **Kind**: BugFix
- **Specs**: cmd_change, change
- **Paths**: src/change/validate_loaded_change.rs, src/change/historical_definition_digest_matches.rs, tests/cmd_change.rs
- **Acceptance**: When a delivery disables SDD or turns off require_change_for_meaningful_files after the comparison-base policy required coverage, change ship-status reports the same meaningful-paths coverage blocker as change audit --strict instead of ready_to_finalize; when base and delivery policies match, readiness behavior is unchanged.

## Evidence

- Verification commit: `28bb295b82f38245ba935315e1e842a49ad6d837`
- Base commit: `5cb1f65c0b41d0b2d0c0d5a810200d2e72c78723`
- Verified by: `specsync check --spec change --spec cmd_change`

## From the change's context.md

# Context

Three unresolved codex P2 review threads on PR #1199 (`src/change/validate_loaded_change.rs`) name one root inconsistency: `meaningful_paths_coverage_blocker` — the shared meaningful-paths coverage comparison that `change ship-status` runs (REQ-cmd-change-049) — reads only the CURRENT SDD policy (`.specsync/sdd.json` in the working tree), while `change audit --strict` selects the BASE policy: the policy at the comparison base when the delivery disables SDD or turns off `require_change_for_meaningful_files` after the base required coverage (`check_project_with_command_output` in `src/change/historical_definition_digest_matches.rs`, via `policy_at_comparison_base`).

So a delivery that flips the policy can report `ready_to_finalize: true` from ship-status while `change audit --strict` rejects the same delivery with audit's uncovered-meaningful-paths sentence. Confirmed pre-fix with the built binary against a temporary git project: with the delivery committing `enabled: false` (or `require_change_for_meaningful_files: false`) plus an uncovered `docs/NOTES.md`, audit exits 1 naming the uncovered paths while ship-status exits 0 with `ready_to_finalize: true`.

Constraints already in the codebase:

- REQ-cmd-change-049: ship-status must run the very comparison audit runs, through the one shared implementation, so readiness and audit can never disagree about coverage.
- The #1149 rule (Codex): a branch does not leave the comparison by disabling or deleting its own policy — `policy_at_comparison_base` and `sdd_enabled_here_or_at_comparison_base` already encode it for `check --strict` and audit.
- The fix must reuse audit's base-policy logic, not duplicate it: the policy selection moves into one shared helper that both gates call.
- The ship-status blocker sentence and its wording pins stay byte-identical; only the policy selection changes.
- The change workspace is `--no-spec-change`: only private helpers and one shared function change; no public API export changes, so no spec text changes.

Ruled out: teaching only `meaningful_paths_coverage_blocker` to read the base policy inline — that would duplicate audit's selection a second time, the exact drift class the threads report.

## From the change's testing.md

# Testing

All tests drive the real `specsync` binary against a temporary git project in `tests/cmd_change.rs` (the file that already carries the REQ-cmd-change-049 integration test), mirroring the existing harness: `project()`, `answer_interview()`, `write_artifacts()`, full lifecycle to review, then `change audit --strict` and `--json change ship-status` against the same delivery.

Three focused tests for the scenarios the review threads name:

1. `ship_status_coverage_follows_the_base_policy_when_the_delivery_disables_sdd` — base policy enabled with coverage required; the delivery commits `.specsync/sdd.json` with `enabled: false` plus an uncovered `docs/NOTES.md`. Asserts audit exits 1 with its uncovered-meaningful-paths sentence, and ship-status reports the same coverage sentence as a blocker with `ready_to_finalize: false` and exit 1. Fails before the fix (ship-status reported ready), passes after.
2. `ship_status_coverage_follows_the_base_policy_when_the_delivery_turns_off_requirement` — base required coverage; the delivery commits `require_change_for_meaningful_files: false` with another meaningful path uncovered. Same assertions: audit rejects, ship-status must NOT report ready. Fails before the fix, passes after.
3. `ship_status_coverage_is_unchanged_when_base_and_delivery_policies_match` — identical policies at base and delivery with one uncovered meaningful path: audit and ship-status both reject with the same sentence, and ship-status exits 1. Behavior unchanged by the fix (passes before and after; guards the match case).

Each test also confirms the old input still reads correctly: the existing `ship_status_names_uncovered_meaningful_paths_as_a_blocker_and_exits_1` test (matching policies, uncovered path, then rescoped to ready) must keep passing untouched.

Checks run: the focused tests, the full integration suite (833-test baseline), the bin suite, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`, all on the pinned toolchain.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
- `specs/change/change.3md`
