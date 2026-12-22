---
change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
artifact: requirements
---

# Requirements

## REQ-cmd-change-051 — Carried-archive PRs get a distinct sentence (spec-sync #1191)

As an operator reading archive-readiness output on a PR that carried and
archived a change, I want the gate to name the carried archive instead of
advising me to add a change I demonstrably had, so the advice is never wrong.

### Acceptance criteria

1. Archive additions in the PR diff (.specsync/archive/) with no active
   workspace → carried-archive sentence, exit 0, no add-a-change advice.
2. Product-code PR with no archive additions and no workspace → existing
   zero-workspace advice, exit 0 unchanged.
3. Shell and Rust sentences stay word-for-word in step in both cases (#1184).
4. --json carries the same distinction.

### Out of scope

- REQ-cmd-change-029's upstream-archive sentence and classification.
- Any gate exit-code change.
