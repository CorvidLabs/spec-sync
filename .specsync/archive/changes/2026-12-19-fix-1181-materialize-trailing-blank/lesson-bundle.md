# Lesson bundle: fix-1181-materialize-trailing-blank

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-1181-materialize-trailing-blank
- **Kind**: Feature
- **Specs**: change
- **Paths**: src/change/collect_requirement_ids.rs (apply_markdown_block append branch); a new change_tests file covering the EOF newline
- **Acceptance**: After materializing an ADDED requirement at the end of a module's requirements.md, the file ends with exactly one newline: git diff --check on the range reports no 'new blank line at EOF'.

## Evidence

- Verification commit: `3d1059b3caf598657294d1db85e55b5a1815a663`
- Base commit: `b480c93e9beb0d64fee84b88cb58ee5f79bb8715`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

## What led here

Issue #1181: materializing an `## ADDED` requirement at the end of a module's
`requirements.md` leaves the file ending in `\n\n`. A whitespace check such as
`git diff --check` then reports "new blank line at EOF", so every change that
appends a requirement needs a hand-trimmed follow-up commit after
`change check --commit`. That extra commit moves the tree after verification.

## What a session picking this up mid-flight needs to know

- The append path is the `else` branch of `apply_markdown_block` in
  `src/change/collect_requirement_ids.rs` (~line 3112): it appends the block,
  and the replacement itself ends with `{line_ending}{line_ending}`, so the
  written file ends with two newlines.
- The in-place (existing-block) path is NOT affected: it splices the
  replacement between surrounding bytes and preserves whatever followed.
- The write goes through `write_prepared_files` / `publish_prepared_files`;
  trimming belongs at the materializer level, not the journal layer.
- The repo's own `specs/change/requirements.md` and CI whitespace checks are
  the real-world consumer of this contract.
- Constraint from the issue: no behavior change beyond the trailing newline —
  do not touch block matching, the registry, or the journal.

## From the change's testing.md

# Testing

- New `change_tests` file: materialize an `## ADDED` requirement at the end of
  a module's `requirements.md`; assert the file ends with exactly one `\n`,
  and a `\r\n` variant ends with exactly one `\r\n`.
- Full suite: `cargo test` (0 failures). Lint: `cargo fmt --check` /
  `cargo clippy` per repo checks.

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| `REQ-change-eof-newline-001` | `an_added_requirement_appended_at_eof_leaves_exactly_one_trailing_newline` (append branch: tail `logged.\n`, trailing newline run 1 byte) and `materializing_an_added_requirement_at_eof_writes_exactly_one_trailing_newline` (end-to-end through `materialize_change_deltas`: written file tail bytes `6c 6f 67 67 65 64 2e 0a` = `logged.\n`), both in `src/change_tests/materialize_trailing_newline.rs`; red first: both failed pre-fix with tail `67 65 64 2e 0a 0a` (`ged.\n\n`). Post-fix `git diff --check <base> -- specs/change/requirements.md` exits 0 (no `new blank line at EOF`). Focused run exit 0; full `cargo test` unit 3377 passed / 1 failed (flaky `util::tests::test_read_memo_published_slots_keep_serving_after_budget`, passes in isolation, unrelated module) / 2 ignored, integration 830 passed / 0 failed, `cargo clippy --all-targets -- -D warnings` exit 0, `cargo fmt --check` exit 0. |
| `REQ-change-eof-newline-002` | `an_added_requirement_appended_at_eof_with_crlf_endings_leaves_exactly_one_trailing_crlf` (CRLF source: tail `logged.\r\n`, newline run 2 bytes = one CRLF pair) and `an_in_place_modification_keeps_the_files_own_trailing_newlines` (a file already ending `\n\n` still ends `\n\n` after an in-place block modification — the trim only normalizes the appended tail), both in `src/change_tests/materialize_trailing_newline.rs`; the splice branch (`block.is_some`) is untouched by the fix. The pre-fix CRLF append failed with tail `67 65 64 2e 0d 0a 0d 0a` (`ged.\r\n\r\n`). Same suite/lint runs and exit codes as `REQ-change-eof-newline-001`. One test filtered out: `fsmonitor_valid_and_ident_conversion_fail_closed` hangs on this Mac with `core.fsmonitor=true` (reproduced standalone outside the suite, with and without the fix; environmental, not a product failure). |

## Where these lessons go

- `specs/change/change.3md`
