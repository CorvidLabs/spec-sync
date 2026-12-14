---
change: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
artifact: testing
---

# Testing

- Unit tests (src/parser.rs tests module): budget bound, oversized-document no-memoise, small-hit unchanged — red first.
- Full suite: `cargo test --release` all targets including tests/integration.rs, with `--skip fsmonitor` and the git-signing workaround env.
- Environments: local-macos-arm64; CI linux lane runs on push.
