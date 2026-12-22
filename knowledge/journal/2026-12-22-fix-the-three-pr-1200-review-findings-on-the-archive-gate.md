---
id: 2026-12-22-fix-the-three-pr-1200-review-findings-on-the-archive-gate
title: "Fix the three PR #1200 review findings on the archive gate"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:51:46Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-20-fix-1200-review.md
  - .specsync/archive/changes/2026-12-20-fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance/
record: .chough/archive/sessions/2026-12-20-fix-1200-review.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# Fix the three PR #1200 review findings on the archive gate

Fix the three PR #1200 review findings on the archive gate: (1) the shell gate doubles the archive pathspec prefix for a nested-root Action run; (2) a non-main PR base ref with no origin/HEAD makes archive detection return None, so an archive-carrying PR is misread as zero-change (Rust and shell); (3) the carried-archive sentence breaks the post-ship Next guidance because change pr and change ship only treat the zero-workspace sentence as 'nothing left to archive'. Keep the carried and zero sentences byte-identical. Cites the two open codex P2 threads and the corvid-agent blocking finding on PR #1200.

Why: Finished without walking design, plan, build, test and accept: native change fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance was archived with its terminal evidence before this session reached them

Read more: [the story](../../.chough/archive/sessions/2026-12-20-fix-1200-review.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance/)
