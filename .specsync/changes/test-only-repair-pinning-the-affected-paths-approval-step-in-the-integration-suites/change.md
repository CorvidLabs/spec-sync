---
id: test-only-repair-pinning-the-affected-paths-approval-step-in-the-integration-suites
state: verifying
type: bug_fix
base_commit: 3c79d197c35333561ba01b371d6716e5b376eaf9
---

# Test-only repair pinning the affected_paths approval step in the integration suites

## Intent

test-only repair pinning the affected_paths approval step in the integration suites

## Affected Canonical Specs

- `change`

## Acceptance Criteria

- The 21 formerly failing integration tests pass: the CHECKS pin holds 14 entries with affected_paths after definition, every no-spec-change fixture declares paths that exist as files, and the full integration suite runs 830 passed / 0 failed on the pinned toolchain.

## No-spec Rationale

PR #1199 CI repair: fix-1190 added ApprovalStep::AffectedPaths but 13 integration tests pin the old 13-step list and fixtures declared nonexistent paths; test-only repair restores green. No spec text changes: the pins encode existing shipped behavior.
