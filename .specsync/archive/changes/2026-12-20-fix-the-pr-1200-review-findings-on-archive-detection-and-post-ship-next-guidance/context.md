---
change: fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance
artifact: context
---

# Context

PR #1200 shipped the #1191 fix: the Archive gate distinguishes a pull request
that carried and archived a change (the diff adds `.specsync/archive/` files)
from one that never had a change, so only the latter gets the add-a-change
advice. Two codex P2 review threads on that PR are still unresolved, and the
corvid-agent review of the same tip (`34be7270`) requested changes with one
blocking finding the threads do not cover.

1. **Doubled pathspec prefix (`.github/scripts/archive-readiness.sh`,
   `pull_request_adds_archives`).** The script runs Git with `cwd=root`, and
   `git diff` resolves pathspecs relative to the current directory, while
   `git rev-parse --show-prefix` returns the root's repository-relative path.
   For an Action `root` that is a subdirectory of the checkout the pathspec
   becomes `sub/sub/.specsync/archive/`, matches nothing, and an
   archive-adding pull request is misreported with the no-change advice. The
   Rust producer (`pull_request_adds_archive_files`) already uses the plain
   relative path, so the two producers disagree for nested roots, breaking the
   #1184 parity intent. The earlier `ls-tree --full-tree` call in
   `archived_upstream` needs the prefix; the diff does not.

2. **Non-main PR base ref (`src/commands/change.rs` `remote_default_ref` and
   the shell `remote_default_ref`).** In a shallow GitHub Actions PR checkout
   with a non-main/master base (e.g. `trunk`) and no `origin/HEAD`, neither
   candidate resolves, so detection returns `None` and an archive-adding pull
   request silently gets the zero-change advice — the very bug #1191 fixed.
   GitHub sets `GITHUB_BASE_REF` for every `pull_request*` event, and
   `pull_request_diff_base` in `src/change/validate_loaded_change.rs` already
   honors it; the archive gate should too, but only when the ref resolves, so
   an unprovable claim still gets no new sentence. The corvid-agent review
   notes this matches the existing `archived_upstream` limitation and is not a
   regression, so `archived_upstream`'s narrower #902 test is left alone.

3. **Post-ship Next guidance regression (`src/commands/change.rs`).** Both
   `run_prepare_pr` (`change pr`) and the finalize path of `run_ship`
   (`change ship`) decide whether to substitute their own next-step text by
   checking `sentence.starts_with(NO_CHANGE_WORKSPACE_SENTENCE)`. After #1191,
   `run_ship` archives the change, the workspace is empty, the PR diff adds
   `.specsync/archive/` files, and `pull_request_sentence` returns
   `CARRIED_ARCHIVE_SENTENCE` — the check fails and `next` becomes the sentence
   itself, losing `ship_next_action` ("Push this archive, wait until the checks
   are green, then merge the pull request.") and `pull_request_ready_next()`.
   In the normal ship flow the real next step is replaced by a status sentence.
   The fix treats both "nothing open here" sentences as no-open-workspace at
   the two call sites (a helper matching either constant); the sentences
   themselves stay byte-identical.

A review nit (not blocking, not in the two threads) notes REQ-cmd-change-051's
"--json carries the same distinction" while `change status` prints the sentence
only in non-JSON mode and no test covers `--json`. Requirement text is never
hand-edited (SpecSync applies approved deltas), and adding a JSON field is
beyond this review-fix scope; it is reported to the orchestrator instead.

Key files: `src/commands/change.rs` (`pull_request_sentence`,
`remote_default_ref`, `pull_request_adds_archive_files`, `run_prepare_pr`,
`run_ship`), `.github/scripts/archive-readiness.sh`
(`remote_default_ref`, `pull_request_adds_archives`), `tests/cmd_change.rs`,
`.github/scripts/test-archive-readiness.sh`.
