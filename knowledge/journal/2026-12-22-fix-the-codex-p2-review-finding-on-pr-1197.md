---
id: 2026-12-22-fix-the-codex-p2-review-finding-on-pr-1197
title: "Fix the codex P2 review finding on PR #1197"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:46Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-20-fix-1197-review-walk-utf8-decode-order.md
  - .specsync/archive/changes/2026-12-20-fix-1197-review-walk-utf8-decode-order/
record: .chough/archive/sessions/2026-12-20-fix-1197-review-walk-utf8-decode-order.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# Fix the codex P2 review finding on PR #1197

Fix the codex P2 review finding on PR #1197 (thread PRRT_kwDORqhp_87GnhIf): the scoped-review descendant walk filters the verification ignore-set on raw Git path bytes before the UTF-8 decode, so a descendant commit touching only non-UTF-8-named files under an ignored prefix no longer makes review currency Unavailable and blocks change ship/finalize (REQ-cmd-change-050), with a red-first test

Why: Finished without walking design, plan, build, test and accept: native change fix-1197-review-walk-utf8-decode-order was archived with its terminal evidence before this session reached them

Read more: [the story](../../.chough/archive/sessions/2026-12-20-fix-1197-review-walk-utf8-decode-order.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-1197-review-walk-utf8-decode-order/)
