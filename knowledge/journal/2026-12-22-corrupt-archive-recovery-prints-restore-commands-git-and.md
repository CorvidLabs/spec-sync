---
id: 2026-12-22-corrupt-archive-recovery-prints-restore-commands-git-and
title: Corrupt-archive recovery prints restore commands Git and SpecSync…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:48Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-13-929-931-literal-archive-recovery.md
  - .specsync/archive/changes/2026-11-24-print-archive-restore-steps-that-git-and-specsync-read-literally-with-control-bytes-shown-as-text/
record: .chough/archive/sessions/2026-11-13-929-931-literal-archive-recovery.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# Corrupt-archive recovery prints restore commands Git and SpecSync…

Corrupt-archive recovery prints restore commands Git and SpecSync read literally, with control bytes shown as text (#929, #930, #931)

Why: authorization is Leif's own approval ('Approve (Recommended)' for #929-931 as one PR, coordinator chat 2026-11-13T04:03Z, relayed by claude-code-t370); REQ-change-093 wording aligned; recorded natively as 0xLeif in relay form; file list grew under the standing file-list rule (04:35Z)

Verified: Refreshed onto main 3bebe8b0 with #990 and #1074, materialized again the #1086 way (history fragment; REQ-change-093 byte for byte the 11-13 text; no version bump or Change Log row). The ten red tests pass at the tip.

Read more: [the story](../../.chough/archive/sessions/2026-11-13-929-931-literal-archive-recovery.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-print-archive-restore-steps-that-git-and-specsync-read-literally-with-control-bytes-shown-as-text/)
