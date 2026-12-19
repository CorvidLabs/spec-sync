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
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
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
