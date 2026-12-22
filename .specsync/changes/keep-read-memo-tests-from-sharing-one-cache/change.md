---
id: keep-read-memo-tests-from-sharing-one-cache
state: verifying
type: bug_fix
base_commit: d00f4913306ba194bb9fb741145a00a0d15c07ae
---

# Keep read memo tests from sharing one cache

## Intent

Keep read memo tests from sharing one cache

## Affected Canonical Specs

- `util`

## Acceptance Criteria

- A read on another test thread neither uses the open span budget nor is served its copies.
- The full unit suite passes with all tests in one process.
- The released binary behaves as before.

## No-spec Rationale

Only test builds change: a consistent-reads span covers the test thread that opened it. The released binary, the public functions and every util requirement stay as they are.
