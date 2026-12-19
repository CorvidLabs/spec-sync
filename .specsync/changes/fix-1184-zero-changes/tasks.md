---
change: fix-1184-zero-changes
artifact: tasks
---

# Tasks

- [x] Red first, shell side: `.github/scripts/test-archive-readiness.sh` `assert_pass` now requires the zero-workspace sentence and rejects the all-archived sentence; it failed against the old script (exit 1).
- [x] Red first, Rust side: new test `zero_change_workspaces_is_reported_distinctly_from_all_archived` plus the updated zero-case assertion in `ship_commits_the_archive_and_names_merge_as_what_is_left`; the new test failed against the old code (exit 101).
- [x] `.github/scripts/archive-readiness.sh`: the `if not rows:` branch prints the zero-workspace sentence and still exits 0; the header comment names #1184 and keeps the in-step promise.
- [x] `src/commands/change.rs`: `pull_request_archive_sentence` returns the new `NO_CHANGE_WORKSPACE_SENTENCE` constant for the empty case; `change pr` and the `change ship` finalize path read the constant as ready, so their next actions are unchanged.
- [x] Checks: `cargo fmt --check`, `cargo build`, `cargo test --bin specsync commands::change` (70 passed) and `.github/scripts/test-archive-readiness.sh` all exit 0.

The remaining lifecycle steps — scope approval, `change check --commit`, scoped
review and ship — are gates the workflow drives, not tasks of this change, so
no task is left open for the incomplete-task gate to hold on.
