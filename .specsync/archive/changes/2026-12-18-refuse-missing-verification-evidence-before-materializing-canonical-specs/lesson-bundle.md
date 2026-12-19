# Lesson bundle: refuse-missing-verification-evidence-before-materializing-canonical-specs

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Refuse missing verification evidence before materializing canonical specs
- **Kind**: BugFix
- **Specs**: change, cmd_change
- **Paths**: src/change/sdd_version.rs, src/commands/change.rs, src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs
- **Acceptance**: Running change check or change check --commit on an approved change missing requirement or semantic acceptance evidence refuses before mutating specs/<module>/requirements.md, creating specs/<module>/history/<id>.md, or flipping canonical_applied/state, while still recording a refused attempt in verification-attempts.json (#1180).

## Evidence

- Verification commit: `773763a09a63bac3409f50671e58c67551aab85a`
- Base commit: `7ebd2534ef8a38e97a7b8850b0fb02f1a434eeb9`
- Verified by: `specsync check --spec change --spec cmd_change`

## From the change's context.md

# Context

Issue #1180: When `specsync change check <id>` or `specsync change check <id> --commit` ran on an approved change whose `testing.md` was missing a `## Requirement evidence` row (or missing semantic acceptance evidence), `check_change_as()` called `materialize_change_deltas_rerunning()` before `verify_change_rerunning()` checked evidence completeness.

As a result, verification refused to start (`error: verification cannot start: no requirement evidence for REQ-...`) *after* mutating `specs/<module>/requirements.md`, creating `specs/<module>/history/<id>.md`, and flipping `canonical_applied = true` / `state = Implementing` in `state.json` and `change.md` — violating Invariant 55 (REQ-change-154).

Fix:
- Extract `ensure_verification_evidence_present()` in `src/change/sdd_version.rs` and run it inside `materialize_change_deltas_inner` (when invoked from `check_change_as` via `materialize_change_deltas_rerunning`) before rebase proposals or canonical spec writes, preserving the `#847` refused-attempt record in `verification-attempts.json`.
- Keep the test-only `materialize_change_deltas` helper bypassing the evidence check so isolated delta-materialization unit tests continue working unchanged.
- In `src/commands/change.rs` (`run_checked_commit`), append a clear note when a pass-1 refusal happens *after* materialization already wrote the canonical spec delta into the working tree.

## From the change's testing.md

# Testing

Regression tests added for #1180:
- `change::tests::change_check_refusing_missing_requirement_evidence_leaves_tree_unmaterialized` (`src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs`)
- `change::tests::change_check_refusing_missing_semantic_acceptance_evidence_leaves_tree_unmaterialized` (`src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs`)
- `commands::change::tests::check_commit_refusing_missing_requirement_evidence_leaves_tree_unmaterialized` (`src/commands/change.rs`)

Verification commands run:
- `cargo fmt --check` — clean
- `cargo clippy --bin specsync -- -D warnings` — 0 warnings
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --bin specsync commands::change::` — 69 passed, 0 failed
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --bin specsync change::tests::` — 1105 passed, 0 failed, 2 ignored
- `cargo run --quiet -- check --strict --require-coverage 100 --force` — 62/62 specs passed, 100% file & LOC coverage

## Where these lessons go

- `specs/change/change.3md`
- `specs/cmd_change/cmd_change.3md`
