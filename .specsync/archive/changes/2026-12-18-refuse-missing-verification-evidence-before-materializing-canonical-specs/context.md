---
change: refuse-missing-verification-evidence-before-materializing-canonical-specs
artifact: context
---

# Context

Issue #1180: When `specsync change check <id>` or `specsync change check <id> --commit` ran on an approved change whose `testing.md` was missing a `## Requirement evidence` row (or missing semantic acceptance evidence), `check_change_as()` called `materialize_change_deltas_rerunning()` before `verify_change_rerunning()` checked evidence completeness.

As a result, verification refused to start (`error: verification cannot start: no requirement evidence for REQ-...`) *after* mutating `specs/<module>/requirements.md`, creating `specs/<module>/history/<id>.md`, and flipping `canonical_applied = true` / `state = Implementing` in `state.json` and `change.md` — violating Invariant 55 (REQ-change-154).

Fix:
- Extract `ensure_verification_evidence_present()` in `src/change/sdd_version.rs` and run it inside `materialize_change_deltas_inner` (when invoked from `check_change_as` via `materialize_change_deltas_rerunning`) before rebase proposals or canonical spec writes, preserving the `#847` refused-attempt record in `verification-attempts.json`.
- Keep the test-only `materialize_change_deltas` helper bypassing the evidence check so isolated delta-materialization unit tests continue working unchanged.
- In `src/commands/change.rs` (`run_checked_commit`), append a clear note when a pass-1 refusal happens *after* materialization already wrote the canonical spec delta into the working tree.
