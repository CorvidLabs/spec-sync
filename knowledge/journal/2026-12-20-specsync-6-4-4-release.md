---
id: 2026-12-20-specsync-6-4-4-release
title: SpecSync 6.4.4 release
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T04:24:21Z
time: 2026-12-20T15:51:04Z
time: 2026-12-20T05:06:39Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-rel-644-release-ops.md
  - .specsync/archive/changes/2026-12-19-prepare-specsync-6-4-4-package-metadata-and-release-handoff/
record: .chough/archive/sessions/2026-12-19-rel-644-release-ops.md
actor:
  - terminal: t1x6
---
# SpecSync 6.4.4 release

SpecSync 6.4.4 release: operations change covering the release PR #1186 paths (package metadata, pins, changelog) so the lifecycle gate passes; publish via the qualified rc path

Why: 0xLeif decided "Approve the scope of prepare-specsync-6-4-4-package-metadata-and-release-handoff (SpecSync 6.4.4 release operations, qualified rc publish path)": "ok i approve all" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'ok i approve all', 2026-12-18 18:23 America/Denver); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve prepare-specsync-6-4-4-package-metadata-and-release-handoff as 0xLeif

Verified: Release 6.4.4 version surfaces consistent: validate-release-version.py exit 0 (red exit 1 before pin moves), validate-workflow-runtime-pins.py exit 0, test-validate-release-candidate.py 67 tests OK, fledge pre-push PASS 18s (fmt, check, 62 specs, 100% coverage)

Read more: [the story](../../.chough/archive/sessions/2026-12-19-rel-644-release-ops.md) · [the archived change](../../.specsync/archive/changes/2026-12-19-prepare-specsync-6-4-4-package-metadata-and-release-handoff/)
