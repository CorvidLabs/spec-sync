---
change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
artifact: plan
---

# Plan

## Approach

One branch added to both sentence producers (shell + Rust): detect archive
additions in the PR diff, emit the carried-archive sentence; keep the
zero-workspace advice for the genuine no-change case.

## Steps

1. Read the shell script's zero-workspace branch and pull_request_archive_sentence.
2. Implement detection + new sentence in both, word-for-word parity.
3. Red-first tests both sides; integration pin updated if it pins the sentence.
4. Green lane: cargo test --locked, shell test, fmt, clippy, cases check, change check --commit, ready.

## Out of scope

- REQ-cmd-change-029 upstream-archive sentence; gate exit codes.

## Risks

- Parity drift between shell and Rust sentences — mitigated by pinning tests on both sides.

## Constraints consulted

- The #1184 word-for-word parity constraint: the shell sentence in
  .github/scripts/archive-readiness.sh and pull_request_archive_sentence in
  src/commands/change.rs change together, word for word.
- REQ-cmd-change-049: shared-implementation precedent — one comparison, two
  surfaces; the new sentence follows the same shape.

