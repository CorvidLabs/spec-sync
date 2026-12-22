---
id: 2026-12-22-a-path-under-an-exclude-dirs-entry-is-not-source-for-the
title: A path under an exclude_dirs entry is not source for the…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:51Z
kind: shipped
links:
  - .chough/archive/sessions/2026-11-19-1083-excluded-dirs-ignored-paths.md
  - .specsync/archive/changes/2026-11-23-a-path-under-an-exclude-dirs-entry-is-not-source-for-the-verification-ignored-paths-overlap-rule/
record: .chough/archive/sessions/2026-11-19-1083-excluded-dirs-ignored-paths.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# A path under an exclude_dirs entry is not source for the…

A path under an exclude_dirs entry is not source for the verification_ignored_paths overlap rule (#1083, P2; Leif's 'Approve as written' of the definition, relayed via t4c and ss-lead t58, 2026-11-19 about 14:19Z)

Why: No new intent criterion: the approved definition proposes none, since #1083 narrows one refusal of REQ-change-115 exactly as Leif's decision words it. SETUP-2.b (I can say where my sources live) is the existing criterion the refusal broke: a project that excludes .chough from its sources could not keep Chough's records out of verification.

Verified: History rewritten onto the corrected main (M2' 7d8370f4); trees unchanged. change check --commit re-recorded verification on the new history (fff975d2, 0df8f8e9).

Read more: [the story](../../.chough/archive/sessions/2026-11-19-1083-excluded-dirs-ignored-paths.md) · [the archived change](../../.specsync/archive/changes/2026-11-23-a-path-under-an-exclude-dirs-entry-is-not-source-for-the-verification-ignored-paths-overlap-rule/)
