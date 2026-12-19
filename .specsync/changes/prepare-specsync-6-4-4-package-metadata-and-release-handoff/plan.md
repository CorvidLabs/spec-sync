---
change: prepare-specsync-6-4-4-package-metadata-and-release-handoff
artifact: plan
---

# Plan

## Approach

Carry PR #1186's already-verified content under this change: the version
metadata, pins and changelog are written; this change supplies the lifecycle
coverage so the gate lets them merge. No further product edits beyond what
#1186 already holds, unless review names a gap.

## Risks

Low: mechanical version surfaces, all validated. The one judgment call (spec
version-pin files touched directly with no open change owning them) is
resolved by this change existing.

## Constraints consulted

none

## Out of scope

- Advancing published-version pins (action.yml default, PUBLISHED_ACTION_DEFAULT,
  github-action.md default row): open PR #1178's scope.
- docs/releases/6.4.4.md handoff doc (not required by validators; can follow).

## Steps

1. Commit the release content already on the branch under this change's
   coverage (content is in PR #1186, commit 150f9892).
2. `specsync change check <id> --commit` so verification evidence binds to
   the committed tree.
3. Review, ship/archive inside the release PR, then CI green, squash-merge.
4. Publish: annotated v6.4.4-rc.1 on the merged commit, qualify, promote via
   workflow_dispatch, verify the minted v6.4.4 release and assets.
