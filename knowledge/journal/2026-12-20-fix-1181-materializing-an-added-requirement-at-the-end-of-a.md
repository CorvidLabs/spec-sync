---
id: 2026-12-20-fix-1181-materializing-an-added-requirement-at-the-end-of-a
title: "Fix #1181: materializing an ADDED requirement at the end of a…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T04:24:20Z
time: 2026-12-20T15:51:03Z
time: 2026-12-20T05:06:39Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-18-fix-1181-materialize-trailing-blank.md
  - .specsync/archive/changes/2026-12-19-fix-1181-materialize-trailing-blank/
record: .chough/archive/sessions/2026-12-18-fix-1181-materialize-trailing-blank.md
actor:
  - terminal: t1x6
---
# Fix #1181: materializing an ADDED requirement at the end of a…

Fix #1181: materializing an ADDED requirement at the end of a module's requirements.md must leave exactly one trailing newline so git diff --check passes

Why: leif decided "Approve the scope of fix-1181-materialize-trailing-blank (spec-sync #1181: materialized EOF newline)": "yes plan and implement" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'yes plan and implement', 2026-12-18 16:29 America/Denver); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-1181-materialize-trailing-blank as 0xLeif

Verified: REQ-change-eof-newline-002 (issue #1181): the one-trailing-newline rule holds for both line endings and materialization never re-trims pre-existing tail bytes.

Read more: [the story](../../.chough/archive/sessions/2026-12-18-fix-1181-materialize-trailing-blank.md) · [the archived change](../../.specsync/archive/changes/2026-12-19-fix-1181-materialize-trailing-blank/)
