---
id: 2026-12-22-the-lost-requirements-check
title: The lost-requirements check
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:54Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-20-1112-lost-requirements-followups.md
  - .specsync/archive/changes/2026-11-24-make-the-lost-requirements-check-read-only-the-reference-s-canonical-files-spare-archived-changes-report-beside-a/
record: .chough/archive/sessions/2026-11-20-1112-lost-requirements-followups.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# The lost-requirements check

The lost-requirements check (REQ-change-169) reads only what was canonical at the reference, blocks only changes that can still move, runs in the audit whatever a change's own errors, and says it cannot tell when a requirements directory cannot be read (#1112, #1113, #1116, #1117; definition drafted for t4c's scope check under Leif's standing OK)

Why: No new intent criterion: the confirmed definition proposes none.

Verified: #1134 Codex round two (one P2).

Read more: [the story](../../.chough/archive/sessions/2026-11-20-1112-lost-requirements-followups.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-make-the-lost-requirements-check-read-only-the-reference-s-canonical-files-spare-archived-changes-report-beside-a/)
