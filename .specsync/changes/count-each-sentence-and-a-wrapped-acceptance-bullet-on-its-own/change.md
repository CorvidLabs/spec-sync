---
id: count-each-sentence-and-a-wrapped-acceptance-bullet-on-its-own
state: verifying
type: bug_fix
base_commit: aef76a69eed0488e06383410c9a79c82a5c32cb2
---

# Count each sentence and a wrapped acceptance bullet on its own

## Intent

Count each sentence and a wrapped acceptance bullet on its own

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- A heading written Acceptance Criteria: still protects its bullets, including a wrapped continuation. A SHALL sentence is kept only when its words survive inside one sentence or one bullet. A decimal and a non-ASCII word stay part of that sentence. An already-applied shortening whose approved base differs is refused until the digest is given.

## No-spec Rationale

Not applicable
