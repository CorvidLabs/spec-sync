---
change: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
artifact: plan
---

# Plan

## Approach

Replace the entry-count cap in `parse_frontmatter` (src/parser.rs:355-378) with a byte
budget: track summed `content.len()` per entry, evict oldest-first (the existing
`clear()` becomes eviction of the oldest entries) until the new document fits, and skip
memoising a document whose own bytes exceed the budget. The budget is a constant in the
same spirit as the old 512 (order of a few MB — the 181-spec workload is a few MB total,
so behavior there is unchanged).

## Steps

1. Red-first tests in src/parser.rs unit tests: budget never exceeded across large-document inserts; oversized document parses every call and is not memoised; small-document hits still work.
2. Implement the byte-budget eviction in `parse_frontmatter`.
3. `cargo fmt --check`, `cargo clippy --quiet --all-targets -- -D warnings`.
4. Full suite: `cargo test --release` (all targets, `--skip fsmonitor`, git-signing workaround).
5. `specsync change check <id> --commit`, then review gate.

## Out of scope

- The run-scoped read memo byte budget (#1174, src/util.rs) — separate change.
- The confinement-handle cache (#1173) — separate change.
- Any speed claim or re-sweep of T4 widths.

## Risks

- Eviction order changes which entries survive; the memo is a pure cache, so misses only cost re-parse time.
- A pathologically large single spec (> budget) loses memoisation entirely; correct but slower. Budget sized so no real spec hits this.

## Constraints consulted

- .auto/ideas.md hard-won constraints (T4 widths frozen, coverage traversal off limits, digest semantics frozen, syscall/spawn cuts pay here).
- REQ-util-008 scan guards: any new read stays through the bounded read helper.
