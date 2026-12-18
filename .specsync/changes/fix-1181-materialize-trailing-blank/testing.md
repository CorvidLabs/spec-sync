---
change: fix-1181-materialize-trailing-blank
artifact: testing
---

# Testing

- New `change_tests` file: materialize an `## ADDED` requirement at the end of
  a module's `requirements.md`; assert the file ends with exactly one `\n`,
  and a `\r\n` variant ends with exactly one `\r\n`.
- Full suite: `cargo test` (0 failures). Lint: `cargo fmt --check` /
  `cargo clippy` per repo checks.
