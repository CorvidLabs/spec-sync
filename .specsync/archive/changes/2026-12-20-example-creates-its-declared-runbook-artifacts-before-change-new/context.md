---
change: example-creates-its-declared-runbook-artifacts-before-change-new
artifact: context
---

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
