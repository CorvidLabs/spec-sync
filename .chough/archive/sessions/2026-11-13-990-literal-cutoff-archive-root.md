---
kind: session
id: 2026-11-13-990-literal-cutoff-archive-root
aliases: [990-literal-cutoff-archive-root]
objective: The cutoff check probes the archive root with a literal pathspec, so a project folder named like pathspec magic is not reported unreadable (#990)
modules: [change]
stage: accept
stage_status: archived
iteration: 1
native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
criteria: [SPEED-1.a.2]
files: [src/change/validate_loaded_change.rs, src/change_tests/fast_archived_reads.rs]
observations:
  - 2026-11-13-at-a5f25b136-fix-990-with-origin-main-bb7682a78-merged-in
  - 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test
  - 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-a-cutoff
  - 2026-11-19-refreshed-onto-main-3bebe8b0-with-929-and-1074-the-red-test
closed: 2026-12-22
outcome: done
---
# The cutoff check probes the archive root with a literal pathspec, so a project folder named like pathspec magic is not reported unreadable (#990)

## Goal

The cutoff check probes the archive root with a literal pathspec, so a project folder named like pathspec magic is not reported unreadable (#990)

## Where it stands

- Merged main, ran the full verify lane on the merged tree, recorded the red control

## Decisions and why

- decided: authorization is Leif's own scope approval ('#990 odd folder names', coordinator chat 2026-11-13T04:03Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form
- decided: no new lesson for change.3md, because the fix is a narrow correction an existing lesson already covers
- Refreshed onto main 3bebe8b0 (batch 4) under Leif's relayed answer of 2026-11-18 that the 2026-11-13 approvals stand, 'Yes, they stand' (from his planning session hc t4c, relayed through ss-lead t58); no approved sentence changed, and no review, approval or gate close was recorded
- Finished without walking the remaining stages: native change the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path was archived with its terminal evidence before this session reached them

## What was verified

- At a5f25b136 (fix/990 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps under the shared heavy-test lock: fmt, lint and check-types, cargo test (unit 3071 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including change::tests::a_cutoff_without_an_archive_root_is_not_unreadable_for_a_pathspec_magic_project_directory. - 763d63cc932e ^2026-11-13-at-a5f25b136-fix-990-with-origin-main-bb7682a78-merged-in
- Red-first control: on main 18385ef5e with only the new test, change::tests::a_cutoff_without_an_archive_root_is_not_unreadable_for_a_pathspec_magic_project_directory fails. The failure is the defect #990 reports, fixed by this change; it is not a new bug. - 7246168b06fa ^2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test
- Red-first control for the refresh onto main 3bebe8b0: a_cutoff_without_an_archive_root_is_not_unreadable_for_a_pathspec_magic_project_directory fails, the defect #990 reports. ^2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-a-cutoff
- Refreshed onto main 3bebe8b0 with #929 and #1074; the red test passes at the tip. fledge lanes run verify at 17e42ce1 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 8m40s, 3084 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed. ^2026-11-19-refreshed-onto-main-3bebe8b0-with-929-and-1074-the-red-test

## Bugs

None.

## Open threads

## Timeline

- 2026-11-13T16:16:48Z · start · intent → intent · The cutoff check probes the archive root with a literal pathspec, so a project folder named like pathspec magic is not reported unreadable (#990) ^t-e55af1
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - by: claude-code (hc t38p)
- 2026-11-13T16:17:06Z · advance · intent → design ·  ^t-112c2f
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - by: claude-code (hc t38p)
- 2026-11-13T16:17:06Z · skip · design → plan · Internal Git read path only: no visuals or interactions ^t-513e31
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - by: claude-code (hc t38p)
- 2026-11-13T16:17:08Z · advance · plan → build · native:verifying ^t-0150d0
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - gate: native:verifying
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - by: claude-code (hc t38p)
- 2026-11-13T16:17:08Z · advance · build → test · native:verifying ^t-d338c0
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - gate: native:verifying
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - by: claude-code (hc t38p)
- 2026-11-13T16:58:19Z · advance · test → accept · native:verifying ^t-39050a
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - gate: native:verifying
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - by: claude-code (hc t38p)
- 2026-11-13T16:58:19Z · gate-opened · accept → accept · Implementation review of the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path ^t-c0ee83
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
  - holds: accept
  - drives: review
  - by: claude-code (hc t38p)
- 2026-12-22T20:51:49Z · gate-closed · accept → accept · Implementation review of the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path (withdrawn) ^t-be33ac
  - native_change: the-cutoff-archive-root-probe-reads-the-archive-root-as-a-literal-path
  - revision: 4e0dbcba1f1003e076b107b9c1030ebd0e679464
  - withdrawn: The change shipped, its SpecSync change is archived and its issue is closed. These gates were left open by mistake; closing them records no new approval.
  - by: claude-code (hc t2hr)

Closed 2026-12-22: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-13-at-a5f25b136-fix-990-with-origin-main-bb7682a78-merged-in
    claim: "At a5f25b136 (fix/990 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps under the shared heavy-test lock: fmt, lint and check-types, cargo test (unit 3071 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including change::tests::a_cutoff_without_an_archive_root_is_not_unreadable_for_a_pathspec_magic_project_directory."
    result: passed
    revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: 9621afcea4595afd9a3df9b88919d635b03e2e15c3757cd08246eb1f7129dc31
    fingerprint: sha256:763d63cc932ea6be5ddc32ae764b132f37c158c8048fe13f0533704ee9553bb6
    criteria: SPEED-1.a.2
    observed: 2026-11-13T16:58:11Z
    actor: claude-code (hc t38p)
  - id: 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-test
    claim: "Red-first control: on main 18385ef5e with only the new test, change::tests::a_cutoff_without_an_archive_root_is_not_unreadable_for_a_pathspec_magic_project_directory fails. The failure is the defect #990 reports, fixed by this change; it is not a new bug."
    result: failed
    revision: a5f25b13601af8cdde1c1aa64dab0dc367ccd5b8
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: 9621afcea4595afd9a3df9b88919d635b03e2e15c3757cd08246eb1f7129dc31
    fingerprint: sha256:7246168b06fa24eb55de1db57304ecbdeed542c380709240973441675aff477a
    criteria: SPEED-1.a.2
    observed: 2026-11-13T16:58:13Z
    actor: claude-code (hc t38p)
  - id: 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-a-cutoff
    claim: "Red-first control for the refresh onto main 3bebe8b0: a_cutoff_without_an_archive_root_is_not_unreadable_for_a_pathspec_magic_project_directory fails, the defect #990 reports."
    result: failed
    revision: 17e42ce125145d2d736413a627c0a37bf83bc6b6
    environment: "red control: main 3bebe8b0 plus only the new tests"
    content: ef97c85dde273b3b2a9bef64dc7fad8a4b9247e049e26b50cfb09f545d497ad7
    criteria: SPEED-1.a.2
    observed: 2026-11-19T07:18:35Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-refreshed-onto-main-3bebe8b0-with-929-and-1074-the-red-test
    claim: "Refreshed onto main 3bebe8b0 with #929 and #1074; the red test passes at the tip. fledge lanes run verify at 17e42ce1 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 8m40s, 3084 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed."
    result: passed
    revision: 17e42ce125145d2d736413a627c0a37bf83bc6b6
    environment: local macOS 26, rust 1.89.0, branch fix/archive-literal-paths-929-990-1074 at 17e42ce1
    content: ef97c85dde273b3b2a9bef64dc7fad8a4b9247e049e26b50cfb09f545d497ad7
    criteria: SPEED-1.a.2
    observed: 2026-11-19T07:18:35Z
    actor: claude-code (hc t4t)
```
