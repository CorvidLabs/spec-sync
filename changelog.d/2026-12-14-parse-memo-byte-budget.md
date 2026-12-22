- The `parse_frontmatter` content memo is now bounded by a summed byte budget (4 MiB) over the
  documents it holds, not by an entry count with clear-on-overflow: on insert the oldest
  entries are evicted first until the new document fits, and a single document above the
  budget is never memoised. A long-lived process (such as the MCP server) can no longer grow
  the memo toward GBs with changing snapshots, while the CLI check-run workload (a few MB
  total) still memo-hits as before (#1175).
