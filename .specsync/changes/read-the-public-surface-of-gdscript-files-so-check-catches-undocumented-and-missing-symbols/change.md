---
id: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
state: verifying
type: feature
base_commit: d00f4913306ba194bb9fb741145a00a0d15c07ae
---

# Read the public surface of GDScript files so check catches undocumented and missing symbols

## Intent

Read the public surface of GDScript files so check catches undocumented and missing symbols

## Affected Canonical Specs

- `exports`
- `types`
- `deps`

## Acceptance Criteria

- An undocumented public GDScript function fails check --strict, a documented one passes, and a documented one that no longer exists fails check; the declaration, annotation, string, comment and underscore rules in design.md each have a unit test; every existing test and the verify lane pass.

## No-spec Rationale

Not applicable
