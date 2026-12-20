---
change: fix-1197-review-walk-utf8-decode-order
artifact: tasks
---

# Tasks

- [x] Red-first test: a review descendant touching only a non-UTF-8-named
      file under a listed prefix keeps the review current (failed
      `Unavailable` on unfixed code; the same test's control asserts a
      non-UTF-8 name outside the ignore-set still errors the walk).
- [x] `review_commit_walk` filters the ignore-set on raw bytes before the
      UTF-8 decode; the non-UTF-8 error stays for non-ignored paths.
- [x] Focused test, full suite and `cargo fmt --check` green under the
      pinned 1.89.0 toolchain.
