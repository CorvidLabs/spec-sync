---
change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
artifact: context
---

# Context

Source issue: spec-sync #1191 (codex P2 on #1189; known during review, within
approved wording, now carved out as its own refinement). Key code:
pull_request_archive_sentence in src/commands/change.rs;
.github/scripts/archive-readiness.sh + test-archive-readiness.sh. The #1184
constraint (word-for-word parity) governs both. Allocation: REQ-cmd-change-051
(048-050 held by open PRs #1199/#1197).
