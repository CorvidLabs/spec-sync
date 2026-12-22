---
id: 2026-12-22-the-archive-ci-job-fetches-full-history
title: The Archive CI job fetches full history
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:49Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-13-965-archive-job-sees-default-branch.md
  - .specsync/archive/changes/2026-11-24-the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship/
record: .chough/archive/sessions/2026-11-13-965-archive-job-sees-default-branch.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# The Archive CI job fetches full history

The Archive CI job fetches full history, so it sees the default branch and never tells a stale copy of an upstream archive to ship (#965)

Why: authorization is Leif's own scope approval ('#965 CI archive check', coordinator chat 2026-11-13T04:39Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form

Verified: Refreshed onto main 3bebe8b0 with #945 and #961; test-required-ci-gate.py passes all 38 tests at the tip. fledge lanes run verify at e816e662 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 10m29s, 3079 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed.

Read more: [the story](../../.chough/archive/sessions/2026-11-13-965-archive-job-sees-default-branch.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship/)
