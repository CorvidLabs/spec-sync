---
id: leave-files-git-ignores-out-of-spec-coverage
state: draft
type: bug_fix
base_commit: 42016d231665f0714d804a29bc46c277fdee444f
---

# Leave files Git ignores out of spec coverage

## Intent

Leave files Git ignores out of spec coverage

## Affected Canonical Specs

- `validator`
- `git_utils`

## Acceptance Criteria

- In a Git project, an untracked file that Git ignores is left out of file, line and module coverage, so `check --strict --require-coverage 100` passes with an ignored editor addon in the source tree; untracked files that are not ignored and tracked files an ignore rule matches still count; an ignored file named in a spec, or an ignored folder named in `source_dirs`, still counts; and outside Git nothing changes.

## No-spec Rationale

Not applicable
