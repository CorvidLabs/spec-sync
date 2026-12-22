---
change: fix-1197-review-walk-utf8-decode-order
artifact: testing
---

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
