---
id: 2026-12-22-when-specsync-s-isolated-git-refuses-a-repository-for-dubious
title: When SpecSync's isolated Git refuses a repository for dubious…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:55Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-20-909-safe-directory.md
  - .specsync/archive/changes/2026-11-24-pass-safe-directory-to-specsync-s-isolated-git-when-the-user-s-own-git-trusts-a-repository-owned-by-another-user/
record: .chough/archive/sessions/2026-11-20-909-safe-directory.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# When SpecSync's isolated Git refuses a repository for dubious…

When SpecSync's isolated Git refuses a repository for dubious ownership that the user's own Git trusts, pass safe.directory for its top level through a private temporary global file; otherwise refuse naming the git config command (#909, REQ-change-171; Leif's dialog choice of 2026-11-20 about 00:45Z, relayed via t4p, t4c and ss-lead t58)

Why: No new intent criterion: the approved definition proposes none. CHANGE-7 (be told the state and the single next thing to do) already covers reading a repository the user's Git trusts, and naming the command when it does not.

Verified: #1122 round one (Codex 2 P1 + 4 P2, corvid-agent's review, tester2's Linux run).

Read more: [the story](../../.chough/archive/sessions/2026-11-20-909-safe-directory.md) · [the archived change](../../.specsync/archive/changes/2026-11-24-pass-safe-directory-to-specsync-s-isolated-git-when-the-user-s-own-git-trusts-a-repository-owned-by-another-user/)
