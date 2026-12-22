---
id: 2026-12-22-the-upstream-archive-lookup-reads-tree-entries-as-bytes-and
title: The upstream archive lookup reads tree entries as bytes and knows an…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:48Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-13-945-961-upstream-archive-lookup.md
  - .specsync/archive/changes/2026-11-24-the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream/
record: .chough/archive/sessions/2026-11-13-945-961-upstream-archive-lookup.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# The upstream archive lookup reads tree entries as bytes and knows an…

The upstream archive lookup reads tree entries as bytes and knows an archive HEAD already holds after an upstream merge (#945, #961)

Why: authorization is Leif's own scope approval ('#945 + #961 (one PR)', coordinator chat 2026-11-13T04:39Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form

Verified: Supersedes the #945 entry recorded at 0e9977c2 for where the real-flow test lives. change audit --strict refused tests/integration/archived_upstream.rs (not among #945's declared paths), so the pushed 77723e4f fails the strict audit.

Read more: [the story](../../.chough/archive/sessions/2026-11-13-945-961-upstream-archive-lookup.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream/)
