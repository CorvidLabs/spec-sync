---
id: fix-1181-materialize-trailing-blank
state: verifying
type: feature
base_commit: b480c93e9beb0d64fee84b88cb58ee5f79bb8715
---

# Fix-1181-materialize-trailing-blank

## Intent

fix-1181-materialize-trailing-blank

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- After materializing an ADDED requirement at the end of a module's requirements.md, the file ends with exactly one newline: git diff --check on the range reports no 'new blank line at EOF'.

## No-spec Rationale

Not applicable
