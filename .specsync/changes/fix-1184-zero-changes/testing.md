---
change: fix-1184-zero-changes
artifact: testing
---

# Testing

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
