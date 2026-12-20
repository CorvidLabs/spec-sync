---
id: fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance
state: verifying
type: bug_fix
base_commit: 34be727002e84329a3a4c76fafae9ca99ca12f67
---

# Fix the PR 1200 review findings on archive detection and post-ship next guidance

## Intent

fix the PR 1200 review findings on archive detection and post-ship next guidance

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- The shell gate and pull_request_adds_archive_files report the carried-archive sentence for a pull request that adds .specsync/archive/ files when the Action root is a subdirectory of the checkout (pathspec not doubled) and when the PR base is a non-main branch resolved from GITHUB_BASE_REF with no origin/HEAD; with GITHUB_BASE_REF unset or unresolvable both producers still report the zero-change sentence. change ship and change pr name their ready next action (ship_next_action / pull_request_ready_next) for both the zero-workspace and the carried-archive sentence, so the post-ship Next guidance is no longer lost. The carried and zero sentences stay byte-identical between src/commands/change.rs and .github/scripts/archive-readiness.sh.

## No-spec Rationale

Fixes to the archive gate's pathspec construction, PR base-ref resolution, and next-action selection at the change pr / change ship call sites. The two gate sentences and the behaviour REQ-cmd-change-047 and REQ-cmd-change-051 already require (including 'change pr and change ship SHALL keep reading that sentence as nothing left to archive') are unchanged, so no canonical spec text changes.
