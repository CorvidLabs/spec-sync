---
change: prepare-specsync-6-4-3-package-metadata-and-release-handoff
artifact: plan
---

# Plan

## Approach

Cover the 6.4.3 candidate pins with one operations change that declares no canonical spec change. The pins themselves are already on the branch in `ba87fbfa`.

## Out of scope

Publishing the GitHub release, moving `action.yml`'s default off published 6.4.2, and retargeting the floating `v6` tag. Those wait until the candidate has qualified.

## Steps

1. Finish this draft and stop at scope approval.
2. After approval, verify with the version validator and its published-default tests, then archive the change in this pull request.
3. Only after the archived tip is on `origin/main`, push `v6.4.3-rc.1` for Ubuntu and macOS qualification.

## Risks

Pushing this workspace while it is still open makes the archive job fail. Leaving it off the branch leaves the lifecycle gate red for uncovered paths.

## Constraints consulted

The 6.4.2 package change used the same operations shape: no spec change, version metadata and example pins only, published Action default left on the previous release.
