---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: testing
---

# Testing

- Full suite on the final tree, twice (mid-series and at the tip): **3358 passed, 0 failed** (`cargo test --release --bin specsync`, `--test-threads 6`). `change::tests::fsmonitor_*` skipped: it hangs from environmental git state on the test host (stray fsmonitor daemons + global `tag.gpgSign=true`/`gpg.format=ssh`), verified to fail identically at pre-series commits.
- Output identity: text and JSON verified byte-identical against the pre-change binary at every kept step; cached runs verified to replay ("Skipped N unchanged").
- Digest identity: the pre-878 stored-digest test is green with the ring backend; `sha256:<hex>` encoding unchanged.
- Targeted subsets green at the tip: util + hash_cache + commands (246), validator (87), change (1116, fsmonitor skipped), scaffold/marker/spec_history suites.
- Gates: `cargo fmt --check`, `cargo check`, `cargo clippy --release --all-targets -- -D warnings` clean; `specsync check --strict --require-coverage 100 --force` exits 0 (181/181 files, 100% LOC).
- Performance evidence: median-of-5 harness per keep; keep/discard decisions on order-alternated, position-controlled paired A/Bs (>=13 pairs) because the shared host oscillates on 30s-3min scales.
