---
id: ci-refuses-a-pull-request-that-still-carries-an-unfinished-chough-session
state: verifying
type: operations
base_commit: 7f01c3c8c9d3015e7676421adc86ea6c75ce245d
---

# CI refuses a pull request that still carries an unfinished Chough session

## Intent

CI refuses a pull request that still carries an unfinished Chough session

## Affected Canonical Specs

- None

## Acceptance Criteria

- Archive fails on a tip that tracks any file inside a folder under .chough/sessions/, and names each session and the command that finishes it.
- Archive passes when no such folder is tracked.
- The check fails when Git cannot list the files.
- An open SpecSync change is still reported in the same run.

## No-spec Rationale

Repository CI only: a script, its test and one job step. No SpecSync command, module contract or packaged Action input changes.
