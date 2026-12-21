---
change: example-creates-its-declared-runbook-artifacts-before-change-new
artifact: design
---

# Design

The example now creates `ops/service/runbook.md` and `ops/platform/runbook.md`,
commits them as the delivered artifacts, and then declares them as affected paths —
matching the fixture pattern used for the integration suites (create the real file,
then declare it).
