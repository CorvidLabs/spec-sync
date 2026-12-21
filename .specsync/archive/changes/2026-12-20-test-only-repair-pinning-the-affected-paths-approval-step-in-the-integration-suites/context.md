---
change: test-only-repair-pinning-the-affected-paths-approval-step-in-the-integration-suites
artifact: context
---

# Context

PR #1199 (fix-1190, shipped and archived on this branch) added `ApprovalStep::AffectedPaths`
to the approval step list. The integration suites still pinned the old 13-step shape in
several `CHECKS`-style constants, and several `--no-spec-change` fixtures declared affected
paths that did not exist as files, so 21 integration tests failed on CI after the ship.

Noticed by the orchestrator's CI sweep on 2026-12-20; repaired by the w-1190d worker in
commit 3c79d197 (test-only, 5 files, +76/−2, production untouched) and verified locally:
integration 830/0, bin specsync 3383/0/2 ignored, fmt clean, on the pinned 1.89.0 toolchain.

The repair commit itself then tripped the CI coverage audit (`change audit --strict`):
its 5 test files differ from `origin/main` but are covered by no change — fix-1190's
archive predates them and does not declare them. This change provides that coverage.
Archives are append-only history, so extending fix-1190's recorded paths was not an option.

Constraints: test-only; no spec text changes; no public behavior change; the pinned
lesson (any ApprovalStep list change must update every pinned step-list test in the same
PR) is recorded in the PR #1199 root-cause comment.
