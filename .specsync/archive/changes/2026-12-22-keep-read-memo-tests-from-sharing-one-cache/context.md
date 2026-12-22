---
change: keep-read-memo-tests-from-sharing-one-cache
artifact: context
---

# Context

PR #1204's CI failed on `util::tests::test_read_memo_published_slots_keep_serving_after_budget`. The same failure was
noted on 2026-12-19 as flaky. `cargo test` runs all unit tests as threads of one process and the read memo is a process
global, so reads by tests running beside it went into its span and used up the 100,000-byte budget before its own file
was read. `cargo nextest` runs each test in its own process, so it never shows this.
