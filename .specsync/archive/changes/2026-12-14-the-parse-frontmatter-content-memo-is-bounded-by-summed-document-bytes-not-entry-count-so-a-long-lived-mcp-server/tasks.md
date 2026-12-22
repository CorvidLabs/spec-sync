---
change: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
artifact: tasks
---

# Tasks

- [x] Red-first unit tests for the byte budget (oversized document never memoised; summed bytes never exceed budget; small-document hits unchanged)
- [x] Implement byte-budget eviction in `parse_frontmatter` (src/parser.rs)
- [x] fmt + clippy clean
- [x] Full suite `cargo test --release` (all targets, --skip fsmonitor, git-signing workaround)
- [x] `specsync change check <id> --commit`

The implementation review, ship, CI, the push and the merge are human-gated and happen
after verification; per the 2026-10-31 lesson they are plain text, not checkboxes.
