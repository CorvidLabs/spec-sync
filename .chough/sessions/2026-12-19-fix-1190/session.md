---
kind: session
id: 2026-12-19-fix-1190
aliases: [fix-1190]
objective: "Fix 1190: affected_paths must be real paths — validate at change new/ready, ship-status runs audit's coverage check"
intent_scope: change
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: fix-1190
pr: ""
criteria: [SHIP-4, SHIP-5, CHANGE-10]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: "Approve the scope of fix-1190: REQ-change-178 + REQ-cmd-change-048 (affected_paths must be existing repo-relative paths or allowed existing directory prefixes — refuse at change new, finding at change ready, prose entries warn at approve/check) and REQ-cmd-change-049 (ship-status runs audit's meaningful-paths coverage check and reports ready only when coverage passes, naming uncovered paths as a blocker)"
    holds: plan
    drives: approve
    opened: 2026-12-19T20:45:58Z
run_consents: []
next: Waiting for scope approval of fix-1190
---
# Fix 1190: affected_paths must be real paths — validate at change new/ready, ship-status runs audit's coverage check

## Goal

Fix 1190: affected_paths must be real paths — validate at change new/ready, ship-status runs audit's coverage check

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-19T20:32:48Z · start · intent → intent · Fix 1190: affected_paths must be real paths — validate at change new/ready, ship-status runs audit's coverage check ^t-a7813f
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-19T20:36:39Z · advance · intent → design ·  ^t-2ceb3a
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-19T20:36:45Z · skip · design → plan · no visual change: validation and reporting behavior only ^t-e05210
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)

### 2026-12-19 — pre-existing ready findings (not this change's)

`chough change ready fix-1190` names two stale cross-module case links that
pre-date this change (both committed long before it, e646d7a1 base):
TC-change-retirement-custody-and-retry (in change.retirement.cases.toml,
"owned by change-recovery-retirement") and TC-cmd_change-status-names-refusal-
answer-command (in cmd_change.cases.toml, "owned by cmd-change-answer-hint").
The named owner modules and replacement case files exist nowhere in the repo
or its history. Not touched by fix-1190; left for the repo owner. All of this
change's own checks pass: cases check valid, ready otherwise empty.
- 2026-12-19T20:45:58Z · gate-opened · plan → plan · Approve the scope of fix-1190: REQ-change-178 + REQ-cmd-change-048 (affected_paths must be existing repo-relative paths or allowed existing directory prefixes — refuse at change new, finding at change ready, prose entries warn at approve/check) and REQ-cmd-change-049 (ship-status runs audit's meaningful-paths coverage check and reports ready only when coverage passes, naming uncovered paths as a blocker) ^t-d35b1d
  - native_change: fix-1190
  - revision: 039f7681b203e40ba6f9a57bafa6df2f288cef97
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t27g)
