---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: plan
---

## Approach

Profile the strict-check workload (phase timing + leaf sampling), then remove work in the order the evidence ranked it: redundant syscalls and re-reads (memos), serial git spawns and post-validation phases (warm threads, native fast path), pool sizing (re-swept after each read-path change), then primitives (ring SHA-256). Every keep had to survive a position-controlled paired A/B on the shared host; measured losses and washes were reverted rather than banked.

## Out of scope

- Any change to digest semantics, cache format, CLI surface, exit codes, or output.
- Weakening `--strict`/`--force`, skipping validation, or benchmark special-casing.
- Memo sharding and source-snapshot sharing (documented as untried; both rated below the noise floor or drift-risky without new contention evidence).

## Steps

1. Profile the strict-check workload (phase timers + leaf sampling); rank work by measured cost.
2. Land run-scoped memos (content, hash, stat at high repeat counts, directory listings, frontmatter parse) with the span ending before any consumer that must observe a mid-run change.
3. Route the TOCTOU record phase through the content memo so recorded digests bind validation-time bytes.
4. Move coverage, history-fragment reads, unmerged-paths, and lost-req guard+facts onto warm threads with inline fallbacks; answer work-tree facts natively when the filesystem forces them.
5. Re-sweep pool widths after each read-path change (final: T4 for validation and recording).
6. Swap in ring SHA-256 (aarch64 extensions) and restructure scaffold-marker validation to one read per companion file.
7. Verify: byte-identical output, digest-identical caches, full suite, fmt/clippy/strict gates.

## Risks

- Mid-run drift: a file changed during the run could be recorded from memoised bytes — mitigated by design: the memo spans one run, the recorded hash is the validation-time hash, and the next run's replay mismatch re-validates (stale direction never skips).
- Thread-safety of shared memos: clones happen outside memo locks; warm threads are read-only and fall back inline on any failure.
- Output drift from reordering: warning order preserved explicitly (scaffold markers sorted by marker position); output verified byte-identical at every keep.
- Pool-width overfitting: widths re-swept after every read-path change rather than frozen.

## Constraints consulted

- `specs/hash_cache/hash_cache.3md`: cache is conservative on uncertainty (corrupt/unreadable = changed); prune bounds the cache. The prune fast path keeps that direction: only run-observed presence answers without a stat.
- `specs/util/util.3md`: keep the module dependency-light; confinement helpers stay centralized.
- `specs/change/change.3md`: change records stay readable by fresh sessions; verification ignores `.chough/` prefixes.
