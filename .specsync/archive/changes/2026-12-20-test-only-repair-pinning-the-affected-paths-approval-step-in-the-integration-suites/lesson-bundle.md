# Lesson bundle: test-only-repair-pinning-the-affected-paths-approval-step-in-the-integration-suites

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Test-only repair pinning the affected_paths approval step in the integration suites
- **Kind**: BugFix
- **Specs**: change
- **Paths**: tests/integration/approve_dry_run.rs, tests/integration/change.rs, tests/integration/comment.rs, tests/integration/doctor.rs, tests/integration/stale_input_refusals.rs
- **Acceptance**: The 21 formerly failing integration tests pass: the CHECKS pin holds 14 entries with affected_paths after definition, every no-spec-change fixture declares paths that exist as files, and the full integration suite runs 830 passed / 0 failed on the pinned toolchain.

## Evidence

- Verification commit: `ea512fd108b3a7d075d3491df52b1fc998642adf`
- Base commit: `3c79d197c35333561ba01b371d6716e5b376eaf9`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

PR #1199 (fix-1190, shipped and archived on this branch) added `ApprovalStep::AffectedPaths`
to the approval step list. The integration suites still pinned the old 13-step shape in
several `CHECKS`-style constants, and several `--no-spec-change` fixtures declared affected
paths that did not exist as files, so 21 integration tests failed on CI after the ship.

Noticed by the orchestrator's CI sweep on 2026-12-20; repaired by the w-1190d worker in
commit 3c79d197 (test-only, 5 files, +76/−2, production untouched) and verified locally:
integration 830/0, bin specsync 3383/0/2 ignored, fmt clean, on the pinned 1.89.0 toolchain.

The repair commit itself then tripped the CI coverage audit (`change audit --strict`):
its 5 test files differ from `origin/main` but are covered by no change — fix-1190's
archive predates them and does not declare them. This change provides that coverage.
Archives are append-only history, so extending fix-1190's recorded paths was not an option.

Constraints: test-only; no spec text changes; no public behavior change; the pinned
lesson (any ApprovalStep list change must update every pinned step-list test in the same
PR) is recorded in the PR #1199 root-cause comment.

## From the change's design.md

# Design

No product design: the code already landed in 3c79d197 before this coverage workspace
existed. The design is the repair's shape, recorded here for the audit trail:

- `CHECKS` pin in `tests/integration/approve_dry_run.rs` grows 13→14 with
  `affected_paths` after `definition` (approval order, matching `change approve`).
- Fixtures across `change.rs`, `comment.rs`, `doctor.rs` and `stale_input_refusals.rs`
  create the files their changes declare, so the ownership check sees real paths.
- The one fixture that used a production source path as the vehicle for a
  `--no-spec-change` change moves to a docs path: `--no-spec-change` cannot own
  production source once the path is real (ownership resolves only against declared specs).

## From the change's testing.md

# Testing

The change IS the tests; verification is the suite itself:

- `cargo test --locked --test integration` — 830 passed / 0 failed (pinned 1.89.0
  toolchain, `GIT_CONFIG_COUNT` gpgsign override; run twice by the worker, once by the
  orchestrator).
- `cargo test --locked --bin specsync` — 3383 passed / 0 failed / 2 ignored.
- `cargo fmt --check` — clean.
- The 21 formerly failing tests all pass; red-first evidence was the CI run on 63137f29
  (21 FAILED, e.g. tests/integration/approve_dry_run.rs:571).

## Where these lessons go

- `specs/change/change.3md`
