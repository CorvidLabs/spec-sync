---
kind: session
id: 2026-12-19-fix-1193
aliases: [fix-1193]
objective: "Fix 1193: review staleness ignores .chough/sessions/ like verification does"
intent_scope: change
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: fix-1193
pr: ""
criteria: [SHIP-3]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: "Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do)"
    holds: plan
    drives: approve
    opened: 2026-12-19T20:51:18Z
run_consents: []
next: Waiting for scope approval of fix-1193
---
# Fix 1193: review staleness ignores .chough/sessions/ like verification does

## Goal

Fix 1193: review staleness ignores .chough/sessions/ like verification does

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-19T20:46:33Z · start · intent → intent · Fix 1193: review staleness ignores .chough/sessions/ like verification does ^t-d08632
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-19T20:46:46Z · skip · intent → design · no visual change: staleness ignore-set behavior only ^t-80100d
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-19T20:46:52Z · advance · design → plan ·  ^t-c9f044
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)

### 2026-12-19 — pre-existing ready findings (not this change's)

Same two stale cross-module case links as fix-1190 found (committed long
before this change; owner modules and replacement files exist nowhere in the
repo's history): TC-change-retirement-custody-and-retry,
TC-cmd_change-status-names-refusal-answer-command. Left for the repo owner;
every check of this change's own records passes.
- 2026-12-19T20:51:18Z · gate-opened · plan → plan · Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do) ^t-2b1849
  - native_change: fix-1193
  - revision: b5cef9ed8e845e003c1b40c631efc74ca17ae68b
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t27g)
