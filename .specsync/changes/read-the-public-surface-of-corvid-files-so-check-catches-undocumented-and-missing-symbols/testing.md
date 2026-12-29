---
change: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
artifact: testing
---

# Testing

- REQ-exports-013: 8 unit tests in `src/exports/corvid.rs` for each declaration kind, names without `pub`, members, nested
  comments, byte literals, and code inside strings.
- REQ-exports-013, `tests/integration/languages.rs`: 2 tests. An undocumented function fails `--strict`, a documented one
  passes, and a documented one that no longer exists fails.
- REQ-types-010: detection of `.cv`.
- REQ-deps-007: a spec that lists a `.cv` file makes `deps` name Corvid.
- Beyond the suite: compared with the tokens of the Corvid compiler on 196 files with `pub` added at random; all 216
  names agree.
