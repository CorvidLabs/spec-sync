---
id: 2026-12-14-the-parse-frontmatter-content-memo-is-bounded-by-summed
title: The parse_frontmatter content memo is bounded by summed document bytes
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-14
time: 2026-12-14T14:31:35Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-14-2026-12-14-1175-parse-memo-byte-cap.md
  - .specsync/archive/changes/2026-12-14-the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server/
record: .chough/archive/sessions/2026-12-14-2026-12-14-1175-parse-memo-byte-cap.md
actor:
  - terminal: t1t7
---
# The parse_frontmatter content memo is bounded by summed document bytes

The parse_frontmatter content memo is bounded by summed document bytes, not entry count, so a long-lived MCP server cannot grow it unboundedly with large documents (#1175, REQ-util-008 scope: src/parser.rs)

Why: leif decided "Scope approval for the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server (issue #1175: parse memo byte budget)": "yes" (pi chat (this session), message 'yes', 2026-12-14); recorded by GLM-5.3-Flash orchestrator (pi, omlx); a relayed claim, not authenticated; ran specsync change approve the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server as 0xLeif

Read more: [the story](../../.chough/archive/sessions/2026-12-14-2026-12-14-1175-parse-memo-byte-cap.md) · [the archived change](../../.specsync/archive/changes/2026-12-14-the-parse-frontmatter-content-memo-is-bounded-by-summed-document-bytes-not-entry-count-so-a-long-lived-mcp-server/)
