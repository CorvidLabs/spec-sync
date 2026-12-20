---
change: fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance
artifact: testing
---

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
