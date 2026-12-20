---
change: example-repair-declaring-real-affected-paths-in-the-concurrent-changes-example
artifact: context
---

# Context

CI on PR #1199 failed the published-examples test (`test-sdd-examples.py`,
`sdd-concurrent-changes`) after fix-1190's real-path requirement landed: the example
declared trailing-slash directory affected paths (`ops/service/`), which
`change new` refuses outright ("affected_paths entry is not a path").

Reproduced locally, root cause verified, and the example repaired to declare
`ops/service/runbook.md` and `ops/platform/runbook.md`; all three published examples
pass against the built binary (lifecycle, concurrent-changes, five-epics).

Constraints: docs-example repair only; no spec text changes; no product code.
