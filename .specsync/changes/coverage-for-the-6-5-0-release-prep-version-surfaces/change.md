---
id: coverage-for-the-6-5-0-release-prep-version-surfaces
state: verifying
type: documentation
base_commit: 92a81e5f480c62ff220511d27e2680e820bdb9ce
---

# Coverage for the 6.5.0 release-prep version surfaces

## Intent

coverage for the 6.5.0 release-prep version surfaces

## Affected Canonical Specs

- None

## Acceptance Criteria

- Every version surface the release candidate validator checks reads 6.5.0 (README + site Action pins, CI/Trust candidate versions, Cargo.toml/Cargo.lock, changelog section + compare links) and test-validate-release-candidate.py runs 67/67 green at this HEAD; no product code changes.

## No-spec Rationale

Release-prep version-surface propagation per Leif's 'Approve 6.5.0' (21:39:37 MT via t1x6 release interview): the validator (test-validate-release-candidate.py 67/67) requires README/site/CI/Trust pins and changelog links at 6.5.0; a no-spec-change coverage change so the audit gate covers these surfaces. Recorded as a relayed claim.
