---
id: prepare-specsync-6-4-4-package-metadata-and-release-handoff
state: verifying
type: feature
base_commit: 150f98925c425bf18a80f5d8acb482df25461ba0
---

# Prepare-specsync-6-4-4-package-metadata-and-release-handoff

## Intent

prepare-specsync-6-4-4-package-metadata-and-release-handoff

## Affected Canonical Specs

- None

## Acceptance Criteria

- Release 6.4.4 publishes with every version surface consistent: validate-release-version.py exits 0, the lifecycle gate passes on the release PR, and the qualified rc promote mints v6.4.4 with six release binaries.

## No-spec Rationale

Release operations for 6.4.4: version metadata, pins, changelog and the release handoff. No module contract changes; mirrors the archived 6.4.3 release operations change.
