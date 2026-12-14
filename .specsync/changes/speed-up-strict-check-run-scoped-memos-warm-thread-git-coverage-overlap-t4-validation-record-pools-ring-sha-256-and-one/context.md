---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: context
---

# Context

- Developed as a measured autoresearch loop; every step's evidence lives in the run log (paired A/B verdicts, probe windows, ablation matrices). Result: 744ms -> 102ms median (-86.3%) on the reference host, byte-identical output at every keep.
- Key files: `src/util.rs` (read/hash/stat/dir/parse memos, native work-tree facts), `src/commands/check.rs` (warm threads, record flow), `src/commands/mod.rs` (validation pool), `src/hash_cache.rs` (memoised digests, prune fast path, ring backend), `src/validator/consumed_by_re.rs` (scaffold one-read restructure).
- Status: complete; full suite green twice; fmt/clippy/strict gates green; PR #1172.
- Known environmental issue (not code): `change::tests::fsmonitor_*` hangs on hosts with stray git fsmonitor daemons or global gpg-signing config; verified pre-existing at pre-series commits.
