---
id: fix-1193
state: verifying
type: feature
base_commit: e646d7a1399d88e7b00c238341ce7b69c1daa3de
---

# Fix 1193

## Intent

fix 1193

## Affected Canonical Specs

- `cmd_change`
- `change`

## Acceptance Criteria

- after a review is recorded, committing or modifying files under .chough/sessions/ (session.md, evidence, any session bookkeeping) no longer marks the review stale; ship and finalize proceed when the reviewed files are untouched; the review staleness ignore-set equals the verification ignore-set (.chough/archive/, .chough/bugs/, .chough/sessions/)

## No-spec Rationale

Not applicable
