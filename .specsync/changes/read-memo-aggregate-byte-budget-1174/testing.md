---
change: read-memo-aggregate-byte-budget-1174
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-util-012 | `test_read_memo_stops_memoising_at_budget`, `test_read_memo_budget_refused_matches_live`, `test_read_memo_published_slots_keep_serving_after_budget`, and `test_read_memo_accounting_counts_each_published_slot_once` in `src/util.rs` pin the aggregate byte budget: a read after the budget reads live and records nothing, a budget-refused read returns bytes identical to a non-memoised read, already-published slots keep serving their bytes for the rest of the span, and the tracker counts each published slot exactly once |

The four unit pins inject a small budget through `set_read_memo_budget` and assert on the published-slot byte sum through `read_memo_published_bytes` and `read_memo_published_slot_bytes`; the production budget stays the fixed `READ_MEMO_BYTE_BUDGET` (256 MiB).

- Unit pins in src/util.rs tests module (red first): budget stop, live fallback equality, published-slot persistence, accounting exactness.
- Full suite: cargo test --release all targets including tests/integration.rs, --skip fsmonitor, git-signing workaround env, the pinned 1.89.0 toolchain binary (Homebrew cargo breaks dep-info guard tests).
- Environments: local-macos-arm64; CI linux lane on push.
