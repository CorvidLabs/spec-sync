---
change: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
artifact: requirements
---

# Requirements

Adds REQ-parser-005 to specs/parser/requirements.md (see deltas/parser.md): the parse
memo is bounded by summed document bytes with oldest-first eviction and a no-memoise rule
for single documents above the budget. No existing requirement is modified.
