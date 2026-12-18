---
id: refuse-missing-verification-evidence-before-materializing-canonical-specs
state: verifying
type: bug_fix
base_commit: 7ebd2534ef8a38e97a7b8850b0fb02f1a434eeb9
---

# Refuse missing verification evidence before materializing canonical specs

## Intent

Refuse missing verification evidence before materializing canonical specs

## Affected Canonical Specs

- `change`
- `cmd_change`

## Acceptance Criteria

- Running change check or change check --commit on an approved change missing requirement or semantic acceptance evidence refuses before mutating specs/<module>/requirements.md, creating specs/<module>/history/<id>.md, or flipping canonical_applied/state, while still recording a refused attempt in verification-attempts.json (#1180).

## No-spec Rationale

Bug fix enforcing existing REQ-change-154 and Invariant 55 so change check refuses missing verification evidence before materializing specs (#1180); no public API or canonical spec contract changes.
