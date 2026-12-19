# Lesson bundle: fix-1184-zero-changes

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-1184-zero-changes
- **Kind**: BugFix
- **Specs**: cmd_change
- **Paths**: src/commands/change.rs, .github/scripts/archive-readiness.sh, .github/scripts/test-archive-readiness.sh
- **Acceptance**: A pull request with zero change workspaces is reported distinctly by the archive gate: .github/scripts/archive-readiness.sh prints 'No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.' and still exits 0, never the all-archived sentence; pull_request_archive_sentence in src/commands/change.rs returns the same sentence for the zero case, word for word; a Rust test and the shell test both pin it, and change pr / change ship still read the zero-workspace sentence as ready.

## Evidence

- Verification commit: `4b1212169f30eca8955cd28ec74f3d647954a31a`
- Base commit: `83187ad5616f415431900fbaf4ad05621b79999e`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

# Context

Issue #1184: the archive-readiness gate passes a pull request with zero change
workspaces with "All changes are archived. Ready to merge when the other checks
are green." — the same sentence a genuinely finished pull request gets. On a
pull request that never carried a change (docs-only, CI-only), the sentence
claims changes existed and were archived, and the reader cannot tell the two
apart.

The sentence exists in two places that must stay in step, as the script header
says: the `if not rows:` branch of `.github/scripts/archive-readiness.sh`, and
the `open.is_empty()` branch of `pull_request_archive_sentence` in
`src/commands/change.rs`. Two call sites read the sentence by its old prefix to
decide the ready next action: `change pr` and the finalize path of `change
ship`. Both now read the new `NO_CHANGE_WORKSPACE_SENTENCE` constant, so the
ready next action is unchanged.

`.github/scripts/archive-readiness.sh` is not under `source_dirs = ["src"]`, so
no module owns it and the ownership preflight does not demand one;
`src/commands/change.rs` is owned by `cmd_change`, the spec this change
declares. The integration harness in `tests/integration/documented_workflows.rs`
runs the real gate but asserts only its exit code on the passing side, so the
new sentence does not disturb it.

## From the change's testing.md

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

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
