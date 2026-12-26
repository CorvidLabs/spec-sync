---
id: let-an-added-section-fill-in-untouched-scaffold-text-and-refuse-every-written-one-at-approval
state: draft
type: bug_fix
base_commit: 42016d231665f0714d804a29bc46c277fdee444f
---

# Let an added section fill in untouched scaffold text and refuse every written one at approval

## Intent

Let an added section fill in untouched scaffold text and refuse every written one at approval

## Affected Canonical Specs

- `change`
- `generator`

## Acceptance Criteria

- On a module as `specsync scaffold` leaves it, a delta whose contract is written as added sections is approved and materialized without rewriting it as modified; one or more sections somebody wrote are refused at approval in a single refusal that names all of them, with nothing written; the same refusal is given by the check for sections written after approval; and every existing test passes.

## No-spec Rationale

Not applicable
