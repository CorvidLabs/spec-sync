---
id: 2026-12-22-the-workflow-v2-baseline-history-probe-reads-the-baseline-path
title: The workflow-v2 baseline history probe reads the baseline path literally
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:47Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-13-1074-literal-baseline-history-probe.md
  - .specsync/archive/changes/2026-11-24-the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally/
record: .chough/archive/sessions/2026-11-13-1074-literal-baseline-history-probe.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# The workflow-v2 baseline history probe reads the baseline path literally

The workflow-v2 baseline history probe reads the baseline path literally, so a pathspec-magic project folder keeps its history (#1074)

Why: authorization is Leif's own scope approval ('#1074 + #1075 (new)', coordinator chat 2026-11-13T04:39Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form

Verified: Refreshed onto main 3bebe8b0 with #929 and #990; the red test passes at the tip. fledge lanes run verify at 17e42ce1 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 8m40s, 3084 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed.

Read more: [the story](../../.chough/archive/sessions/2026-11-13-1074-literal-baseline-history-probe.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally/)
