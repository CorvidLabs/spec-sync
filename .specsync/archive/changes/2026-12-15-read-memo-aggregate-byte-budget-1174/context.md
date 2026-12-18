---
change: read-memo-aggregate-byte-budget-1174
artifact: context
---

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
