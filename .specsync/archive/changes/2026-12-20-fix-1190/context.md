---
change: fix-1190
artifact: context
---

# Context

## What led here

2026-12-19, two sessions in one day:

1. Caught pre-ship: a release-ops change listed docs paths that do not exist
   (the real files live under `site/src/content/`); `ship-status` said "ready
   to finalize" and only a self-initiated `change audit --strict` named the
   gap.
2. Caught post-ship: affected_paths recorded as a prose sentence; the archive
   tip pushed, CI's Lifecycle gate failed on the archive commit, and the
   repair required editing the archived change's state.json plus a repair
   commit.

## What a session picking this up mid-flight needs to know

- The coverage comparison already exists in `change audit --strict`
  (meaningful changed paths vs affected_paths). The fix reuses it in
  ship-status; do not write a second implementation.
- Path validation must accept existing directory prefixes (e.g.
  `site/src/content/`) — real repos declare prefixes, not only files.
- Archived changes are immutable intent; validation applies at new/ready and
  audit/ship-status reads, never as a rewrite of archived records.
- Related: chough #543 (the chough-side sibling friction), spec-sync #1193
  (review staleness) — same 2026-12-19 wave.
- REQ allocation: spec-sync main max is REQ-change-177 (verified); this change
  adds REQ-change-178 and REQ-cmd-change-048/049 (cmd_change max was 047).