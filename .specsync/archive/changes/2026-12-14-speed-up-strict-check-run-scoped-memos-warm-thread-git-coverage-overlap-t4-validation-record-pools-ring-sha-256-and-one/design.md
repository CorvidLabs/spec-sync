---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: design
---

# Design

Four mechanisms, each verified independently by order-alternated, position-controlled paired A/B (13-17 pairs) on the shared host:

1. **Run-scoped memos** (`src/util.rs`): `begin_consistent_reads`/`end_consistent_reads` open a span in which confined reads, file hashes, high-repeat stats, directory listings, and frontmatter parses are memoised by path (content, digest, `Arc<Vec<u8>>` clone-outside-lock). The record phase reads through the content memo so recorded digests bind validation-time bytes (R4); the span ends before any live-tree consumer that must observe drift. `--fix` never enables it (R5).
2. **Warm threads**: the coverage measurement, history-fragment listings/contents, the unmerged-paths cache, and the lost-requirements repository guard + default-branch facts run on background threads launched before or under earlier phases and joined at their original consumption points. Any failure falls back to the inline path. The strict path ends with zero serial git spawns: work-tree toplevel/git-dir is answered natively from the filesystem when it is forced (root-owned, complete `.git` skeleton, no `GIT_*` env, owner == euid); anything uncertain falls back to the spawn.
3. **Bounded pools**: per-spec validation and snapshot recording run on dedicated rayon pools clamped to 4 threads (width re-swept post-memo: T4 wins, confirmed three times; T3/T5 wash-or-worse).
4. **Less repeated work**: SHA-256 via `ring`'s aarch64 crypto extensions (digests byte-identical); scaffold-marker validation reads each companion file once per spec instead of once per marker; `update_cache` reuses digests observed by the record phase; the prune fast path answers presence from run-observed entries; the unmerged-paths probe is deduped under the cache lock.

Rejected after measurement: ring in the pre-memo era (hashing was <1%), parent-dir handle cache, open-walk reduction, export-scan memo, stat-memo routing at low repeat counts, `contains()` prescans for markers, coverage-warm retirement under core pressure (warm wins by 18ms even starved).
