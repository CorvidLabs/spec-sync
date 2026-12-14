---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: research
---

# Research

- Host characterisation (shared macOS arm64): external load oscillates 10-35 on 30s-3min scales (co-located inference + system daemons); single-binary measurement windows are untrustworthy, so all keep/discard decisions use interleaved, order-alternated, position-controlled paired A/Bs; a first-vs-second run position effect of ~±20ms was measured and is controlled for.
- Read census (instrumentation, since removed): ~4,700 opens / ~914 distinct paths per run before memos (spec.md read 11x, companions 7x, sources 5x, config 127x).
- Git spawn costs on this host: ~11ms (rev-parse/symbolic-ref), ~22ms (diff --diff-filter=U); the strict path previously paid several serially.
- Dead ends with evidence: open-walk/syscall-count reduction (kernel dcache makes repeats cheap; two attempts washed), export-scan memo (redundant non-syscall work is cheap here), stat memo at low repeat counts (+5.3ms), `contains()` prescan for markers (+6ms), naive full-width parallelism pre-cache-fix (5x slower from lock convoys).
- threemd 2.2.1 has no validity-only parse API; the ~10ms 3md parse cost stays.
