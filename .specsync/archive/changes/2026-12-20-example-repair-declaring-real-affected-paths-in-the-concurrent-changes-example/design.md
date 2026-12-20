---
change: example-repair-declaring-real-affected-paths-in-the-concurrent-changes-example
artifact: design
---

# Design

Swap the two trailing-slash directory paths in `examples/sdd-concurrent-changes/run.sh`
for real file paths (`ops/service/runbook.md`, `ops/platform/runbook.md`), matching the
fixture-repair pattern used for the integration suites in the test-only coverage change
(archive 2026-12-20-test-only-repair-pinning-the-affected-paths-approval-step...).
