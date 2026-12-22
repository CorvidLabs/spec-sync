---
id: 2026-12-22-change-audit-reports-a-delta-item-that-targets-the-frozen
title: change audit reports a delta item that targets the frozen Change Log
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:52Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-19-1090-audit-change-log-delta.md
  - .specsync/archive/changes/2026-11-23-change-audit-reports-a-delta-item-that-targets-the-frozen-change-log/
record: .chough/archive/sessions/2026-11-19-1090-audit-change-log-delta.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# change audit reports a delta item that targets the frozen Change Log

change audit reports a delta item that targets the frozen Change Log (#1090, P2; Leif's 'Approve as written' of the definition, relayed via t4c and ss-lead t58, 2026-11-19 about 14:19Z)

Why: No new intent criterion: the approved definition proposes none. CHANGE-11.b already asks that the project health check (audit) reports the same problem check refuses; #1090 applies it to REQ-change-159's Change Log refusal.

Verified: Red first: 40f19ea4's tests failed on main (M2' 7d8370f4): the audit reported nothing for an active change whose approved delta targets the frozen Change Log, and reported the stale base instead of the Change Log item for a change with both; the archive case is pinned. Fix 134325a0: the audit asks refuse_change_log_delta_items where change check asks it. All 24 tests in stale_modified_delta.rs pass.

Read more: [the story](../../.chough/archive/sessions/2026-11-19-1090-audit-change-log-delta.md) · [the archived change](../../.specsync/archive/changes/2026-11-23-change-audit-reports-a-delta-item-that-targets-the-frozen-change-log/)
