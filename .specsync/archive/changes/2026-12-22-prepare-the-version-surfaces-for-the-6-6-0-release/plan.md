---
change: prepare-the-version-surfaces-for-the-6-6-0-release
artifact: plan
---

# Plan

## Approach

Release through the release workflow, so the archives that the GitHub Action downloads exist.

## Out of scope

Product code, the other open branches, and replacing the missing v6.5.0 archives.

## Steps

1. Merge this version bump with green CI.
2. Push the annotated tag v6.6.0-rc.1 on the merge commit. The workflow tests it on Ubuntu and macOS.
3. Promote that candidate. The workflow creates v6.6.0 and its archives.
4. Check the archives, publish to crates.io, then update the Homebrew formula.

## Risks

- Published versions and tags cannot be changed. A bad candidate is replaced by the next rc number.
- Strict Godot projects can start failing on upgrade, which the changelog says.

## Constraints consulted

- docs/RELEASING.md: the candidate must be on main, with no active change and matching version files.
