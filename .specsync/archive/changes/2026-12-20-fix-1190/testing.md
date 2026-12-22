---
change: fix-1190
artifact: testing
---

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-change-178 | failing-first test + green run | pending |
| REQ-cmd-change-048 | failing-first test + green run | pending |
| REQ-cmd-change-049 | failing-first test + green run | pending |

## Verification commands

- `cargo test --locked`
- `specsync check --strict --require-coverage 100 --force`

## Case-to-requirement binding

Cases link canonical requirements while the change is draft; after scope
approval (native state implementing/verifying) they re-bind to
REQ-cmd-change-048/049 and REQ-change-178, which materialize at check.

## Scenarios

1. `change new` with a non-path affected_paths entry refuses quoting the entry (AC1).
2. `change ready` on a draft with such an entry names the finding (AC2).
3. Ship-status on a change with uncovered meaningful paths exits 1 with audit's sentence; `ready_to_finalize` false (AC3).
4. A prose-looking entry warns at approve/check (AC4).
5. Real files and allowed directory prefixes pass (AC5).