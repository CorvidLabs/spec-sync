---
id: keep-a-requirement-s-own-headings-inside-its-block-so-repeated-checks-write-its-criteria-once
state: draft
type: bug_fix
base_commit: 42016d231665f0714d804a29bc46c277fdee444f
---

# Keep a requirement's own headings inside its block so repeated checks write its criteria once

## Intent

Keep a requirement's own headings inside its block so repeated checks write its criteria once

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- Checking a change again and again writes an acceptance-criteria heading that a requirement body declares exactly once, copies an earlier check left behind are folded into one on the next write, a heading the body does not declare still ends the block, a proposed rebase keeps the criteria, and every existing test passes.

## No-spec Rationale

Not applicable
