---
change: fix-1184-zero-changes
artifact: context
---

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
