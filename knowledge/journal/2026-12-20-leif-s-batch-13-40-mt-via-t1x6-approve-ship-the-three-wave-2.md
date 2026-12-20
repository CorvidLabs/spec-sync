---
id: 2026-12-20-leif-s-batch-13-40-mt-via-t1x6-approve-ship-the-three-wave-2
title: "Leif's batch (~13:40 MT via t1x6): approve+ship the three wave-2 review-fix changes; glyph CI approved as packeted; #1168 close as superseded; #1169 ask Gaspar; #1171 stays open"
type: journal
tags: [chough/journal, chough/intent]
date: 2026-12-20
time: 2026-12-20T21:37:48Z
kind: intent
links: [.specsync/changes]
actor:
  - terminal: t27g
---
# Leif's batch (~13:40 MT via t1x6): approve+ship the three wave-2 review-fix changes; glyph CI approved as packeted; #1168 close as superseded; #1169 ask Gaspar; #1171 stays open

All three spec-sync review fixes (fix-1197-review-walk-utf8-decode-order, fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance, ship-status-coverage-selects-the-audit-base-policy-so-the-two-gates-agree) approved at scope by Leif's typed batch answer in pi chat 01a289c2 via t1x6 — orchestrator drives approve/check/review/ship/push/resolve/merge, #1199 last. REQ-cmd-change-051 AC nit: spec-owner call = REWORD the AC (no new --json field; the distinction lives in text mode). Glyph CI approved as packeted (ci.yml on [self-hosted, macOS], cargo test + clippy -D warnings, fixed-seed render PNG artifacts; snapshot-diff gating deferred). #1168 closes as superseded by the 6.5.0 plan; #1169 stays open pending Gaspar's word; #1171 revisited after the wave. Flake ledger folds into release-prep notes.

Read more: [.specsync/changes](../../.specsync/changes)
