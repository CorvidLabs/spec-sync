---
change: keep-read-memo-tests-from-sharing-one-cache
artifact: testing
---

# Testing

- `test_span_ignores_reads_from_other_test_threads` fails before the fix with the CI symptom and passes after it.
- The `util::tests` group passed 20 of 20 runs in one process after the fix.
- `cargo test --bin specsync` passed 3,387 of 3,387 unit tests in one process, with 2 ignored.
