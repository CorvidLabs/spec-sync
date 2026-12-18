---
change: refuse-missing-verification-evidence-before-materializing-canonical-specs
artifact: tasks
---

# Tasks

- [x] Extract `ensure_verification_evidence_present` in `src/change/sdd_version.rs` and run it before rebase proposals and canonical spec materialization in `materialize_change_deltas_inner` when invoked from `check_change_as`.
- [x] Preserve `#847` refused-attempt recording in `verification-attempts.json` without writing `verification.json` or mutating `specs/` / `state.json` / `change.md`.
- [x] Add post-materialization pass-1 failure guidance in `run_checked_commit` (`src/commands/change.rs`).
- [x] Add regression tests covering `change check` (missing requirement evidence and missing semantic acceptance evidence) and `change check --commit`.
