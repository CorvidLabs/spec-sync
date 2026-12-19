# Lesson bundle: prepare-specsync-6-4-4-package-metadata-and-release-handoff

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Prepare-specsync-6-4-4-package-metadata-and-release-handoff
- **Kind**: Feature
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, .github/workflows/ci.yml, .github/workflows/trust.yml, README.md, .github/scripts/test-validate-release-candidate.py, site/src/content/docs/integrations/github-action.md, site/src/content/docs/quickstart.md, site/src/content/examples/ci-gate.mdx, site/src/content/examples/polyglot.mdx
- **Acceptance**: Release 6.4.4 publishes with every version surface consistent: validate-release-version.py exits 0, the lifecycle gate passes on the release PR, and the qualified rc promote mints v6.4.4 with six release binaries.

## Evidence

- Verification commit: `370b5b925c0449ce571a9d6ded6d25d6162089b0`
- Base commit: `150f98925c425bf18a80f5d8acb482df25461ba0`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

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

## From the change's testing.md

# Testing

- validate-release-version.py exit 0 (was exit 1 before the pin moves: red
  first).
- validate-workflow-runtime-pins.py exit 0.
- test-validate-release-candidate.py: 67 tests, OK.
- fledge lanes run pre-push: PASS (fmt, check, 62 specs, 100% coverage).
- The lifecycle gate itself is the acceptance run: it refused before this
  change, passes after.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
