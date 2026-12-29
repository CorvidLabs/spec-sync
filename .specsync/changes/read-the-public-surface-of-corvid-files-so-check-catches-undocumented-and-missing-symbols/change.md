---
id: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
state: verifying
type: feature
base_commit: 320765ef6d79df72639f70c38d5d4314136f159d
---

# Read the public surface of Corvid files so check catches undocumented and missing symbols

## Intent

Read the public surface of Corvid files so check catches undocumented and missing symbols

## Affected Canonical Specs

- `exports`
- `types`
- `deps`

## Acceptance Criteria

- An undocumented public Corvid function fails check --strict, a documented one passes, and a documented one that no longer exists fails check; pub fn, struct, enum and effect names are read, and fields, methods, variants, effect ops, comments, strings and byte literals are not, each with a unit test; every existing test and the verify lane pass.

## No-spec Rationale

Not applicable
