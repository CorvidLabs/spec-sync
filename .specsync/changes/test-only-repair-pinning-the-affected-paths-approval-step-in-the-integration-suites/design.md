---
change: test-only-repair-pinning-the-affected-paths-approval-step-in-the-integration-suites
artifact: design
---

# Design

No product design: the code already landed in 3c79d197 before this coverage workspace
existed. The design is the repair's shape, recorded here for the audit trail:

- `CHECKS` pin in `tests/integration/approve_dry_run.rs` grows 13→14 with
  `affected_paths` after `definition` (approval order, matching `change approve`).
- Fixtures across `change.rs`, `comment.rs`, `doctor.rs` and `stale_input_refusals.rs`
  create the files their changes declare, so the ownership check sees real paths.
- The one fixture that used a production source path as the vehicle for a
  `--no-spec-change` change moves to a docs path: `--no-spec-change` cannot own
  production source once the path is real (ownership resolves only against declared specs).
