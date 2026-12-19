---
change: prepare-specsync-6-4-4-package-metadata-and-release-handoff
artifact: context
---

# Context

## What led here

Release PR #1186 (release/6.4.4) is content-complete and every version
validator passes, but the repo's lifecycle gate refuses: the meaningful
changed paths are not covered by an active change. Every past release did
this in-PR with an operations change (the archived
prepare-specsync-6-4-3-package-metadata-and-release-handoff); #1177's commit
message records hitting this same gate.

## What a session picking this up mid-flight needs to know

- Operations-only: no module contract changes (no_spec_change declared with
  the rationale recorded at creation).
- Publish path is the qualified one (what 6.4.3 shipped): annotated
  v6.4.4-rc.1 on the merged commit, release.yml qualifies, then
  `gh workflow run release.yml -f rc_tag=v6.4.4-rc.1` promotes and mints the
  final annotated v6.4.4. A plain v* tag triggers nothing.
- Published-version pins (action.yml default 6.4.2, PUBLISHED_ACTION_DEFAULT,
  the github-action.md default row) stay untouched: advancing them is open
  PR #1178's scope, deliberately not preempted.
- Leif approved this scope and the publish path in his chat session
  (2026-12-18, "ok i approve all", recorded at this change's scope gate).
