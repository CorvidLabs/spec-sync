---
id: 2026-12-22-the-cutoff-check-probes-the-archive-root-with-a-literal
title: The cutoff check probes the archive root with a literal pathspec
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:50Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-13-990-literal-cutoff-archive-root.md
  - .specsync/archive/changes/2026-11-24-the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path/
record: .chough/archive/sessions/2026-11-13-990-literal-cutoff-archive-root.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# The cutoff check probes the archive root with a literal pathspec

The cutoff check probes the archive root with a literal pathspec, so a project folder named like pathspec magic is not reported unreadable (#990)

Why: authorization is Leif's own scope approval ('#990 odd folder names', coordinator chat 2026-11-13T04:03Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form

Verified: Refreshed onto main 3bebe8b0 with #929 and #1074; the red test passes at the tip. fledge lanes run verify at 17e42ce1 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 8m40s, 3084 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed.

Read more: [the story](../../.chough/archive/sessions/2026-11-13-990-literal-cutoff-archive-root.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path/)
