# Lesson bundle: fix-1197-review-walk-utf8-decode-order

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-1197-review-walk-utf8-decode-order
- **Kind**: BugFix
- **Specs**: cmd_change, change
- **Paths**: src/change/historical_definition_digest_matches.rs, src/change_tests/verification_ignored_paths.rs
- **Acceptance**: After a scoped review is recorded, a descendant commit that touches only non-UTF-8-named files under a configured verification_ignored_paths prefix keeps the review current and change ship/finalize can proceed; a non-UTF-8 path outside the ignore-set still fails the walk with the existing error; every decodable path keeps its previous behavior

## Evidence

- Verification commit: `39a8a916d68094dba3066b60ad86a9cebea2100b`
- Base commit: `b5cd598a350c54a3d97f49b855104aa130191bb8`
- Verified by: `specsync check --spec change --spec cmd_change`

## From the change's context.md

# Context

## What led here

Codex's P2 review on PR #1197 (thread PRRT_kwDORqhp_87GnhIf, file
src/change/historical_definition_digest_matches.rs): the scoped-review
descendant walk decoded each raw path from `git diff-tree -z` to UTF-8
before testing it against the validated `verification_ignored_paths`
prefixes. A descendant commit that touched only a non-UTF-8-named file
under a configured ignored prefix failed the walk with "a review
descendant contains a non-UTF-8 path, so the walk could not continue", so
review currency read Unavailable and `change ship`/`finalize` were blocked
even though the commit touched only ignored paths.

## What a session picking this up mid-flight needs to know

- The fix is one decode-order change in `review_commit_walk`: filter the
  raw bytes against the ignore prefixes first, via the existing
  `git_path_bytes_are_verification_ignored` helper (the verification
  inventory walk already uses it), then decode UTF-8 only for non-ignored
  paths. Validated entries are UTF-8, so for every decodable path the
  byte-prefix test and the string-prefix test agree; the non-UTF-8 error
  stays for non-ignored paths.
- This Mac's filesystem refuses non-UTF-8 name bytes at `fs::write`
  (errno 92, verified 2026-12-20), so the test plants the odd names
  through Git plumbing (`update-index --cacheinfo` + `commit-tree`); the
  walk reads the same raw bytes `git diff-tree -z` names, on every
  platform, with no skip.
- Contract surface: REQ-cmd-change-050 (the walk reads the one validated
  ignore-set) and REQ-change-114 (the list keeps another tool's record
  directory out). Neither requirement text changes — this is a
  `--no-spec-change` bug fix.
- The review thread stays unresolved until a human resolves it; this
  change stops at the approval gate and records no approval.

## From the change's design.md

# Design

- One decode-order change in `review_commit_walk`
  (src/change/historical_definition_digest_matches.rs): the ignore filter
  runs on the raw `diff-tree -z` path bytes before the UTF-8 decode, using
  the existing `git_path_bytes_are_verification_ignored` helper — the same
  byte-prefix semantics `path_is_verification_ignored` has, and the same
  helper the verification inventory walk already uses.
- The walk still reads the one validated ignore-set through
  `validated_verification_ignored_paths`; no second copy is introduced.
- The non-UTF-8 decode error stays for paths that are not ignored, so a
  descendant with a non-UTF-8 name outside the ignore-set still makes the
  walk Unavailable exactly as before.
- No public API, requirement text or spec changes: `--no-spec-change`,
  with the rationale recorded in `change.md`.

## From the change's testing.md

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-cmd-change-050 | red: `cargo test --locked --bin specsync non_utf8_name_under_listed_prefix` failed on unfixed code with `Unavailable("a review descendant contains a non-UTF-8 path, so the walk could not continue")`; green: the same run passes after the decode-order fix; full `cargo test --locked --no-fail-fast` under the pinned 1.89.0 toolchain (with `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false`): bin 3384 passed / 0 failed / 2 ignored, `tests/cmd_change.rs` 1 passed / 0 failed, `tests/integration.rs` 830 passed / 0 failed — 4215 passed total, the fix-1193 record of 4214 plus this change's one new test (2026-12-20) | pass |
| REQ-change-114 | the same test's control asserts a non-UTF-8 name outside the ignore-set still errors the walk, so the listed prefix keeps its exact filtering meaning for decodable paths; the whole `verification_ignored_paths` family and the full suite pass | pass |

## Verification commands

- `cargo test --locked --bin specsync non_utf8_name_under_listed_prefix` (focused, red-first)
- `cargo test --locked --no-fail-fast` (full suite)
- `cargo fmt --check`

## Scenarios

1. Review recorded; a descendant commit touches only
   `.chough/bad-\xff-name.json` (non-UTF-8 name under the listed prefix) →
   review stays Current (was Unavailable before the fix).
2. CONTROL: a later descendant touches `notes/\xff-bad` (non-UTF-8 name
   outside the ignore-set) → the walk still errors and the review reads
   Unavailable, so the decode error stays for non-ignored paths.
3. Every decodable path keeps its previous meaning: validated entries are
   UTF-8, so the byte-prefix test and the string test agree.

## Pre-existing flake seen during verification (not this change's)

The full-suite run failed once in
`change::tests::an_applied_item_with_an_unreadable_proposal_base_cannot_be_proposed`
(`remove_loose_object` `fs::remove_file` NotFound, upstream_archive.rs:297).
The same test failed 1 of 6 isolated runs on the unfixed HEAD with this
change's two files stashed, so the flake is pre-existing on the branch and
unrelated to the decode-order fix; it passes in isolation most runs.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
- `specs/change/change.3md`
