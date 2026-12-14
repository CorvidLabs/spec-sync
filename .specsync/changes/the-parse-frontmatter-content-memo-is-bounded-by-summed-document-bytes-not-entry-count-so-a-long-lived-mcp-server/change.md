---
id: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
state: verifying
type: feature
base_commit: 93bd35042adca0b185cf9615038bb42c0b8c4ca9
---

# The-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server-cannot-grow-it-unboundedly

## Intent

the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server-cannot-grow-it-unboundedly

## Affected Canonical Specs

- `parser`

## Acceptance Criteria

- AC1: the parse_frontmatter content memo is bounded by a summed byte budget over memoised documents, not entry count alone. AC2: documents above a size threshold are not memoised (or evict per the budget); repeated large snapshots never grow the memo past the budget. AC3: CLI check-run behavior is unchanged (same memo hits on the 181-spec workload); cargo test --release all targets passes.

## No-spec Rationale

Not applicable
