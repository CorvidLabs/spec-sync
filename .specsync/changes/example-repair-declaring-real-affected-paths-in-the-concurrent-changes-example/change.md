---
id: example-repair-declaring-real-affected-paths-in-the-concurrent-changes-example
state: verifying
type: bug_fix
base_commit: b8e406394de520acefc7972378c6f41c95edf86f
---

# Example repair declaring real affected paths in the concurrent-changes example

## Intent

example repair declaring real affected paths in the concurrent-changes example

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- All three published examples pass against the built binary: sdd-lifecycle, sdd-concurrent-changes (declares ops/service/runbook.md and ops/platform/runbook.md), and sdd-five-epics; test-sdd-examples.py is green.

## No-spec Rationale

fix-1190's real-file requirement refused the example's trailing-slash directory paths; the example now declares runbook.md files. Docs-example repair only, no spec text changes.
