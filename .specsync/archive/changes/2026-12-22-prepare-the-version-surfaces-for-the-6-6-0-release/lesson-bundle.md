# Lesson bundle: prepare-the-version-surfaces-for-the-6-6-0-release

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Prepare the version surfaces for the 6.6.0 release
- **Kind**: Operations
- **Paths**: .github/scripts/test-validate-release-candidate.py, .github/workflows/ci.yml, .github/workflows/trust.yml, CHANGELOG.md, Cargo.lock, Cargo.toml, README.md, site/src/content/docs/integrations/github-action.md, site/src/content/docs/quickstart.md, site/src/content/examples/ci-gate.mdx, site/src/content/examples/polyglot.mdx, changelog.d/2026-12-22-release-6-6-0.md
- **Acceptance**: Every version surface the release validators check reads 6.6.0.
- **Acceptance**: The changelog has a 6.6.0 section that describes GDScript support and the upgrade effect.
- **Acceptance**: No product code changes.

## Evidence

- Verification commit: `b24cd40017439f88c034521654bf728a39879ed9`
- Base commit: `37747041dcf2ff0359a225b124cf73a180b1d22e`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

The user asked for a release so their GDScript projects can use #1204. v6.5.0 was published by hand and has no
downloadable archives, so 6.6.0 goes through the release workflow, which builds them.

## From the change's design.md

# Design

A text replacement of 6.5.0 with 6.6.0 in the files the 6.5.0 release changed. `action.yml` keeps its default, as in earlier releases.

## From the change's testing.md

# Testing

- `validate-release-version.py`, `validate-workflow-runtime-pins.py` and `test-validate-release-candidate.py` (67 of 67) pass.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
