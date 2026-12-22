# Lesson bundle: keep-read-memo-tests-from-sharing-one-cache

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Keep read memo tests from sharing one cache
- **Kind**: BugFix
- **Specs**: util
- **Paths**: src/util.rs, changelog.d/2026-12-22-read-memo-test-isolation.md
- **Acceptance**: A read on another test thread neither uses the open span budget nor is served its copies.
- **Acceptance**: The full unit suite passes with all tests in one process.
- **Acceptance**: The released binary behaves as before.

## Evidence

- Verification commit: `7f07cccfa5cee1300c60eb9e2de78ebd9737d1f6`
- Base commit: `d00f4913306ba194bb9fb741145a00a0d15c07ae`
- Verified by: `specsync check --spec util`

## From the change's context.md

# Context

PR #1204's CI failed on `util::tests::test_read_memo_published_slots_keep_serving_after_budget`. The same failure was
noted on 2026-12-19 as flaky. `cargo test` runs all unit tests as threads of one process and the read memo is a process
global, so reads by tests running beside it went into its span and used up the 100,000-byte budget before its own file
was read. `cargo nextest` runs each test in its own process, so it never shows this.

## From the change's testing.md

# Testing

- `test_span_ignores_reads_from_other_test_threads` fails before the fix with the CI symptom and passes after it.
- The `util::tests` group passed 20 of 20 runs in one process after the fix.
- `cargo test --bin specsync` passed 3,387 of 3,387 unit tests in one process, with 2 ignored.

## Where these lessons go

- `specs/util/util.3md`
