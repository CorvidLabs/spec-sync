---
id: 2026-12-22-in-a-shallow-clone
title: In a shallow clone
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:53Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-20-1072-shallow-clone.md
  - .specsync/archive/changes/2026-11-23-in-a-shallow-clone-name-git-fetch-unshallow-origin-in-every-lifecycle-history-refusal-and-refuse-change-new-before/
record: .chough/archive/sessions/2026-11-20-1072-shallow-clone.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# In a shallow clone

In a shallow clone, every lifecycle-history refusal says the clone is shallow and names git fetch --unshallow origin, and change new refuses before writing (#1072, REQ-change-173; Leif's dialog choices of 2026-11-20 about 00:45Z, relayed via t4p, t4c and ss-lead t58)

Why: No new intent criterion: the approved definition proposes none. CHANGE-7 (be told the single next thing to do) and CHANGE-1 (open a change) already cover naming the fetch in a shallow clone and refusing change new before it writes.

Verified: #1072 (REQ-change-173, REQ-cmd-change-044): in depth-1 and depth-2 clones of an adopted project change new refuses naming the shallow clone and git fetch --unshallow origin and leaves no workspace; status, check and audit name the fetch; after the fetch they pass; a full clone keeps the baseline message; text status in a clone deep enough for the baseline gives the shallow…

Read more: [the story](../../.chough/archive/sessions/2026-11-20-1072-shallow-clone.md) · [the archived change](../../.specsync/archive/changes/2026-11-23-in-a-shallow-clone-name-git-fetch-unshallow-origin-in-every-lifecycle-history-refusal-and-refuse-change-new-before/)
