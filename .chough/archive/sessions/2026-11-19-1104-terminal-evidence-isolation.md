---
kind: session
id: 2026-11-19-1104-terminal-evidence-isolation
aliases: [1104-terminal-evidence-isolation]
objective: One change whose records fail validation no longer decides another change's terminal evidence (#1104)
intent_scope: CHANGE
modules: [change]
stage: build
stage_status: archived
iteration: 1
native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
criteria: [CHANGE-7, CHANGE-8]
observations:
  - 2026-11-19-1104-red-s1-s2-at-418bd2ec
  - 2026-11-19-1104-red-dependency-tests-before-the-fix
  - 2026-11-19-1104-verify-lane-at-b3c2cc0b
  - 2026-11-20-1104-red-shared-constant-at-31b3a26a
  - 2026-11-20-1104-verify-lane-at-880dedcb
  - 2026-11-20-1104-codex-round-1-at-a5befd2b
  - 2026-11-20-1104-codex-round-2-at-2e06e357
closed: 2026-12-14
outcome: done
---
# One change whose records fail validation no longer decides another change's terminal evidence (#1104)

## Goal

One change whose records fail validation no longer decides another change's terminal evidence (#1104)

## Where it stands

- Rework built and checked at 880dedcb: main a28e3042 merged in, criterion 2 reworded and tests/integration.rs declared on the relayed sources, the shared constant red then green, the three audit assertions; lane 10/10 and change audit --strict pass

## Decisions and why

- 0xLeif decided "Approve the scope of one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence": "approve 1104 as written" (Claude Code chat with his planning session (hc t4c), 2026-11-19 about 15:12Z, on the frozen ss-lead/gates/1104-definition.md, with its three choices as recommended (a bug fix with no new requirement text; an unreadable state.json counts against a successor search only; no warning line in other changes' status); relayed by hc t4c through ss-lead (hc t58)); recorded by claude-code-t59; a relayed claim, not authenticated; ran specsync change approve one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence as 0xLeif
- #1104's evidence is recorded against existing criteria, not a new one: CHANGE-7 ('At any moment I can ask what state a change is in and be told the single next thing to do'), since the bug was one change's status reporting another change's broken history, and CHANGE-8 ('I can see every change in flight at once') for change list. Leif approved #1104 as needing no new text, so no criterion is captured; directed by ss-lead (hc t58), 2026-11-19, as #1083 referenced SETUP-2.b
- 0xLeif decided "Leif's relayed approval of #1104's reworded criterion 2 and its declared tests/integration.rs (relayed by hc t4c through ss-lead t58)": "Leif's six rules, rule 6 (a) and (c), for criterion 2; "yes to all 3" for tests/integration.rs" (Criterion 2: a standing OK in Leif's six rules, relayed by hc t4c on 2026-11-19 at about 14:35Z through ss-lead (hc t58): (a) a wording fix that only makes an approved sentence match tested code, and (c) the send-back it needs; applied by ss-lead to this exact text of criterion 2 on 2026-11-19; these are not his words about this text. tests/integration.rs: his one-time yes, "yes to all 3", in a Claude Code chat message to his planning session (hc t4c) on 2026-11-20 at about 01:00Z, answering item 1, '#1104 and #428 edit four test files their scope doesn't list. May the builder add those paths in the send-backs already planned? No wording or behaviour changes.'; relayed by hc t4c through ss-lead (hc t58)); recorded by claude-code-t59; a relayed claim, not authenticated; ran specsync change approve one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence as 0xLeif
- History rewritten onto the corrected main. The commit ids this session's notes and the change's verification records name map to: 880237c8 -> ff30c9cd, 418bd2ec -> 2ce39d47, 71ea5bac -> fd64caa9, 06ac04fe -> 49e4f183, 1d27ec5a -> c16b371f, b433de44 -> c869e8be, 0dbce8cb -> 856ed85c, 39496a1e -> a4c84e4e, b3c2cc0b -> 97bd2a93, 38b2dbfb -> 47df755c, 21233b79 -> d29b456b.
- The change's base_commit 2cc0897f is main before the history was rewritten onto the corrected main; its tree equals 7d8370f4's.

## What was verified

- Red first, before the fix: with the tests of 418bd2ec on 880237c8, an archive committed before another change's bad commit (tester2's S1) reads corrupt-history with that other change's 'duplicates state at commit' reason; the broken change's own failure test passes, as it must. Fixed in 71ea5bac. - 90b5664acaf7 ^2026-11-19-1104-red-s1-s2-at-418bd2ec
- The dependency tests of 06ac04fe, written after the fix, fail against the pre-fix sources: an accepted change with unchanged inputs and an unreadable state elsewhere does not read exact, and a failed candidate is not named in a successor search. - 4562c1088b20 ^2026-11-19-1104-red-dependency-tests-before-the-fix
- At b3c2cc0b (checked and committed), fledge lanes run verify passed 10/10 steps in 11m42s through one-lane: unit 3099 passed (2 ignored), integration 630, spec check 166/166 files. Includes the S1 integration test through the binary (status, change list, ship-status, audit --archives, a third change shipped). The neutral git config was a prefix on the lane command only (#1092). - c270e62ec6fa ^2026-11-19-1104-verify-lane-at-b3c2cc0b
- Red first at 31b3a26a: the_successor_search_reads_the_words_both_writers_write fails to compile, E0425 cannot find value CHANGED_AFTER_ACCEPTANCE, before the shared constant exists; everything else in the test compiles. cargo test --bin specsync through one-lane, the neutral git config as a prefix only (#1092). - 33e73e24dcb3 ^2026-11-20-1104-red-shared-constant-at-31b3a26a
- At 880dedcb (main a28e3042 merged in, sent back, reworded criterion 2 approved, checked and committed), with this tree's own release build (specsync 6.4.0) first on PATH: fledge lanes run verify passed 10/10 steps in 9m37s through one-lane (unit 3106 passed, 2 ignored, including #1104's six unit tests and the shared-constant test; integration 645, including the binary test's three audit assertions: plain change audit exits 1 with the error on a change open and archived at once and passes on S1, change audit --archives exits 1 naming it on S1; spec check 62/62 specs, 168/168 files), the neutral git config as a prefix on the lane only (#1092). specsync change audit --strict against origin/main a28e3042 passes. - f597adda7f4b ^2026-11-20-1104-verify-lane-at-880dedcb
- Codex's and corvid-agent's first round on #1114: red first at f39d6921 (5 of 11 fail: deadline, collision verdict, a no-spec change named, rolled-back retirement, over-blame) and ca1f054b (parity test, E0425); fixed at ae4172a4; checked at a5befd2b. With this tree's release build first on PATH, fledge lanes run verify passed 10/10 in 9m00s through one-lane (unit 3112 passed, 2 ignored; integration 645; spec check 62/62, 168/168 files), the neutral git config as a prefix on the lane only (#1092); change audit --strict passes. - 1f41de72aa17 ^2026-11-20-1104-codex-round-1-at-a5befd2b
- Codex's second round on #1114: red first at 9ea421e6 (3 of 3 fail: a healthy legacy accepted change told to reopen, a failed archive's verdict recomputed in the scope, a rollback to an open workspace with no archive not reported); fixed and checked at 2e06e357. With this tree's release build first on PATH, fledge lanes run verify passed 10/10 in 14m35s through one-lane (unit 3115 passed, 2 ignored; integration 645; spec check 62/62, 168/168 files), the neutral git config as a prefix on the lane only (#1092); change audit --strict passes. - 09a2627b4b81 ^2026-11-20-1104-codex-round-2-at-2e06e357

## Bugs

None.

## Open threads

## Timeline

- 2026-11-19T17:17:14Z · start · intent → intent · One change whose records fail validation no longer decides another change's terminal evidence (#1104) ^t-d0a1b6
  - revision: 2cc0897fc00eee7db2b07f5134ba05639af39018
  - by: claude-code (hc t59)
- 2026-11-19T17:22:12Z · advance · intent → design ·  ^t-ded7b1
  - revision: 2cc0897fc00eee7db2b07f5134ba05639af39018
  - by: claude-code (hc t59)
- 2026-11-19T17:23:12Z · skip · design → plan · No visuals or interactions: status verdicts only ^t-70af62
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: 2cc0897fc00eee7db2b07f5134ba05639af39018
  - by: claude-code (hc t59)
- 2026-11-19T17:23:12Z · gate-opened · plan → plan · Approve the scope of one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence ^t-70b309
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: 2cc0897fc00eee7db2b07f5134ba05639af39018
  - holds: plan
  - drives: approve
  - by: claude-code (hc t59)
- 2026-11-19T17:23:12Z · gate-closed · plan → plan · Approve the scope of one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence ^t-67e23d
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: 2cc0897fc00eee7db2b07f5134ba05639af39018
  - relayed_by:
    - decided_by: 0xLeif
    - words: approve 1104 as written
    - where: Claude Code chat with his planning session (hc t4c), 2026-11-19 about 15:12Z, on the frozen ss-lead/gates/1104-definition.md, with its three choices as recommended (a bug fix with no new requirement text; an unreadable state.json counts against a successor search only; no warning line in other changes' status); relayed by hc t4c through ss-lead (hc t58)
    - recorded_by: claude-code-t59
    - native: specsync change approve one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
    - actor: 0xLeif
  - by: claude-code (hc t59)
- 2026-11-19T17:23:19Z · advance · plan → build · native:approved ^t-94f997
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - gate: native:approved
  - revision: 2cc0897fc00eee7db2b07f5134ba05639af39018
  - by: claude-code (hc t59)
- 2026-11-19T20:14:07Z · advance · build → test · native:verifying ^t-7fcc37
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - gate: native:verifying
  - revision: b3c2cc0b4c72e55195a205a841bc00afe35d7db4
  - by: claude-code (hc t59)
- 2026-11-19T20:14:15Z · advance · test → accept · native:verifying ^t-68d7c0
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - gate: native:verifying
  - revision: b3c2cc0b4c72e55195a205a841bc00afe35d7db4
  - by: claude-code (hc t59)
- 2026-11-19T20:14:25Z · gate-opened · accept → accept · Implementation review of one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence ^t-c7eb62
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: b3c2cc0b4c72e55195a205a841bc00afe35d7db4
  - holds: accept
  - drives: review
  - by: claude-code (hc t59)
- 2026-11-20T03:02:26Z · back · accept → build · Rework before review: criterion 2 reworded under standing OK rule 6 (a)+(c); tests/integration.rs declared on Leif's one-time yes; one shared constant for 'changed after acceptance'; three audit test tightenings. History rewritten onto the corrected main, then main a28e3042 merged in. ^t-f25b27
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - gate: native:verifying
  - revision: d29b456bfb9261deb925c93e298608532d3c354b
  - refresh: build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 3 observation(s) to re-check with `chough status`
  - by: claude-code (hc t59)
- 2026-11-20T03:02:32Z · gate-closed · build → build · Implementation review of one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence ^t-ccb2eb
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: d29b456bfb9261deb925c93e298608532d3c354b
  - by: claude-code (hc t59)
- 2026-11-20T03:07:11Z · gate-opened · build → build · Leif's relayed approval of #1104's reworded criterion 2 and its declared tests/integration.rs (relayed by hc t4c through ss-lead t58) ^t-213bbf
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: f2d135773c8bf5e6b32b41571c16d4aeed7a8ab7
  - holds: build
  - drives: approve
  - by: claude-code (hc t59)
- 2026-11-20T03:07:11Z · direct-native-write · build → build · one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-a2dfe1
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: f2d135773c8bf5e6b32b41571c16d4aeed7a8ab7
  - direct_write:
    - change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: claude-code (hc t59)
- 2026-11-20T03:07:11Z · gate-closed · build → build · Leif's relayed approval of #1104's reworded criterion 2 and its declared tests/integration.rs (relayed by hc t4c through ss-lead t58) ^t-968c0e
  - native_change: one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
  - revision: f2d135773c8bf5e6b32b41571c16d4aeed7a8ab7
  - relayed_by:
    - decided_by: 0xLeif
    - words: Leif's six rules, rule 6 (a) and (c), for criterion 2; "yes to all 3" for tests/integration.rs
    - where: Criterion 2: a standing OK in Leif's six rules, relayed by hc t4c on 2026-11-19 at about 14:35Z through ss-lead (hc t58): (a) a wording fix that only makes an approved sentence match tested code, and (c) the send-back it needs; applied by ss-lead to this exact text of criterion 2 on 2026-11-19; these are not his words about this text. tests/integration.rs: his one-time yes, "yes to all 3", in a Claude Code chat message to his planning session (hc t4c) on 2026-11-20 at about 01:00Z, answering item 1, '#1104 and #428 edit four test files their scope doesn't list. May the builder add those paths in the send-backs already planned? No wording or behaviour changes.'; relayed by hc t4c through ss-lead (hc t58)
    - recorded_by: claude-code-t59
    - native: specsync change approve one-change-whose-records-fail-validation-no-longer-decides-another-change-s-terminal-evidence
    - actor: 0xLeif
  - by: claude-code (hc t59)

Closed 2026-12-14: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-19-1104-red-dependency-tests-before-the-fix
    claim: "The dependency tests of 06ac04fe, written after the fix, fail against the pre-fix sources: an accepted change with unchanged inputs and an unreadable state elsewhere does not read exact, and a failed candidate is not named in a successor search."
    result: failed
    revision: 38b2dbfb2ffd1cc5db7ce186f15041c29be1601a
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 4536f5d9e339c8c46fd9a45f49e7b89839ccc5fc3b324fbc5cba75dad01f9d5e
    fingerprint: sha256:4562c1088b209c5f66c7788d86c416fab1dba44fe694a507b91946b71ccb9532
    criteria: CHANGE-7
    observed: 2026-11-19T20:15:38Z
    actor: claude-code (hc t59)
  - id: 2026-11-19-1104-red-s1-s2-at-418bd2ec
    claim: "Red first, before the fix: with the tests of 418bd2ec on 880237c8, an archive committed before another change's bad commit (tester2's S1) reads corrupt-history with that other change's 'duplicates state at commit' reason; the broken change's own failure test passes, as it must. Fixed in 71ea5bac."
    result: failed
    revision: 38b2dbfb2ffd1cc5db7ce186f15041c29be1601a
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 4536f5d9e339c8c46fd9a45f49e7b89839ccc5fc3b324fbc5cba75dad01f9d5e
    fingerprint: sha256:90b5664acaf75c9b352aa8a715b7fe0861667bff0317743902ce7218c54a323b
    criteria: CHANGE-7
    observed: 2026-11-19T20:15:38Z
    actor: claude-code (hc t59)
  - id: 2026-11-19-1104-verify-lane-at-b3c2cc0b
    claim: "At b3c2cc0b (checked and committed), fledge lanes run verify passed 10/10 steps in 11m42s through one-lane: unit 3099 passed (2 ignored), integration 630, spec check 166/166 files. Includes the S1 integration test through the binary (status, change list, ship-status, audit --archives, a third change shipped). The neutral git config was a prefix on the lane command only (#1092)."
    result: passed
    revision: 38b2dbfb2ffd1cc5db7ce186f15041c29be1601a
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 4536f5d9e339c8c46fd9a45f49e7b89839ccc5fc3b324fbc5cba75dad01f9d5e
    fingerprint: sha256:c270e62ec6fabd5d1cf7335da4c4188e3b911529d4c39eb4dadff17bf5d71561
    criteria: CHANGE-7, CHANGE-8
    observed: 2026-11-19T20:15:39Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-1104-red-shared-constant-at-31b3a26a
    claim: "Red first at 31b3a26a: the_successor_search_reads_the_words_both_writers_write fails to compile, E0425 cannot find value CHANGED_AFTER_ACCEPTANCE, before the shared constant exists; everything else in the test compiles. cargo test --bin specsync through one-lane, the neutral git config as a prefix only (#1092)."
    result: failed
    revision: 880dedcbf94ccd8d8e88ae9d786d42b38c45044c
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 5cafb6cceb18a3f12164612296a31f68ffcd279cf1dff0b68ef5ad8f45bdbc6f
    fingerprint: sha256:33e73e24dcb3d5a758206c08b9362f6aa016e0de88d7957556b6d53f17585621
    criteria: CHANGE-7
    observed: 2026-11-20T03:38:39Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-1104-verify-lane-at-880dedcb
    claim: "At 880dedcb (main a28e3042 merged in, sent back, reworded criterion 2 approved, checked and committed), with this tree's own release build (specsync 6.4.0) first on PATH: fledge lanes run verify passed 10/10 steps in 9m37s through one-lane (unit 3106 passed, 2 ignored, including #1104's six unit tests and the shared-constant test; integration 645, including the binary test's three audit assertions: plain change audit exits 1 with the error on a change open and archived at once and passes on S1, change audit --archives exits 1 naming it on S1; spec check 62/62 specs, 168/168 files), the neutral git config as a prefix on the lane only (#1092). specsync change audit --strict against origin/main a28e3042 passes."
    result: passed
    revision: 880dedcbf94ccd8d8e88ae9d786d42b38c45044c
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 5cafb6cceb18a3f12164612296a31f68ffcd279cf1dff0b68ef5ad8f45bdbc6f
    fingerprint: sha256:f597adda7f4b2107d17b3c0d6c96832aff0a2e5cce01be4346d58a901d61e931
    criteria: CHANGE-7, CHANGE-8
    observed: 2026-11-20T03:38:40Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-1104-codex-round-1-at-a5befd2b
    claim: "Codex's and corvid-agent's first round on #1114: red first at f39d6921 (5 of 11 fail: deadline, collision verdict, a no-spec change named, rolled-back retirement, over-blame) and ca1f054b (parity test, E0425); fixed at ae4172a4; checked at a5befd2b. With this tree's release build first on PATH, fledge lanes run verify passed 10/10 in 9m00s through one-lane (unit 3112 passed, 2 ignored; integration 645; spec check 62/62, 168/168 files), the neutral git config as a prefix on the lane only (#1092); change audit --strict passes."
    result: passed
    revision: a5befd2b1ccae82e4de3cc28311027d0ce5b0f26
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 321ffd2afc649102824a3d37b3c42cb7f080d5c8455f09dd4359366680a0b286
    fingerprint: sha256:1f41de72aa172ba2408e2c0e99314a4ae947f487aa4d32716cadc25ffeb9b844
    criteria: CHANGE-7, CHANGE-8
    observed: 2026-11-20T04:24:53Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-1104-codex-round-2-at-2e06e357
    claim: "Codex's second round on #1114: red first at 9ea421e6 (3 of 3 fail: a healthy legacy accepted change told to reopen, a failed archive's verdict recomputed in the scope, a rollback to an open workspace with no archive not reported); fixed and checked at 2e06e357. With this tree's release build first on PATH, fledge lanes run verify passed 10/10 in 14m35s through one-lane (unit 3115 passed, 2 ignored; integration 645; spec check 62/62, 168/168 files), the neutral git config as a prefix on the lane only (#1092); change audit --strict passes."
    result: passed
    revision: 2e06e3577bd33f1a71f5079c6cb778cc84847756
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 6d43111f0fa8b8c1c85cafb5448fb2e21982e48c96aea08fe5dd7553188d3efa
    fingerprint: sha256:09a2627b4b81688c20220ceaf6558faa6e36dc5b050c071d3f11563bf903523f
    criteria: CHANGE-7, CHANGE-8
    observed: 2026-11-20T05:13:57Z
    actor: claude-code (hc t59)
```
