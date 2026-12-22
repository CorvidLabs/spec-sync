---
kind: session
id: 2026-11-13-945-961-upstream-archive-lookup
aliases: [945-961-upstream-archive-lookup]
objective: "The upstream archive lookup reads tree entries as bytes and knows an archive HEAD already holds after an upstream merge (#945, #961)"
modules: [change]
stage: accept
stage_status: archived
iteration: 1
native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
criteria: [SHIP-3.c]
files: [src/change/consider_accepted_evidence_anchor.rs, src/change_tests/upstream_archive.rs]
observations:
  - 2026-11-13-at-57bc249e1-fix-945-961-with-origin-main-bb7682a78-merged-in
  - 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-tests-an
  - 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-an
  - 2026-11-19-refreshed-onto-main-3bebe8b0-with-965-both-red-tests-pass-at
  - 2026-11-19-after-the-tester-s-block-on-f740d0a2-945-s-real-reopen-flow
  - 2026-11-19-supersedes-the-945-entry-recorded-at-0e9977c2-for-where-the
closed: 2026-12-22
outcome: done
---
# The upstream archive lookup reads tree entries as bytes and knows an archive HEAD already holds after an upstream merge (#945, #961)

## Goal

The upstream archive lookup reads tree entries as bytes and knows an archive HEAD already holds after an upstream merge (#945, #961)

## Where it stands

- Merged main, ran the full verify lane on the merged tree, recorded the red control

## Decisions and why

- decided: authorization is Leif's own scope approval ('#945 + #961 (one PR)', coordinator chat 2026-11-13T04:39Z, relayed by claude-code-t370), recorded natively as 0xLeif in relay form
- decided: no new lesson for change.3md, because the change is narrow and an existing lesson covers it
- Refreshed onto main 3bebe8b0 (batch 5) under Leif's relayed answer of 2026-11-18 that the 2026-11-13 approvals stand, 'Yes, they stand' (from his planning session hc t4c, relayed through ss-lead t58); no approved sentence changed, and no review, approval or gate close was recorded
- Finished without walking the remaining stages: native change the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream was archived with its terminal evidence before this session reached them

## What was verified

- At 57bc249e1 (fix/945-961 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps: fmt, lint and check-types, cargo test (unit 3072 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including the upstream_archive tests for a non-UTF-8 package and an upstream rename HEAD already holds. - 44d67eeab6af ^2026-11-13-at-57bc249e1-fix-945-961-with-origin-main-bb7682a78-merged-in
- Red-first control: on main 18385ef5e with only the new tests, an_unrelated_non_utf8_archive_package_does_not_stop_the_upstream_lookup and an_upstream_rename_of_an_archive_head_already_contains_is_not_reported fail. These are the defects #945 and #961 report, fixed by this change; not new bugs. - 541859c9cabc ^2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-tests-an
- Red-first control for the refresh onto main 3bebe8b0: an_unrelated_non_utf8_archive_package_does_not_stop_the_upstream_lookup (#961) and an_upstream_rename_of_an_archive_head_already_contains_is_not_reported (#945) both fail, the defects the issues report. ^2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-an
- Refreshed onto main 3bebe8b0 with #965; both red tests pass at the tip. fledge lanes run verify at e816e662 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 10m29s, 3079 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed. ^2026-11-19-refreshed-onto-main-3bebe8b0-with-965-both-red-tests-pass-at
- After the tester's BLOCK on f740d0a2 (#945's real reopen flow still refused after an upstream rename): containment of an upstream archive is now decided by HEAD's history (log -1 --find-object=<state.json blob> HEAD -- :(top,literal)<archive root>, no renames; a Git failure is cannot-tell), not HEAD's tree. archived_upstream::a_reopened_change_reviews_after_the_remote_default_renames_its_archive runs the real flow (finalize, reopen, check --commit, upstream rename, review) with a bare origin plus a no-rename control; it fails on f740d0a2 with 'already archived on origin/main' at the rename commit and passes now. fledge lanes run verify at 0e9977c2 with GIT_CONFIG_GLOBAL=/dev/null: 10/10 steps, 3079 unit and 628 integration tests, strict specs 62/62, 100% file and LOC coverage; change audit --strict and pre-push passed. ^2026-11-19-after-the-tester-s-block-on-f740d0a2-945-s-real-reopen-flow
- Supersedes the #945 entry recorded at 0e9977c2 for where the real-flow test lives. change audit --strict refused tests/integration/archived_upstream.rs (not among #945's declared paths), so the pushed 77723e4f fails the strict audit. The same real flow (finalize and archive on main, branch, stale the evidence, reopen_change, check, upstream rename, record_scoped_review) now runs as change::tests::a_reopened_change_reviews_after_the_remote_default_renames_its_archive in src/change_tests/upstream_archive.rs with a bare origin and the no-rename control. It fails on f740d0a2's lookup (Archived at the rename commit) and passes now. The integration file is back to main's bytes. fledge lanes run verify at a783d291 with GIT_CONFIG_GLOBAL=/dev/null: 10/10 steps, 3080 unit and 627 integration tests, strict specs 62/62, 100% file and LOC coverage. ^2026-11-19-supersedes-the-945-entry-recorded-at-0e9977c2-for-where-the

## Bugs

None.

## Open threads

## Timeline

- 2026-11-13T18:40:12Z · start · intent → intent · The upstream archive lookup reads tree entries as bytes and knows an archive HEAD already holds after an upstream merge (#945, #961) ^t-137757
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:14Z · advance · intent → design ·  ^t-4be702
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:15Z · skip · design → plan · CLI text and Git read behaviour only: no visuals or interactions ^t-aaa9ce
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:16Z · advance · plan → build · native:verifying ^t-6ab36d
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - gate: native:verifying
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - by: claude-code (hc t38p)
- 2026-11-13T18:40:17Z · advance · build → test · native:verifying ^t-df7875
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - gate: native:verifying
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - by: claude-code (hc t38p)
- 2026-11-13T19:22:35Z · advance · test → accept · native:verifying ^t-541aae
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - gate: native:verifying
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - by: claude-code (hc t38p)
- 2026-11-13T19:22:35Z · gate-opened · accept → accept · Implementation review of the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream ^t-b72bc2
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
  - holds: accept
  - drives: review
  - by: claude-code (hc t38p)
- 2026-12-22T20:51:48Z · gate-closed · accept → accept · Implementation review of the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream (withdrawn) ^t-4b6607
  - native_change: the-upstream-archive-lookup-reads-tree-entries-as-bytes-and-knows-an-archive-head-already-holds-after-an-upstream
  - revision: d08800a0a2dbd3b9062628b49ed090c15de26897
  - withdrawn: The change shipped, its SpecSync change is archived and its issue is closed. These gates were left open by mistake; closing them records no new approval.
  - by: claude-code (hc t2hr)

Closed 2026-12-22: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-13-at-57bc249e1-fix-945-961-with-origin-main-bb7682a78-merged-in
    claim: "At 57bc249e1 (fix/945-961 with origin/main bb7682a78 merged in), fledge lanes run verify passed 10/10 steps: fmt, lint and check-types, cargo test (unit 3072 passed, 2 ignored; integration 619 passed), release build, strict spec check, and the CI script tests, including the upstream_archive tests for a non-UTF-8 package and an upstream rename HEAD already holds."
    result: passed
    revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: 31a1118a6f4ceb948c11a5757bb6cf3eb59c49f006c9e4e8dfa1012d6ef48a90
    fingerprint: sha256:44d67eeab6af9a5c17188f39007c803814f686880181940681bccfe8576966e9
    criteria: SHIP-3.c
    observed: 2026-11-13T19:22:04Z
    actor: claude-code (hc t38p)
  - id: 2026-11-13-red-first-control-on-main-18385ef5e-with-only-the-new-tests-an
    claim: "Red-first control: on main 18385ef5e with only the new tests, an_unrelated_non_utf8_archive_package_does_not_stop_the_upstream_lookup and an_upstream_rename_of_an_archive_head_already_contains_is_not_reported fail. These are the defects #945 and #961 report, fixed by this change; not new bugs."
    result: failed
    revision: 57bc249e1a12a47a465304ddd64de2cc942f8b01
    environment: macOS 26 (Darwin 25.5.0), Apple M1 Ultra, local worktree
    content: 31a1118a6f4ceb948c11a5757bb6cf3eb59c49f006c9e4e8dfa1012d6ef48a90
    fingerprint: sha256:541859c9cabc55033d8d973455e632af726130991ee156d067c676ee53d0d756
    criteria: SHIP-3.c
    observed: 2026-11-13T19:22:04Z
    actor: claude-code (hc t38p)
  - id: 2026-11-19-red-first-control-for-the-refresh-onto-main-3bebe8b0-an
    claim: "Red-first control for the refresh onto main 3bebe8b0: an_unrelated_non_utf8_archive_package_does_not_stop_the_upstream_lookup (#961) and an_upstream_rename_of_an_archive_head_already_contains_is_not_reported (#945) both fail, the defects the issues report."
    result: failed
    revision: e816e662ca6499b57e5cacb0298e5f323db97872
    environment: "red control: main 3bebe8b0 plus only the new tests"
    content: eefd1f01777b5d272f6fcdc0d07cf4155c59637b94cd372fb71af18daa9d9c72
    criteria: SHIP-3.c
    observed: 2026-11-19T07:33:30Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-refreshed-onto-main-3bebe8b0-with-965-both-red-tests-pass-at
    claim: "Refreshed onto main 3bebe8b0 with #965; both red tests pass at the tip. fledge lanes run verify at e816e662 with GIT_CONFIG_GLOBAL=/dev/null (#1092): 10 of 10 steps in 10m29s, 3079 unit and 627 integration tests passed, strict specs 62/62, file and LOC coverage 100%; change audit --strict and pre-push passed."
    result: passed
    revision: e816e662ca6499b57e5cacb0298e5f323db97872
    environment: local macOS 26, rust 1.89.0, branch fix/upstream-archive-945-961-965 at e816e662
    content: eefd1f01777b5d272f6fcdc0d07cf4155c59637b94cd372fb71af18daa9d9c72
    criteria: SHIP-3.c
    observed: 2026-11-19T07:33:31Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-after-the-tester-s-block-on-f740d0a2-945-s-real-reopen-flow
    claim: "After the tester's BLOCK on f740d0a2 (#945's real reopen flow still refused after an upstream rename): containment of an upstream archive is now decided by HEAD's history (log -1 --find-object=<state.json blob> HEAD -- :(top,literal)<archive root>, no renames; a Git failure is cannot-tell), not HEAD's tree. archived_upstream::a_reopened_change_reviews_after_the_remote_default_renames_its_archive runs the real flow (finalize, reopen, check --commit, upstream rename, review) with a bare origin plus a no-rename control; it fails on f740d0a2 with 'already archived on origin/main' at the rename commit and passes now. fledge lanes run verify at 0e9977c2 with GIT_CONFIG_GLOBAL=/dev/null: 10/10 steps, 3079 unit and 628 integration tests, strict specs 62/62, 100% file and LOC coverage; change audit --strict and pre-push passed."
    result: passed
    revision: 0e9977c27bebf6b066fb1c09de3c038869e88f3b
    environment: local macOS 26, rust 1.89.0, branch fix/upstream-archive-945-961-965 at 0e9977c2
    content: 7e21a250e3b4d7e24e8a6ca016fbb3ee4891887f0b2ede8dce8fc0b00e983ff7
    criteria: SHIP-3.c
    observed: 2026-11-19T08:20:14Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-supersedes-the-945-entry-recorded-at-0e9977c2-for-where-the
    claim: "Supersedes the #945 entry recorded at 0e9977c2 for where the real-flow test lives. change audit --strict refused tests/integration/archived_upstream.rs (not among #945's declared paths), so the pushed 77723e4f fails the strict audit. The same real flow (finalize and archive on main, branch, stale the evidence, reopen_change, check, upstream rename, record_scoped_review) now runs as change::tests::a_reopened_change_reviews_after_the_remote_default_renames_its_archive in src/change_tests/upstream_archive.rs with a bare origin and the no-rename control. It fails on f740d0a2's lookup (Archived at the rename commit) and passes now. The integration file is back to main's bytes. fledge lanes run verify at a783d291 with GIT_CONFIG_GLOBAL=/dev/null: 10/10 steps, 3080 unit and 627 integration tests, strict specs 62/62, 100% file and LOC coverage."
    result: passed
    revision: a783d291336f4ac9538a3c0706d20685c70efd0c
    environment: local macOS 26, rust 1.89.0, branch fix/upstream-archive-945-961-965 at a783d291
    content: 3af1d0333fe8b5b53cec8d1c6b38bdb0e39ade79c1008a6b41aeb066eff772a7
    criteria: SHIP-3.c
    observed: 2026-11-19T08:43:44Z
    actor: claude-code (hc t4t)
```
