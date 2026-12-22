---
kind: session
id: 2026-12-20-fix-1197-review-walk-utf8-decode-order
aliases: [fix-1197-review-walk-utf8-decode-order]
objective: "Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test"
stage: intent
stage_status: archived
iteration: 1
native_change: fix-1197-review-walk-utf8-decode-order
closed: 2026-12-22
outcome: done
---
# Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test

## Goal

Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test

## Where it stands

## Decisions and why

- Finished without walking design, plan, build, test and accept: native change fix-1197-review-walk-utf8-decode-order was archived with its terminal evidence before this session reached them

## What was verified

## Bugs

None.

## Open threads

## Timeline

- 2026-12-20T17:34:06Z · start · intent → intent · Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test ^t-76e588
  - revision: b5cd598a350c54a3d97f49b855104aa130191bb8
  - by: unknown agent (hc t2c3)

Closed 2026-12-22: done.

## Receipts

```yaml
receipts: []
```
