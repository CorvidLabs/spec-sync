---
kind: session
id: 2026-12-20-fix-1197-review-walk-utf8-decode-order
aliases: [fix-1197-review-walk-utf8-decode-order]
objective: "Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test"
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: fix-1197-review-walk-utf8-decode-order
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Awaiting human scope approval of fix-1197-review-walk-utf8-decode-order; the fix, its red-first test, the artifacts and the interview are complete and verified locally (full suite green 2026-12-20)
---
# Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test

## Goal

Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-20T17:34:06Z · start · intent → intent · Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test ^t-76e588
  - revision: b5cd598a350c54a3d97f49b855104aa130191bb8
  - by: unknown agent (hc t2c3)
