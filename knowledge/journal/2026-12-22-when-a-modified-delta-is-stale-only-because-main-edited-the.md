---
id: 2026-12-22-when-a-modified-delta-is-stale-only-because-main-edited-the
title: When a MODIFIED delta is stale only because main edited the same…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:52Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-19-1085-rebase-stale-delta.md
  - .specsync/archive/changes/2026-11-24-rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval/
record: .chough/archive/sessions/2026-11-19-1085-rebase-stale-delta.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# When a MODIFIED delta is stale only because main edited the same…

When a MODIFIED delta is stale only because main edited the same requirement, change check merges base, main and the delta word by word; non-overlapping edits rebase the delta automatically, keep the approval and record the rebase; overlapping edits are refused as today (#1085, Leif's approval on the issue, relayed by hc t4c)

Why: Authorization: Leif approved spec-sync #1085 on 2026-11-18, written on the issue as 'Leif's decision (2026-11-18): approved.', relayed to this agent by hc t4c as his scope approval; limits: no release, tag or publish, no merge without his relayed yes

Verified: History rewritten onto the corrected main (M2' 7d8370f4); trees unchanged. change check --commit re-recorded verification on the new history (ebfdfecc, 1f34c955).

Read more: [the story](../../.chough/archive/sessions/2026-11-19-1085-rebase-stale-delta.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval/)
