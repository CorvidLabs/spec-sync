---
change: example-repair-declaring-real-affected-paths-in-the-concurrent-changes-example
artifact: testing
---

# Testing

- `bash examples/sdd-lifecycle/run.sh` — exit 0.
- `bash examples/sdd-concurrent-changes/run.sh` — exit 0, "Concurrent-change example passed".
- `DEMO_ROOT=<tmp> bash examples/sdd-five-epics/run.sh` — exit 0.
- Red-first evidence: CI run 50647751328 test job, `test_published_examples_complete`
  (example='sdd-concurrent-changes'), AssertionError 1 != 0.
