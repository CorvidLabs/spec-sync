# Lesson bundle: example-repair-declaring-real-affected-paths-in-the-concurrent-changes-example

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Example repair declaring real affected paths in the concurrent-changes example
- **Kind**: BugFix
- **Specs**: cmd_change
- **Paths**: examples/sdd-concurrent-changes/run.sh
- **Acceptance**: All three published examples pass against the built binary: sdd-lifecycle, sdd-concurrent-changes (declares ops/service/runbook.md and ops/platform/runbook.md), and sdd-five-epics; test-sdd-examples.py is green.

## Evidence

- Verification commit: `6643cd8fb39b3c959ba72c0a65aa6893f0bad0db`
- Base commit: `b8e406394de520acefc7972378c6f41c95edf86f`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

# Context

CI on PR #1199 failed the published-examples test (`test-sdd-examples.py`,
`sdd-concurrent-changes`) after fix-1190's real-path requirement landed: the example
declared trailing-slash directory affected paths (`ops/service/`), which
`change new` refuses outright ("affected_paths entry is not a path").

Reproduced locally, root cause verified, and the example repaired to declare
`ops/service/runbook.md` and `ops/platform/runbook.md`; all three published examples
pass against the built binary (lifecycle, concurrent-changes, five-epics).

Constraints: docs-example repair only; no spec text changes; no product code.

## From the change's design.md

# Design

Swap the two trailing-slash directory paths in `examples/sdd-concurrent-changes/run.sh`
for real file paths (`ops/service/runbook.md`, `ops/platform/runbook.md`), matching the
fixture-repair pattern used for the integration suites in the test-only coverage change
(archive 2026-12-20-test-only-repair-pinning-the-affected-paths-approval-step...).

## From the change's testing.md

# Testing

- `bash examples/sdd-lifecycle/run.sh` — exit 0.
- `bash examples/sdd-concurrent-changes/run.sh` — exit 0, "Concurrent-change example passed".
- `DEMO_ROOT=<tmp> bash examples/sdd-five-epics/run.sh` — exit 0.
- Red-first evidence: CI run 50647751328 test job, `test_published_examples_complete`
  (example='sdd-concurrent-changes'), AssertionError 1 != 0.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
