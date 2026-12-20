---
change: fix-1193
artifact: context
---

# Context

## What led here

Jackdaw's 2026-12-19 session: `specsync change review` recorded, then any
chough command that writes `.chough/sessions/<session>/session.md` (checkpoint,
evidence add) staled the review and `ship` refused. Reopen-and-reclose with
nothing changed was the only way through.

## What a session picking this up mid-flight needs to know

- The verification staleness check already ignores `.chough/archive/`,
  `.chough/bugs/`, `.chough/sessions/` — find that ignore-set and make the
  review check read the same one (single source, so they cannot drift).
- The issue also notes the same ignore-set question applies to the
  `.specsync/sdd.json` warnings printed on every command; explicitly out of
  scope here.
- Related: chough #543 and spec-sync #1190 from the same friction wave.
- REQ allocation: cmd_change main max was 047 before fix-1190 (which claims
  048/049); this change claims REQ-cmd-change-050.