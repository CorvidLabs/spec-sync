# Lesson bundle: advance-the-action-default-and-current-guidance-to-published-specsync-6-6-0

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Advance the Action default and current guidance to published SpecSync 6.6.0
- **Kind**: Documentation
- **Specs**: github
- **Paths**: .github/scripts/validate-release-version.py, MIGRATION.md, README.md, SECURITY.md, action.yml, docs/ADOPTING.md, site/src/content/docs/index.md, site/src/content/docs/integrations/github-action.md, site/src/content/examples/ci-gate.mdx, changelog.d/2026-12-22-action-default-6-6-0.md, docs/releases/6.6.0.md, specs/github/
- **Acceptance**: The Action downloads 6.6.0 when no version is given.
- **Acceptance**: The install, pin, migration, adoption and security guidance names 6.6.0, and says the immutable @v6.6.0 tag still defaults to 6.4.2.
- **Acceptance**: The release validators pass.

## Evidence

- Verification commit: `e4f294e26909f6dab9ae1450bb3813c17eeb1be0`
- Base commit: `b976acca6c838ce3d2f758028d04aaeaee661daa`
- Verified by: `specsync check --spec cmd_change --spec github`

## From the change's context.md

# Context

SpecSync 6.6.0 is published with all six archives. The main Action still defaulted to 6.4.2. This follows #1166, which did
the same for 6.4.2. The floating `v6` tag is not moved here.

## From the change's design.md

# Design

The version text moves in place, as in #1166. The sentence about the immutable tag keeps its true default, 6.4.2.

## Where these lessons go

- `specs/github/github.3md`
