---
change: the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server
artifact: context
---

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
