---
id: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
state: verifying
type: refactor
base_commit: 35f705f657c28edb023f69f22e801ed0c9d8d7b4
---

# Speed up strict check: run-scoped memos, warm-thread git/coverage overlap, T4 validation+record pools, ring SHA-256, and one-read-per-file scaffold markers cut check --strict --force from 744ms to 102ms median with byte-identical output

## Intent

Speed up strict check: run-scoped memos, warm-thread git/coverage overlap, T4 validation+record pools, ring SHA-256, and one-read-per-file scaffold markers cut check --strict --force from 744ms to 102ms median with byte-identical output

## Affected Canonical Specs

- `hash_cache`
- `util`
- `change`
- `cmd_check`
- `commands`
- `exports`
- `merge`
- `parser`
- `validator`

## Acceptance Criteria

- specsync check --strict --force exits 0 with byte-identical text and JSON output versus the pre-change binary on this repository; cached runs still replay unchanged specs; the full test suite passes (3358 passed, 0 failed); median runtime on the reference host is at or below 110ms, down from 744ms

## No-spec Rationale

Not applicable
