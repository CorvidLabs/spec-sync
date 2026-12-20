---
id: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
state: verifying
type: feature
base_commit: e646d7a1399d88e7b00c238341ce7b69c1daa3de
---

# Fix-1191: zero-change warning distinguishes archive-carrying PRs from no-change PRs

## Intent

fix-1191: zero-change warning distinguishes archive-carrying PRs from no-change PRs

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- On a PR whose diff adds files under .specsync/archive/ (a shipped change's archive tip), the archive-readiness warning does NOT advise adding a change; it names the carried archive instead (or stays silent). On a PR with product-code changes and no change package ever present (no archive additions, no active workspace), the existing add-a-change advice still fires. --json carries the same distinction. Existing no-change-PR behavior is otherwise unchanged

## No-spec Rationale

Not applicable
