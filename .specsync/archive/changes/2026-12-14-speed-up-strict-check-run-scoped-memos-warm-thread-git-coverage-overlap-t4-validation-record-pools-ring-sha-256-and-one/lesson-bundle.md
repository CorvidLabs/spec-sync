# Lesson bundle: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Speed up strict check: run-scoped memos, warm-thread git/coverage overlap, T4 validation+record pools, ring SHA-256, and one-read-per-file scaffold markers cut check --strict --force from 744ms to 102ms median with byte-identical output
- **Kind**: Refactor
- **Specs**: hash_cache, util, change, cmd_check, commands, exports, merge, parser, validator
- **Paths**: Cargo.lock, Cargo.toml, specs/change/change.spec.md, specs/hash_cache/hash_cache.spec.md, specs/util/util.spec.md, src/change/spec_history.rs, src/change/vanished_requirements.rs, src/commands/check.rs, src/commands/mod.rs, src/exports/mod.rs, src/hash_cache.rs, src/merge.rs, src/parser.rs, src/util.rs, src/validator/consumed_by_re.rs
- **Acceptance**: specsync check --strict --force exits 0 with byte-identical text and JSON output versus the pre-change binary on this repository; cached runs still replay unchanged specs; the full test suite passes (3358 passed, 0 failed); median runtime on the reference host is at or below 110ms, down from 744ms

## Evidence

- Verification commit: `8ae20e1dea4c446a1a87abfd0a342a3ac23d19bd`
- Base commit: `35f705f657c28edb023f69f22e801ed0c9d8d7b4`
- Verified by: `specsync check --spec change --spec cmd_check --spec commands --spec exports --spec hash_cache --spec merge --spec parser --spec util --spec validator`

## From the change's context.md

# Context

- Developed as a measured autoresearch loop; every step's evidence lives in the run log (paired A/B verdicts, probe windows, ablation matrices). Result: 744ms -> 102ms median (-86.3%) on the reference host, byte-identical output at every keep.
- Key files: `src/util.rs` (read/hash/stat/dir/parse memos, native work-tree facts), `src/commands/check.rs` (warm threads, record flow), `src/commands/mod.rs` (validation pool), `src/hash_cache.rs` (memoised digests, prune fast path, ring backend), `src/validator/consumed_by_re.rs` (scaffold one-read restructure).
- Status: complete; full suite green twice; fmt/clippy/strict gates green; PR #1172.
- Known environmental issue (not code): `change::tests::fsmonitor_*` hangs on hosts with stray git fsmonitor daemons or global gpg-signing config; verified pre-existing at pre-series commits.

## From the change's design.md

# Design

Four mechanisms, each verified independently by order-alternated, position-controlled paired A/B (13-17 pairs) on the shared host:

1. **Run-scoped memos** (`src/util.rs`): `begin_consistent_reads`/`end_consistent_reads` open a span in which confined reads, file hashes, high-repeat stats, directory listings, and frontmatter parses are memoised by path (content, digest, `Arc<Vec<u8>>` clone-outside-lock). The record phase reads through the content memo so recorded digests bind validation-time bytes (R4); the span ends before any live-tree consumer that must observe drift. `--fix` never enables it (R5).
2. **Warm threads**: the coverage measurement, history-fragment listings/contents, the unmerged-paths cache, and the lost-requirements repository guard + default-branch facts run on background threads launched before or under earlier phases and joined at their original consumption points. Any failure falls back to the inline path. The strict path ends with zero serial git spawns: work-tree toplevel/git-dir is answered natively from the filesystem when it is forced (root-owned, complete `.git` skeleton, no `GIT_*` env, owner == euid); anything uncertain falls back to the spawn.
3. **Bounded pools**: per-spec validation and snapshot recording run on dedicated rayon pools clamped to 4 threads (width re-swept post-memo: T4 wins, confirmed three times; T3/T5 wash-or-worse).
4. **Less repeated work**: SHA-256 via `ring`'s aarch64 crypto extensions (digests byte-identical); scaffold-marker validation reads each companion file once per spec instead of once per marker; `update_cache` reuses digests observed by the record phase; the prune fast path answers presence from run-observed entries; the unmerged-paths probe is deduped under the cache lock.

Rejected after measurement: ring in the pre-memo era (hashing was <1%), parent-dir handle cache, open-walk reduction, export-scan memo, stat-memo routing at low repeat counts, `contains()` prescans for markers, coverage-warm retirement under core pressure (warm wins by 18ms even starved).

## From the change's testing.md

# Testing

- Full suite on the final tree, twice (mid-series and at the tip): **3358 passed, 0 failed** (`cargo test --release --bin specsync`, `--test-threads 6`). `change::tests::fsmonitor_*` skipped: it hangs from environmental git state on the test host (stray fsmonitor daemons + global `tag.gpgSign=true`/`gpg.format=ssh`), verified to fail identically at pre-series commits.
- Output identity: text and JSON verified byte-identical against the pre-change binary at every kept step; cached runs verified to replay ("Skipped N unchanged").
- Digest identity: the pre-878 stored-digest test is green with the ring backend; `sha256:<hex>` encoding unchanged.
- Targeted subsets green at the tip: util + hash_cache + commands (246), validator (87), change (1116, fsmonitor skipped), scaffold/marker/spec_history suites.
- Gates: `cargo fmt --check`, `cargo check`, `cargo clippy --release --all-targets -- -D warnings` clean; `specsync check --strict --require-coverage 100 --force` exits 0 (181/181 files, 100% LOC).
- Performance evidence: median-of-5 harness per keep; keep/discard decisions on order-alternated, position-controlled paired A/Bs (>=13 pairs) because the shared host oscillates on 30s-3min scales.

## Where these lessons go

- `specs/hash_cache/hash_cache.3md`
- `specs/util/util.3md`
- `specs/change/change.3md`
- `specs/cmd_check/cmd_check.3md`
- `specs/commands/commands.3md`
- `specs/exports/exports.3md`
- `specs/merge/merge.3md`
- `specs/parser/parser.3md`
- `specs/validator/validator.3md`
