---
id: 2026-12-22-in-a-partial-clone
title: In a partial clone
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:54Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-20-1077-partial-clone-fetch.md
  - .specsync/archive/changes/2026-11-23-download-the-history-objects-a-partial-clone-lacks-in-one-fetch-with-the-user-s-own-git-before-specsync-reads-them/
record: .chough/archive/sessions/2026-11-20-1077-partial-clone-fetch.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# In a partial clone

In a partial clone, SpecSync downloads every history object its reads need in one fetch run with the user's own Git, never prompting and bounded at 60 s, and refuses naming one git fetch when that fails (#1077, REQ-change-172 option 1; Leif's dialog choice of 2026-11-20 about 00:45Z and 'yes to all 3' about 01:00Z, relayed via t4c and ss-lead t58)

Why: No new intent criterion: the approved definition proposes none. CHANGE-7 (be told the state and the single next thing to do) covers reading a partial clone's history, and naming one fetch when the download fails.

Verified: #1122 Codex round two (2 P2) plus two gaps the rule-3 runs found in the same download. Red first fe275bdb, 24d64637 and ed3495d5; fixes 158e3654, f4617e03 and 2917f7d6: the one fetch lists .specsync.toml, specsync.json and specsync-registry.toml beside .specsync; the printed recovery is printf '%s\n' <oid> ...

Read more: [the story](../../.chough/archive/sessions/2026-11-20-1077-partial-clone-fetch.md) · [the archived change](../../.specsync/archive/changes/2026-11-23-download-the-history-objects-a-partial-clone-lacks-in-one-fetch-with-the-user-s-own-git-before-specsync-reads-them/)
