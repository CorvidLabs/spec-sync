# Lesson bundle: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: The-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server-cannot-grow-it-unboundedly
- **Kind**: Feature
- **Specs**: parser
- **Paths**: src/parser.rs, tests, specs/parser, changelog.d
- **Acceptance**: AC1: the parse_frontmatter content memo is bounded by a summed byte budget over memoised documents, not entry count alone. AC2: documents above a size threshold are not memoised (or evict per the budget); repeated large snapshots never grow the memo past the budget. AC3: CLI check-run behavior is unchanged (same memo hits on the 181-spec workload); cargo test --release all targets passes.

## Evidence

- Verification commit: `9fde7c5d3a437e7539408e3c03b5367e798f7d6c`
- Base commit: `93bd35042adca0b185cf9615038bb42c0b8c4ca9`
- Verified by: `specsync check --spec parser`

## From the change's context.md

# Context

From #1175 (Codex bot review finding 3216083330, triaged with Leif, deferred from the
#1172 merge): the content-keyed `parse_frontmatter` memo caps at 512 entries but holds
full parsed documents keyed by full document bytes. Fine for a CLI run (~181 specs, a few
MB), unbounded in bytes for a long-lived MCP server whose snapshots change between calls:
each refill can hold a fresh set of large documents, growing toward GBs.

Constraints consulted (from .auto/ideas.md and the 58-experiment session): do not re-sweep
the T4 validation/record-pool widths; coverage traversal is off limits; digest semantics
are frozen; on this host only syscall/spawn-count cuts pay. This change is a memory bound,
not a speed claim, so no A/B benchmark is required beyond confirming the CLI workload's
hit rate is unchanged.

Review round 2 (glm53-reviewer) found a race: the get-then-insert in `parse_frontmatter`
is not atomic, so two threads could both miss and insert the same content, double-counting
its bytes and leaving a stale order slot (over-eviction). Fixed in `FrontmatterMemo::insert`
by removing the previous entry and its order position before inserting; pinned by
`duplicate_insert_does_not_double_count` and `duplicate_inserts_and_evictions_keep_accounting_exact`.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| `REQ-parser-005` | `memo_summed_bytes_never_exceeds_budget`, `oversized_document_is_not_memoised`, `oversized_document_parses_correctly_on_every_call`, `small_document_memo_hit_unchanged`, `malformed_results_still_memoised`, `duplicate_insert_does_not_double_count`, and `duplicate_inserts_and_evictions_keep_accounting_exact`, all in the `tests` module of `src/parser.rs` |

- Unit tests (src/parser.rs tests module): budget bound, oversized-document no-memoise, small-hit unchanged — red first.
- Full suite: `cargo test --release` all targets including tests/integration.rs, with `--skip fsmonitor` and the git-signing workaround env.
- Environments: local-macos-arm64; CI linux lane runs on push.

## Where these lessons go

- `specs/parser/parser.3md`
