---
change: fix-1193
artifact: testing
---

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-cmd-change-050 | failing-first test + green run | pending |

## Verification commands

- `cargo test --locked`
- `specsync check --strict --require-coverage 100 --force`

## Case-to-requirement binding

The case links a canonical cmd_change requirement while the change is draft;
after scope approval it re-binds to REQ-cmd-change-050 at implementing state.

## Scenarios

1. Review recorded; commit touches only `.chough/sessions/` → ship proceeds (AC1).
2. Same for `.chough/archive/`, `.chough/bugs/` (AC2).
3. Commit touches a product file → review still stales, ship refuses (AC3).
4. `change status` shows the review ignore-set equal to verification's (AC4).