---
id: fix-1190
state: verifying
type: feature
base_commit: e646d7a1399d88e7b00c238341ce7b69c1daa3de
---

# Fix 1190

## Intent

fix 1190

## Affected Canonical Specs

- `cmd_change`
- `change`

## Acceptance Criteria

- change new and change ready refuse (or ready names a finding) when an affected_paths entry is not an existing repo-relative path or an explicitly allowed directory prefix, quoting the offending entry; ship-status runs the same meaningful-paths-vs-affected-paths coverage comparison that audit runs and reports ready to finalize only when coverage passes; a prose-looking entry (spaces, semicolons, parentheses) draws an explicit warning at approve/check

## No-spec Rationale

Not applicable
