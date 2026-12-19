---
change: fix-1184-zero-changes
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cmd-change-047 | `src/commands/change.rs`: `zero_change_workspaces_is_reported_distinctly_from_all_archived` pins that `pull_request_archive_sentence(&[])` is exactly the zero-workspace sentence and contains neither "All changes are archived" nor "not finished"; `ship_commits_the_archive_and_names_merge_as_what_is_left` pins the same sentence for the ship next-action. `.github/scripts/test-archive-readiness.sh`: `assert_pass` requires the zero-workspace sentence with exit 0 and rejects the all-archived sentence, exercised by the empty-`deltas/` husk and the no-`.specsync` cases; the `assert_fail` cases pin the unchanged open-change refusal. Both sides were red before the fix (Rust exit 101, shell exit 1) and green after (exit 0); `cargo test --bin specsync commands::change` 70 passed, exit 0 |

Red first, then green, on both sides of the in-step pair:

- Shell: `.github/scripts/test-archive-readiness.sh`. `assert_pass` now requires
  the zero-workspace sentence and rejects the all-archived sentence (#1184).
  Before the fix it failed with the old sentence (exit 1); after, the whole
  script passes (exit 0) — covering one open change, several open changes, the
  husk, damaged directories, symlinks, and the #902 upstream-archive
  classifications, all unchanged.
- Rust: `cargo test --bin specsync zero_change_workspaces` — the new test
  `commands::change::ship_next_action_tests::zero_change_workspaces_is_reported_distinctly_from_all_archived`
  pins the exact sentence and pins that it contains neither "All changes are
  archived" nor "not finished". Before the fix it failed (exit 101); after, it
  passes (exit 0).
- `cargo test --bin specsync commands::change` — 70 passed, 0 failed (exit 0),
  including the updated
  `ship_commits_the_archive_and_names_merge_as_what_is_left` and the #902
  upstream-archive sentence test, which read the sentence for an open change.
- `cargo build` exit 0; `cargo fmt --check` exit 0.

The old input still reads correctly: a pull request with an open change
workspace gets the unchanged "This pull request is not finished..." refusal and
exit 1, so the reader and the writer of the sentence behave as before for every
non-empty case. `change pr` and `change ship` map the zero-workspace sentence to
the same ready next action the old prefix mapped to.

## The four integration-test failures are environmental, reproduced on main

`cargo test --test integration` on this branch: 826 passed, 4 failed —
`project_reads::no_project_file_is_read_outside_the_bounded_read`,
`project_writes::no_project_file_is_written_outside_the_confined_helpers`,
`project_writes::no_spawned_command_other_than_git_is_unmarked` and
`project_writes::no_spawned_git_command_writes_files_unmarked`. All four panic
in `binary_dep_info()` (tests/integration/project_reads.rs:946) with "cannot
list <root>/target/debug/deps: No such file or directory (os error 2); the
scans take their files from Cargo's dep-info": this machine's cargo layout has
no `target/debug/deps` directory at all, so the panic happens before any
scanning, and this diff touches no build layout or those tests.

Evidence it is not this change: the same four tests, run from a separate
worktree of main (83187ad5, /tmp/spec-sync-main-verify, removed after the run),
fail identically — exit 101, the same panic against that worktree's own target
path. All four `documented_workflows` integration tests, which run the real
`.github/scripts/archive-readiness.sh` gate through a full fixture lifecycle,
pass on this branch (exit 0).
