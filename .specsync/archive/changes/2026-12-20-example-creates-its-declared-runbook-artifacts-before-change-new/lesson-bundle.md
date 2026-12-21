# Lesson bundle: example-creates-its-declared-runbook-artifacts-before-change-new

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Example creates its declared runbook artifacts before change new
- **Kind**: BugFix
- **Specs**: cmd_change
- **Paths**: examples/sdd-concurrent-changes/run.sh
- **Acceptance**: With the built binary (SPECSYNC_BIN=target/debug/specsync), sdd-concurrent-changes passes; test-sdd-examples.py reports OK for all three examples, with and without CARGO_TARGET_DIR set.

## Evidence

- Verification commit: `8b76776bf6a17c856bd2b551dd16c6efa4f9260b`
- Base commit: `269323a18e2f774df2f1e89bc78e3767624cecd3`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

# Context

Follow-up to the archived example-repair change: the first repair renamed the
example's declared paths (runbook.md) but never created the files, so CI stayed red
(run 50653630555, sdd-concurrent-changes, AssertionError 1 != 0). Local green was an
artifact of PATH resolution: the example script resolves `specsync` from PATH when
SPECSYNC_BIN is not exported, and an installed 6.x predates fix-1190's real-path
requirement. Re-verified with the built binary: still refused.

Lesson recorded: verify examples with the built binary explicitly
(SPECSYNC_BIN=$PWD/target/debug/specsync), never a PATH-resolved install.

Constraints: docs-example repair only; no spec text changes; no product code.

## From the change's design.md

# Design

The example now creates `ops/service/runbook.md` and `ops/platform/runbook.md`,
commits them as the delivered artifacts, and then declares them as affected paths —
matching the fixture pattern used for the integration suites (create the real file,
then declare it).

## From the change's testing.md

# Testing

- `SPECSYNC_BIN=$PWD/target/debug/specsync bash examples/sdd-concurrent-changes/run.sh` — exit 0.
- Same with `CARGO_TARGET_DIR=<tmp>/cargo-target` — exit 0.
- `sdd-lifecycle` and `sdd-five-epics` — exit 0 with the built binary.
- `python3 .github/scripts/test-sdd-examples.py --bin target/debug/specsync` — OK (3/3).
- Red-first evidence: CI run 50653630555 test job at f5d7c40b.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
