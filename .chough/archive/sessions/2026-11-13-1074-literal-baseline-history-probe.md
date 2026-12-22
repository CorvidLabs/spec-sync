---
kind: session
id: 2026-11-13-1074-literal-baseline-history-probe
aliases: [1074-literal-baseline-history-probe]
objective: The workflow-v2 baseline history probe reads the baseline path literally, so a pathspec-magic project folder keeps its history (#1074)
modules: [change]
stage: accept
stage_status: archived
iteration: 1
native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
criteria: [SPEED-1.a.2]
files: [src/change/validate_loaded_change.rs, src/change_tests/fast_archived_reads.rs]
observations:
  - 2026-11-13-at-e21aefacf-fix-1074-with-origin-main-bb7682a78-merged-in
  - 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test-a
  - 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-a-never
  - 2026-11-19-refreshed-onto-main-3bebe8b0-with-929-and-990-the-red-test
closed: 2026-12-22
outcome: done
---
# The workflow-v2 baseline history probe reads the baseline path literally, so a pathspec-magic project folder keeps its history (#1074)

## Goal

The workflow-v2 baseline history probe reads the baseline path literally, so a pathspec-magic project folder keeps its history (#1074)

## Where it stands

- Merged main, ran the full verify lane on the merged tree, recorded the red control

## Decisions and why

- decided: authorization is Leif's own scope approval ('#1074 + #1075 (new)', coordinator chat 2026-11-13T04:39Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form
- decided: no new lesson for change.3md, because the change is narrow and an existing lesson covers it
- Refreshed onto main 3bebe8b0 (batch 4) under Leif's relayed answer of 2026-11-18 that the 2026-11-13 approvals stand, 'Yes, they stand' (from his planning session hc t4c, relayed through ss-lead t58); no approved sentence changed, and no review, approval or gate close was recorded
- Finished without walking the remaining stages: native change the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally was archived with its terminal evidence before this session reached them

## What was verified

- At e21aefacf (fix/1074 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps: fmt, lint and check-types, cargo test (unit 3071 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including change::tests::a_never_committed_baseline_is_not_read_as_deleted_in_a_pathspec_magic_project_directory. - 09679eee4c62 ^2026-11-13-at-e21aefacf-fix-1074-with-origin-main-bb7682a78-merged-in
- Red-first control: on main 18385ef5e with only the new test, a_never_committed_baseline_is_not_read_as_deleted_in_a_pathspec_magic_project_directory fails. The failure is the defect #1074 reports, fixed by this change; not a new bug. - 567e058b6f65 ^2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test-a
- Red-first control for the refresh onto main 3bebe8b0: a_never_committed_baseline_is_not_read_as_deleted_in_a_pathspec_magic_project_directory fails, the defect #1074 reports. ^2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-a-never
- Refreshed onto main 3bebe8b0 with #929 and #990; the red test passes at the tip. fledge lanes run verify at 17e42ce1 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 8m40s, 3084 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed. ^2026-11-19-refreshed-onto-main-3bebe8b0-with-929-and-990-the-red-test

## Bugs

None.

## Open threads

## Timeline

- 2026-11-13T18:40:17Z · start · intent → intent · The workflow-v2 baseline history probe reads the baseline path literally, so a pathspec-magic project folder keeps its history (#1074) ^t-cf6c9b
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:19Z · advance · intent → design ·  ^t-f33202
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:19Z · skip · design → plan · CLI text and Git read behaviour only: no visuals or interactions ^t-e37132
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:21Z · advance · plan → build · native:verifying ^t-8f54b5
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - gate: native:verifying
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:21Z · advance · build → test · native:verifying ^t-df7f8b
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - gate: native:verifying
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - by: claude-code (hc t38p)
- 2026-11-13T19:22:47Z · advance · test → accept · native:verifying ^t-344a17
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - gate: native:verifying
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - by: claude-code (hc t38p)
- 2026-11-13T19:22:47Z · gate-opened · accept → accept · Implementation review of the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally ^t-a45678
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - revision: e21aefacff8900fcf8fddce0d403f58746dc8333
  - holds: accept
  - drives: review
  - by: claude-code (hc t38p)
- 2026-12-22T20:51:46Z · gate-closed · accept → accept · Implementation review of the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally (withdrawn) ^t-571c6c
  - native_change: the-workflow-v2-baseline-history-probe-reads-the-baseline-path-literally
  - revision: 34bdca887ec5b22109fd53e4f057b6e0276fc59a
  - withdrawn: The change shipped, its SpecSync change is archived and its issue is closed. These gates were left open by mistake; closing them records no new approval.
  - by: claude-code (hc t2hr)

Closed 2026-12-22: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-13-at-e21aefacf-fix-1074-with-origin-main-bb7682a78-merged-in
    claim: "At e21aefacf (fix/1074 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps: fmt, lint and check-types, cargo test (unit 3071 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including change::tests::a_never_committed_baseline_is_not_read_as_deleted_in_a_pathspec_magic_project_directory."
    result: passed
    revision: e21aefacff8900fcf8fddce0d403f58746dc8333
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: aafaaa4aac74ead5a9a24dde66621aaff624da45040dae6780311667f77810e0
    fingerprint: sha256:09679eee4c62adcf95f97bbdf2e079c5cd1809922b0e9cba7e34e510c308540b
    criteria: SPEED-1.a.2
    observed: 2026-11-13T19:22:05Z
    actor: claude-code (hc t38p)
  - id: 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test-a
    claim: "Red-first control: on main 18385ef5e with only the new test, a_never_committed_baseline_is_not_read_as_deleted_in_a_pathspec_magic_project_directory fails. The failure is the defect #1074 reports, fixed by this change; not a new bug."
    result: failed
    revision: e21aefacff8900fcf8fddce0d403f58746dc8333
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: aafaaa4aac74ead5a9a24dde66621aaff624da45040dae6780311667f77810e0
    fingerprint: sha256:567e058b6f65c2239f27c2024e80e0a6866d49f6e7ba45b166b5f5f40fca35b1
    criteria: SPEED-1.a.2
    observed: 2026-11-13T19:22:06Z
    actor: claude-code (hc t38p)
  - id: 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-a-never
    claim: "Red-first control for the refresh onto main 3bebe8b0: a_never_committed_baseline_is_not_read_as_deleted_in_a_pathspec_magic_project_directory fails, the defect #1074 reports."
    result: failed
    revision: 17e42ce125145d2d736413a627c0a37bf83bc6b6
    environment: "red control: main 3bebe8b0 plus only the new tests"
    content: ef97c85dde273b3b2a9bef64dc7fad8a4b9247e049e26b50cfb09f545d497ad7
    criteria: SPEED-1.a.2
    observed: 2026-11-19T07:18:36Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-refreshed-onto-main-3bebe8b0-with-929-and-990-the-red-test
    claim: "Refreshed onto main 3bebe8b0 with #929 and #990; the red test passes at the tip. fledge lanes run verify at 17e42ce1 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 8m40s, 3084 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed."
    result: passed
    revision: 17e42ce125145d2d736413a627c0a37bf83bc6b6
    environment: local macOS 26, rust 1.89.0, branch fix/archive-literal-paths-929-990-1074 at 17e42ce1
    content: ef97c85dde273b3b2a9bef64dc7fad8a4b9247e049e26b50cfb09f545d497ad7
    criteria: SPEED-1.a.2
    observed: 2026-11-19T07:18:36Z
    actor: claude-code (hc t4t)
```
