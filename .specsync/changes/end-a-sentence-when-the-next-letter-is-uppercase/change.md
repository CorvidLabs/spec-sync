---
id: end-a-sentence-when-the-next-letter-is-uppercase
state: verifying
type: bug_fix
base_commit: ba5333bb0f9333d90a6d425b82b54208f3c95163
---

# End a sentence when the next letter is uppercase

## Intent

End a sentence when the next letter is uppercase

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- Changing The tool SHALL NOT write the file. into The tool SHALL write to it. Dry-run SHALL NOT write the file. is refused. A decimal such as 2.0 still stays inside one sentence.

## No-spec Rationale

Not applicable
