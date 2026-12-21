# Lesson bundle: coverage-for-the-6-5-0-release-prep-version-surfaces

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Coverage for the 6.5.0 release-prep version surfaces
- **Kind**: Documentation
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, .github/workflows/ci.yml, .github/workflows/trust.yml, .github/scripts/test-validate-release-candidate.py, README.md, site/src/content/docs/integrations/github-action.md, site/src/content/docs/quickstart.md, site/src/content/examples/ci-gate.mdx, site/src/content/examples/polyglot.mdx
- **Acceptance**: Every version surface the release candidate validator checks reads 6.5.0 (README + site Action pins, CI/Trust candidate versions, Cargo.toml/Cargo.lock, changelog section + compare links) and test-validate-release-candidate.py runs 67/67 green at this HEAD; no product code changes.

## Evidence

- Verification commit: `a9c7e89c7bf1e2118e7b5cdaebf284e63ea2f038`
- Base commit: `92a81e5f480c62ff220511d27e2680e820bdb9ce`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

The 6.5.0 release-prep change (branch release/6.5.0-prep) bumps the version
and assembles the changelog per Leif's 'Approve 6.5.0' (21:39:37 MT via t1x6's
release interview). The release candidate validator
(.github/scripts/test-validate-release-candidate.py) requires every version
surface — README and site Action pins, CI/Trust candidate versions, package
metadata, changelog section and compare links — to read 6.5.0, and the audit
gate requires those changed surfaces to be covered by an active change, hence
this no-spec-change workspace. The reworded REQ-cmd-change-051 AC ships on the
same branch through its own change.

## Status
Approved (relayed claim), verified, archived on the release-prep PR.

## From the change's design.md

# Design

Single-mechanism change: string-level version propagation across the surfaces
the candidate validator checks (README, site docs/examples, CI/Trust
workflows, package metadata, changelog links, validator fixtures). The
validator is the source of truth for completeness; it runs 67/67 OK at this
HEAD. No code paths touched.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
