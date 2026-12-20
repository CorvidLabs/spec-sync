---
change: example-creates-its-declared-runbook-artifacts-before-change-new
artifact: testing
---

# Testing

- `SPECSYNC_BIN=$PWD/target/debug/specsync bash examples/sdd-concurrent-changes/run.sh` — exit 0.
- Same with `CARGO_TARGET_DIR=<tmp>/cargo-target` — exit 0.
- `sdd-lifecycle` and `sdd-five-epics` — exit 0 with the built binary.
- `python3 .github/scripts/test-sdd-examples.py --bin target/debug/specsync` — OK (3/3).
- Red-first evidence: CI run 50653630555 test job at f5d7c40b.
