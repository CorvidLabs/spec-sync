---
id: 2026-12-20-fix-1190-affected-paths-must-be-real-paths
title: "Fix 1190: affected_paths must be real paths"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T05:06:28Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-fix-1190.md
  - .specsync/archive/changes/2026-12-20-fix-1190/
record: .chough/archive/sessions/2026-12-19-fix-1190.md
actor:
  - terminal: t1x6
---
# Fix 1190: affected_paths must be real paths

Fix 1190: affected_paths must be real paths — validate at change new/ready, ship-status runs audit's coverage check

Why: 0xLeif decided "Approve the scope of fix-1190: REQ-change-178 + REQ-cmd-change-048 (affected_paths must be existing repo-relative paths or allowed existing directory prefixes — refuse at change new, finding at change ready, prose entries warn at approve/check) and REQ-cmd-change-049 (ship-status runs audit's meaningful-paths coverage check and reports ready only when coverage passes, naming uncovered paths as a blocker)": "I approve and yes let's try those" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved wave-2 batch 1 (t27g report in chat: chough #543, spec-sync #1190, #1193, hi #28 rider); this is batch item 2's scope gate, text relayed verbatim in t27g's 13:5x report and matches the plan item); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran…

Read more: [the story](../../.chough/archive/sessions/2026-12-19-fix-1190.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-1190/)
