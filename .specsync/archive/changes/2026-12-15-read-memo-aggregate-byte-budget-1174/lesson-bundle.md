# Lesson bundle: read-memo-aggregate-byte-budget-1174

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Read-memo-aggregate-byte-budget-1174
- **Kind**: Feature
- **Specs**: util
- **Paths**: src/util.rs, tests, specs/util, changelog.d
- **Acceptance**: AC1: the run-scoped read memo tracks the summed bytes of published reads and stops memoising new reads once the aggregate budget is reached (later misses read live; existing published slots keep serving their bytes, so the span's one-view guarantee holds for already-published paths). AC2: the budget is a fixed constant in the few-hundred-MiB range per the issue sketch; every current workload (spec trees of a few MB) is unchanged. AC3: red-first unit pins cover stop-memoising, the live fallback, published-slot persistence and exact accounting; the fast path's decline-on-uncertainty and one-published-view-per-path invariants and their tests are untouched.

## Evidence

- Verification commit: `9d6fa342814493c031a0f1d01cd67dd35c89268d`
- Base commit: `be03f01944b77e82f8fa1edc686f4d9e6b9f1cd1`
- Verified by: `specsync check --spec util`

## From the change's context.md

# Context

From #1174 (Codex bot review finding 3216083327, triaged with Leif, deferred from the
#1172 merge): the confined-read memo retains every distinct read's full bytes until the
span ends, bounded only per-file at 8 MiB. A run over a very large tree, or a long-lived
process that never ends its span, can retain far more than the working set suggests.

The issue sketch offers stop-memoising or LRU eviction. Stop-memoising is chosen: it is
the smallest change to the review-hardened fast path, keeps the one-view guarantee for
already-published paths (LRU eviction would break it by re-reading a path the span
already saw), and the memo is run-scoped so an un-memoised read only costs re-reads
within one run.

Constraints a session picking this up needs: the fast path in src/util.rs is
review-hardened — the decline-on-uncertainty and one-published-view-per-path invariants
and their tests hold unchanged; coverage traversal is off limits; digest semantics are
frozen; this is a memory bound, not a speed claim (no T4 re-sweeps, no A/B required
beyond confirming current workloads unchanged).

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-util-012 | `test_read_memo_stops_memoising_at_budget`, `test_read_memo_budget_refused_matches_live`, `test_read_memo_published_slots_keep_serving_after_budget`, and `test_read_memo_accounting_counts_each_published_slot_once` in `src/util.rs` pin the aggregate byte budget: a read after the budget reads live and records nothing, a budget-refused read returns bytes identical to a non-memoised read, already-published slots keep serving their bytes for the rest of the span, and the tracker counts each published slot exactly once |

The four unit pins inject a small budget through `set_read_memo_budget` and assert on the published-slot byte sum through `read_memo_published_bytes` and `read_memo_published_slot_bytes`; the production budget stays the fixed `READ_MEMO_BYTE_BUDGET` (256 MiB).

- Unit pins in src/util.rs tests module (red first): budget stop, live fallback equality, published-slot persistence, accounting exactness.
- Full suite: cargo test --release all targets including tests/integration.rs, --skip fsmonitor, git-signing workaround env, the pinned 1.89.0 toolchain binary (Homebrew cargo breaks dep-info guard tests).
- Environments: local-macos-arm64; CI linux lane on push.

## Where these lessons go

- `specs/util/util.3md`
