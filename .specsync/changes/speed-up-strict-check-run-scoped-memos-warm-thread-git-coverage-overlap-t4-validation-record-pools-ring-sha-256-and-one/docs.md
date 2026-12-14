---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: docs
---

# Docs

- Public API tables updated where exports changed (run-memo controls in `specs/util/util.spec.md`, hash memo surface in `specs/hash_cache/hash_cache.spec.md`, history/lost-req additions in `specs/change/change.spec.md`), kept in sync via `specsync check --fix` and manual table edits; `specsync check --strict` passes with zero warnings.
- Lesson planes (`*.3md`) carry the durable findings: memo staleness direction, TOCTOU-through-memo safety, pool-width-is-host-dependent, warm-thread fallback semantics.
- No user-facing CLI or output documentation changes (behavior is identical by construction).
