---
id: 2026-12-20-fix-1184-archive-gate-must-distinguish-zero-change-workspaces
title: "Fix #1184: archive gate must distinguish zero change workspaces from…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T04:24:21Z
time: 2026-12-20T15:51:04Z
time: 2026-12-20T05:06:39Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-fix-1184-zero-changes.md
  - .specsync/archive/changes/2026-12-19-fix-1184-zero-changes/
record: .chough/archive/sessions/2026-12-19-fix-1184-zero-changes.md
actor:
  - terminal: t1x6
---
# Fix #1184: archive gate must distinguish zero change workspaces from…

Fix #1184: archive gate must distinguish zero change workspaces from all-archived

Why: 0xLeif decided "Approve the scope of fix-1184-zero-changes": "ok i approve all" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'ok i approve all', 2026-12-18 18:23 America/Denver); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-1184-zero-changes as 0xLeif

Verified: Red-first on both sides of the in-step pair, then green: .github/scripts/test-archive-readiness.sh exit 1 before the fix, 0 after; cargo test --bin specsync zero_change_workspaces exit 101 before, 0 after; cargo test --bin specsync commands::change 70 passed exit 0; cargo build 0; cargo fmt --check 0; specsync check --strict 0 (100% coverage); fledge lanes run pre-push 0.

Read more: [the story](../../.chough/archive/sessions/2026-12-19-fix-1184-zero-changes.md) · [the archived change](../../.specsync/archive/changes/2026-12-19-fix-1184-zero-changes/)
