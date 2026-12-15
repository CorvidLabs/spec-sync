---
id: read-memo-aggregate-byte-budget-1174
state: verifying
type: feature
base_commit: be03f01944b77e82f8fa1edc686f4d9e6b9f1cd1
---

# Read-memo-aggregate-byte-budget-1174

## Intent

read-memo-aggregate-byte-budget-1174

## Affected Canonical Specs

- `util`

## Acceptance Criteria

- AC1: the run-scoped read memo tracks the summed bytes of published reads and stops memoising new reads once the aggregate budget is reached (later misses read live; existing published slots keep serving their bytes, so the span's one-view guarantee holds for already-published paths). AC2: the budget is a fixed constant in the few-hundred-MiB range per the issue sketch; every current workload (spec trees of a few MB) is unchanged. AC3: red-first unit pins cover stop-memoising, the live fallback, published-slot persistence and exact accounting; the fast path's decline-on-uncertainty and one-published-view-per-path invariants and their tests are untouched.

## No-spec Rationale

Not applicable
