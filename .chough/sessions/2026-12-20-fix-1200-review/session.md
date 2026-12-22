---
kind: session
id: 2026-12-20-fix-1200-review
aliases: [fix-1200-review]
objective: "Fix the three PR #1200 review findings on the archive gate: (1) the shell gate doubles the archive pathspec prefix for a nested-root Action run; (2) a non-main PR base ref with no origin/HEAD makes archive detection return None, so an archive-carrying PR is misread as zero-change (Rust and shell); (3) the carried-archive sentence breaks the post-ship Next guidance because change pr and change ship only treat the zero-workspace sentence as 'nothing left to archive'. Keep the carried and zero sentences byte-identical. Cites the two open codex P2 threads and the corvid-agent blocking finding on PR #1200."
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance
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
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix the three PR #1200 review findings on the archive gate: (1) the shell gate doubles the archive pathspec prefix for a nested-root Action run; (2) a non-main PR base ref with no origin/HEAD makes archive detection return None, so an archive-carrying PR is misread as zero-change (Rust and shell); (3) the carried-archive sentence breaks the post-ship Next guidance because change pr and change ship only treat the zero-workspace sentence as 'nothing left to archive'. Keep the carried and zero sentences byte-identical. Cites the two open codex P2 threads and the corvid-agent blocking finding on PR #1200.

## Goal

Fix the three PR #1200 review findings on the archive gate: (1) the shell gate doubles the archive pathspec prefix for a nested-root Action run; (2) a non-main PR base ref with no origin/HEAD makes archive detection return None, so an archive-carrying PR is misread as zero-change (Rust and shell); (3) the carried-archive sentence breaks the post-ship Next guidance because change pr and change ship only treat the zero-workspace sentence as 'nothing left to archive'. Keep the carried and zero sentences byte-identical. Cites the two open codex P2 threads and the corvid-agent blocking finding on PR #1200.

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-20T17:44:13Z · start · intent → intent · Fix the three PR #1200 review findings on the archive gate: (1) the shell gate doubles the archive pathspec prefix for a nested-root Action run; (2) a non-main PR base ref with no origin/HEAD makes archive detection return None, so an archive-carrying PR is misread as zero-change (Rust and shell); (3) the carried-archive sentence breaks the post-ship Next guidance because change pr and change ship only treat the zero-workspace sentence as 'nothing left to archive'. Keep the carried and zero sentences byte-identical. Cites the two open codex P2 threads and the corvid-agent blocking finding on PR #1200. ^t-879e64
  - revision: 34be727002e84329a3a4c76fafae9ca99ca12f67
  - by: unknown agent (hc t2c4)
