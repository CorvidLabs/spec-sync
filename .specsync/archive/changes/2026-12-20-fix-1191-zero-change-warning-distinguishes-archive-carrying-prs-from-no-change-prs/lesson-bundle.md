# Lesson bundle: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-1191: zero-change warning distinguishes archive-carrying PRs from no-change PRs
- **Kind**: Feature
- **Specs**: cmd_change
- **Paths**: .github/scripts/archive-readiness.sh, .github/scripts/test-archive-readiness.sh, src/commands/change.rs, tests/cmd_change.rs, tests/integration/documented_workflows.rs
- **Acceptance**: On a PR whose diff adds files under .specsync/archive/ (a shipped change's archive tip), the archive-readiness warning does NOT advise adding a change; it names the carried archive instead (or stays silent). On a PR with product-code changes and no change package ever present (no archive additions, no active workspace), the existing add-a-change advice still fires. --json carries the same distinction. Existing no-change-PR behavior is otherwise unchanged

## Evidence

- Verification commit: `0310126ae59fbb2ccee468f8e09bb8aac3a8c184`
- Base commit: `e646d7a1399d88e7b00c238341ce7b69c1daa3de`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

# Context

Source issue: spec-sync #1191 (codex P2 on #1189; known during review, within
approved wording, now carved out as its own refinement). Key code:
pull_request_archive_sentence in src/commands/change.rs;
.github/scripts/archive-readiness.sh + test-archive-readiness.sh. The #1184
constraint (word-for-word parity) governs both. Allocation: REQ-cmd-change-051
(048-050 held by open PRs #1199/#1197).

## From the change's design.md

# Design decisions

- Detection by PR-diff path prefix (.specsync/archive/) — cheapest sufficient signal, mirrors #1189's reviewer suggestion.
- New sentence stays in the same exit-0 family: informational, never blocking.
- Parity enforced by tests on both surfaces rather than a shared generator (the shell script must stay standalone).

## From the change's testing.md

# Testing

| Case | Target | Evidence |
|------|--------|----------|
| TC-cmd_change-carried-archive-gets-its-own-sentence | tests/cmd_change.rs + test-archive-readiness.sh | pending |
| TC-cmd_change-genuine-zero-change-keeps-advice | tests/cmd_change.rs | pending |

Red-first required before implementation. Shell+Rust sentence parity asserted in both.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
