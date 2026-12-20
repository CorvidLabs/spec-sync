# Lesson bundle: fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix the PR 1200 review findings on archive detection and post-ship next guidance
- **Kind**: BugFix
- **Specs**: cmd_change
- **Paths**: src/commands/change.rs, .github/scripts/archive-readiness.sh, tests/cmd_change.rs, .github/scripts/test-archive-readiness.sh
- **Acceptance**: The shell gate and pull_request_adds_archive_files report the carried-archive sentence for a pull request that adds .specsync/archive/ files when the Action root is a subdirectory of the checkout (pathspec not doubled) and when the PR base is a non-main branch resolved from GITHUB_BASE_REF with no origin/HEAD; with GITHUB_BASE_REF unset or unresolvable both producers still report the zero-change sentence. change ship and change pr name their ready next action (ship_next_action / pull_request_ready_next) for both the zero-workspace and the carried-archive sentence, so the post-ship Next guidance is no longer lost. The carried and zero sentences stay byte-identical between src/commands/change.rs and .github/scripts/archive-readiness.sh.

## Evidence

- Verification commit: `8792eb363285128940ce09f2fe4ded766cc91ca3`
- Base commit: `34be727002e84329a3a4c76fafae9ca99ca12f67`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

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

## From the change's testing.md

# Testing

Red first: every focused test below is run against the unfixed producers and
must fail for the reason the review names, then pass with the fix.

## Focused tests

1. **Nested-root Action run (thread 1, shell).** In
   `.github/scripts/test-archive-readiness.sh`: a repository whose `main` sits
   on a bare `origin`, a pull-request branch that adds an archive package under
   a subdirectory root, no open workspace. Running the gate with the
   subdirectory as its root must print the carried-archive sentence and exit 0
   (before the fix: the zero-change sentence, because the doubled pathspec
   `sub/sub/.specsync/archive/` matches nothing).
2. **Non-main PR base ref (thread 2, shell).** A bare `origin` whose only
   branch is `trunk` (no `origin/HEAD`, no `origin/main`, no `origin/master`),
   a PR branch adding an archive package. With `GITHUB_BASE_REF=trunk` the gate
   must print the carried-archive sentence (before the fix: the zero-change
   sentence); with `GITHUB_BASE_REF` unset it must still print the zero-change
   sentence, pinning that an unprovable claim gets no new sentence.
3. **Nested-root parity (thread 1, Rust).** `tests/cmd_change.rs`: the same
   nested-root fixture through the real binary's `change status`, asserting the
   carried-archive sentence — the Rust side is already correct per the review,
   so this pins the #1184 word-for-word parity against future regressions.
4. **Non-main base ref (thread 2, Rust).** `tests/cmd_change.rs`: the `trunk`
   fixture through the real binary with `GITHUB_BASE_REF=trunk` set, asserting
   the carried-archive sentence; without the variable, the zero-change advice
   (red before the fix, green after).
5. **Post-ship Next guidance (blocking finding).** `tests/cmd_change.rs`: a
   repository with a bare `origin`, driven end to end through the shipped
   binary — `change new`, `answer`, artifacts, `approve`, `start`,
   `change check --commit`, `change review --verdict pass`, then `change
   ship --json` with no `--push`/`--wait`. The JSON `next` must be
   `ship_next_action`'s push/wait/merge guidance, never the carried-archive
   sentence (red before the fix: `next` is the carried sentence; the existing
   #1191 tests only run `change status`, and the unit tests pass
   `carried_archive=false`, so neither caught it).
6. **Matcher unit test.** `is_no_open_workspace_sentence` matches both gate
   sentences and rejects the "This pull request is not finished..." sentence,
   so the call sites keep substituting their guidance only when nothing is
   open.

## Full verification

Pinned toolchain and signing override, per the dispatch:

```bash
export PATH="$HOME/.rustup/toolchains/1.89.0-aarch64-apple-darwin/bin:$PATH"
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false
cargo test --locked --all-targets   # full suite, all targets
bash .github/scripts/test-archive-readiness.sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

Full green is required before the change is offered at the approval gate.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
