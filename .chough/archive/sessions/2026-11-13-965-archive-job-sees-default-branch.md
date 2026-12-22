---
kind: session
id: 2026-11-13-965-archive-job-sees-default-branch
aliases: [965-archive-job-sees-default-branch]
objective: The Archive CI job fetches full history, so it sees the default branch and never tells a stale copy of an upstream archive to ship (#965)
modules: [change]
stage: accept
stage_status: archived
iteration: 1
native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
criteria: [CI-2]
files:
  - .github/workflows/ci.yml
  - .github/workflows/trust.yml
  - .github/scripts/test-required-ci-gate.py
observations:
  - 2026-11-13-at-1085663ce-fix-965-with-origin-main-bb7682a78-merged-in
  - 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test
  - 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-test
  - 2026-11-19-refreshed-onto-main-3bebe8b0-with-945-and-961-test-required-ci
closed: 2026-12-22
outcome: done
---
# The Archive CI job fetches full history, so it sees the default branch and never tells a stale copy of an upstream archive to ship (#965)

## Goal

The Archive CI job fetches full history, so it sees the default branch and never tells a stale copy of an upstream archive to ship (#965)

## Where it stands

- Merged main, ran the full verify lane on the merged tree, recorded the red control

## Decisions and why

- decided: authorization is Leif's own scope approval ('#965 CI archive check', coordinator chat 2026-11-13T04:39Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form
- decided: no new lesson for change.3md, because the fix is a narrow correction an existing lesson already covers
- Refreshed onto main 3bebe8b0 (batch 5) under Leif's relayed answer of 2026-11-18 that the 2026-11-13 approvals stand, 'Yes, they stand' (from his planning session hc t4c, relayed through ss-lead t58); no approved sentence changed, and no review, approval or gate close was recorded
- Finished without walking the remaining stages: native change the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship was archived with its terminal evidence before this session reached them

## What was verified

- At 1085663ce (fix/965 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps under the shared heavy-test lock: fmt, lint and check-types, cargo test (unit 3070 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including ArchiveGateHistoryTests.test_every_archive_gate_job_checks_out_full_history in .github/scripts/test-required-ci-gate.py. - af4260b92b48 ^2026-11-13-at-1085663ce-fix-965-with-origin-main-bb7682a78-merged-in
- Red-first control: on main 18385ef5e with only the new test, ArchiveGateHistoryTests.test_every_archive_gate_job_checks_out_full_history in .github/scripts/test-required-ci-gate.py fails. The failure is the defect #965 reports, fixed by this change; it is not a new bug. - d5622fbc16ee ^2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test
- Red-first control for the refresh onto main 3bebe8b0: test_every_archive_gate_job_checks_out_full_history fails against main's ci.yml and trust.yml (the Archive jobs check out one commit), the defect #965 reports; test_a_single_commit_checkout_before_the_archive_gate_fails passes there, as it tests the checker on a synthetic job. ^2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-test
- Refreshed onto main 3bebe8b0 with #945 and #961; test-required-ci-gate.py passes all 38 tests at the tip. fledge lanes run verify at e816e662 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 10m29s, 3079 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed. ^2026-11-19-refreshed-onto-main-3bebe8b0-with-945-and-961-test-required-ci
- 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test

## Bugs

None.

## Open threads

## Timeline

- 2026-11-13T16:59:37Z · start · intent → intent · The Archive CI job fetches full history, so it sees the default branch and never tells a stale copy of an upstream archive to ship (#965) ^t-1b90f2
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - by: claude-code (hc t38p)
- 2026-11-13T16:59:41Z · advance · intent → design ·  ^t-6628d0
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - by: claude-code (hc t38p)
- 2026-11-13T16:59:41Z · skip · design → plan · CLI or CI behaviour only: no visuals or interactions ^t-5c49bd
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - by: claude-code (hc t38p)
- 2026-11-13T16:59:45Z · advance · plan → build · native:verifying ^t-73c4b1
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - gate: native:verifying
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - by: claude-code (hc t38p)
- 2026-11-13T16:59:45Z · advance · build → test · native:verifying ^t-4f4c46
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - gate: native:verifying
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - by: claude-code (hc t38p)
- 2026-11-13T17:51:45Z · advance · test → accept · native:verifying ^t-35add2
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - gate: native:verifying
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - by: claude-code (hc t38p)
- 2026-11-13T17:51:45Z · gate-opened · accept → accept · Implementation review of the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship ^t-4df9a3
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - revision: 1085663ced25f270aaf7f88ababe2f28df59424e
  - holds: accept
  - drives: review
  - by: claude-code (hc t38p)
- 2026-12-22T20:51:48Z · gate-closed · accept → accept · Implementation review of the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship (withdrawn) ^t-a9615a
  - native_change: the-archive-check-sees-the-default-branch-s-history-so-it-never-tells-a-stale-copy-of-an-upstream-archive-to-ship
  - revision: 1af31ddfb24f4173db592edea8cbea01b0335d7a
  - withdrawn: The change shipped, its SpecSync change is archived and its issue is closed. These gates were left open by mistake; closing them records no new approval.
  - by: claude-code (hc t2hr)

Closed 2026-12-22: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-13-at-1085663ce-fix-965-with-origin-main-bb7682a78-merged-in
    claim: "At 1085663ce (fix/965 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps under the shared heavy-test lock: fmt, lint and check-types, cargo test (unit 3070 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including ArchiveGateHistoryTests.test_every_archive_gate_job_checks_out_full_history in .github/scripts/test-required-ci-gate.py."
    result: passed
    revision: 1085663ced25f270aaf7f88ababe2f28df59424e
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: 60c0c9fa860da0cf179d0ee6db091c4ac659cd2bc6d36fa2adace0698f52023c
    fingerprint: sha256:af4260b92b48f653772271a76f525093782fefc6761807d0e1a0ad74f43708ef
    criteria: CI-2
    observed: 2026-11-13T17:51:41Z
    actor: claude-code (hc t38p)
  - id: 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test
    claim: "Red-first control: on main 18385ef5e with only the new test, ArchiveGateHistoryTests.test_every_archive_gate_job_checks_out_full_history in .github/scripts/test-required-ci-gate.py fails. The failure is the defect #965 reports, fixed by this change; it is not a new bug."
    result: failed
    revision: 1085663ced25f270aaf7f88ababe2f28df59424e
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: 60c0c9fa860da0cf179d0ee6db091c4ac659cd2bc6d36fa2adace0698f52023c
    fingerprint: sha256:d5622fbc16eea710fa05b2e804e4b05ed3a85a8895f6652685243d9e94de99ea
    criteria: CI-2
    observed: 2026-11-13T17:51:42Z
    actor: claude-code (hc t38p)
  - id: 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-test
    claim: "Red-first control for the refresh onto main 3bebe8b0: test_every_archive_gate_job_checks_out_full_history fails against main's ci.yml and trust.yml (the Archive jobs check out one commit), the defect #965 reports; test_a_single_commit_checkout_before_the_archive_gate_fails passes there, as it tests the checker on a synthetic job."
    result: failed
    revision: e816e662ca6499b57e5cacb0298e5f323db97872
    environment: "red control: main 3bebe8b0 plus only the new test-required-ci-gate.py"
    content: eefd1f01777b5d272f6fcdc0d07cf4155c59637b94cd372fb71af18daa9d9c72
    criteria: CI-2
    observed: 2026-11-19T07:33:31Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-refreshed-onto-main-3bebe8b0-with-945-and-961-test-required-ci
    claim: "Refreshed onto main 3bebe8b0 with #945 and #961; test-required-ci-gate.py passes all 38 tests at the tip. fledge lanes run verify at e816e662 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 10m29s, 3079 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed."
    result: passed
    revision: e816e662ca6499b57e5cacb0298e5f323db97872
    environment: local macOS 26, rust 1.89.0, branch fix/upstream-archive-945-961-965 at e816e662
    content: eefd1f01777b5d272f6fcdc0d07cf4155c59637b94cd372fb71af18daa9d9c72
    criteria: CI-2
    observed: 2026-11-19T07:33:31Z
    actor: claude-code (hc t4t)
```
