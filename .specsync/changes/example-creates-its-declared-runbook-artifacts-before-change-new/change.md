---
id: example-creates-its-declared-runbook-artifacts-before-change-new
state: verifying
type: bug_fix
base_commit: 269323a18e2f774df2f1e89bc78e3767624cecd3
---

# Example creates its declared runbook artifacts before change new

## Intent

example creates its declared runbook artifacts before change new

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- With the built binary (SPECSYNC_BIN=target/debug/specsync), sdd-concurrent-changes passes; test-sdd-examples.py reports OK for all three examples, with and without CARGO_TARGET_DIR set.

## No-spec Rationale

The first repair renamed the example's declared paths but did not create the files; the built binary with fix-1190's real-path requirement still refused change new, so CI stayed red. The example now creates and commits the runbooks. Docs-example repair only, no spec text changes.
