---
change: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| `REQ-parser-005` | `memo_summed_bytes_never_exceeds_budget`, `oversized_document_is_not_memoised`, `oversized_document_parses_correctly_on_every_call`, `small_document_memo_hit_unchanged`, `malformed_results_still_memoised`, `duplicate_insert_does_not_double_count`, and `duplicate_inserts_and_evictions_keep_accounting_exact`, all in the `tests` module of `src/parser.rs` |

- Unit tests (src/parser.rs tests module): budget bound, oversized-document no-memoise, small-hit unchanged — red first.
- Full suite: `cargo test --release` all targets including tests/integration.rs, with `--skip fsmonitor` and the git-signing workaround env.
- Environments: local-macos-arm64; CI linux lane runs on push.
