---
id: end-a-sentence-at-whitespace-after-a-period
state: verifying
type: bug_fix
base_commit: 6e1df1daf7a9896c56902a3fe55fce33401da80b
---

# End a sentence at whitespace after a period

## Intent

End a sentence at whitespace after a period

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- A dropped SHALL NOT is refused when the next sentence starts with a backtick or a lowercase letter. A decimal such as 2.0 still stays inside one sentence.

## No-spec Rationale

Not applicable
