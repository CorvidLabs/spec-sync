---
kind: session
id: 2026-11-20-657-688-provisional-coverage
aliases: [657-688-provisional-coverage]
objective: An in-flight change that declares a shared input covers an accepted change for now, and its archive records which one (#657); each of the two archive refusals over one stale input names the other change and says it is blocked too (#688)
stage: design
stage_status: archived
iteration: 1
native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
criteria: [SHIP-13, SHIP-13.a, SHIP-13.b, SHIP-13.c, SHIP-13.d]
observations:
  - 2026-11-20-657-red-without-the-code-at-e48d22fe
  - 2026-11-20-657-older-binaries-read-coverage-json
  - 2026-11-20-657-verify-lane-at-c7e5daba
  - 2026-11-20-657-finalize-wording-lane-at-579a5e50
  - 2026-11-20-688-red-through-the-binary-at-42a0210a
  - 2026-11-20-688-fix-lane-at-6ec5a3f5
  - 2026-11-20-688-delivery-wording-lane-at-bdc30260
closed: 2026-12-14
outcome: done
---
# An in-flight change that declares a shared input covers an accepted change for now, and its archive records which one (#657); each of the two archive refusals over one stale input names the other change and says it is blocked too (#688)

## Goal

An in-flight change that declares a shared input covers an accepted change for now, and its archive records which one (#657); each of the two archive refusals over one stale input names the other change and says it is blocked too (#688)

## Where it stands

## Decisions and why

- Scope: exactly the frozen ss-lead/gates/657-688-definition.md, which Leif approved as written (relayed by hc t4c through ss-lead t58, 2026-11-19 about 14:17Z). SHIP-13 and .a to .d are the agent's draft he approved with it, captured with that source.
- 0xLeif decided "Leif's definition approval of #657 with #688 and its one cmd_change word (relayed by hc t4c through ss-lead t58)": ""Approve as written" for the definition; "Yes, add it (Recommended)" for REQ-cmd-change-001's one word" (The definition: a Claude Code chat answer to his planning session (hc t4c), 2026-11-19 about 14:17Z, item 8 of items 8 to 10, each shown with its intent sentences marked as the builder's draft, on exactly the frozen ss-lead/gates/657-688-definition.md (SHIP-13 and .a to .d, REQ-change-167, REQ-change-168, four choices). The one word: a question dialog in his planning session (hc t4c), 2026-11-20 about 06:11Z, answering 'OK to add "provisionally-covered" to that list?' for REQ-cmd-change-001's criterion 'exact, successor-covered, or stale'. Both relayed by hc t4c through ss-lead (hc t58)); recorded by claude-code-t59; a relayed claim, not authenticated; ran specsync change approve an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one as 0xLeif
- 0xLeif decided "Leif's relayed approval of #657 with #688, its one cmd_change word and change finalize named on workflow v2 (relayed by hc t4c through ss-lead t58)": ""Approve as written" for the definition; "Yes, add it (Recommended)" for REQ-cmd-change-001's one word; Leif's six rules, rule 6 (a) and (c), for naming change finalize on workflow v2" (The definition: a Claude Code chat answer to his planning session (hc t4c), 2026-11-19 about 14:17Z, item 8 of items 8 to 10, on exactly the frozen ss-lead/gates/657-688-definition.md. The one word: a question dialog in his planning session (hc t4c), 2026-11-20 about 06:11Z. Naming change finalize: a standing OK in Leif's six rules, relayed by hc t4c on 2026-11-19 at about 14:35Z through ss-lead (hc t58): (a) a wording fix that only makes an approved sentence match tested code, and (c) the send-back it needs; applied by ss-lead on 2026-11-20 to REQ-change-167's sentence and criterion and change criterion 2; these are not his words about this text. All relayed by hc t4c through ss-lead (hc t58)); recorded by claude-code-t59; a relayed claim, not authenticated; ran specsync change approve an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one as 0xLeif
- 0xLeif decided "Leif's relayed approval of #657 with #688, its one cmd_change word, change finalize named on workflow v2, and a later change whose delivery changed the input named in REQ-change-168 (relayed by hc t4c through ss-lead t58)": ""Approve as written" for the definition; "Yes, add it (Recommended)" for REQ-cmd-change-001's one word; Leif's six rules, rule 6 (a) and (c), for naming change finalize on workflow v2 and for naming in REQ-change-168 a later change whose delivery changed the input" (The definition: a Claude Code chat answer to his planning session (hc t4c), 2026-11-19 about 14:17Z, item 8 of items 8 to 10, on exactly the frozen ss-lead/gates/657-688-definition.md. The one word: a question dialog in his planning session (hc t4c), 2026-11-20 about 06:11Z. The two wording fixes: a standing OK in Leif's six rules, relayed by hc t4c on 2026-11-19 at about 14:35Z through ss-lead (hc t58): (a) a wording fix that only makes an approved sentence match tested code, and (c) the send-back it needs. ss-lead applied it on 2026-11-20 to change finalize on workflow v2 (REQ-change-167 and change criterion 2), and again to REQ-change-168's sentence and third criterion, which now also name a later change whose delivery changed the input, as his approved SHIP-13.d asks. These are not his words about either text. All relayed by hc t4c through ss-lead (hc t58)); recorded by claude-code-t59; a relayed claim, not authenticated; ran specsync change approve an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one as 0xLeif

## What was verified

- Red first at e48d22fe, the tests alone (the code set aside): 11 compile errors, in_flight_coverer, TerminalEvidenceValidity::ProvisionallyCovered and ChangeSummary.provisional_coverage do not exist. The ported test also failed at runtime on main a28e3042: the accepted change read stale, not provisionally-covered. cargo test --bin specsync through one-lane, the neutral git config as a prefix only (#1092). - ed8a3f1c5d04 ^2026-11-20-657-red-without-the-code-at-e48d22fe
- The change's fifth criterion: released 6.3.0 (Homebrew) and main a28e3042's 6.4.0 build, on a real archive given a committed coverage.json: change status, --json change status (archived, authenticated-history), change audit --strict, change audit --strict --archives, check --strict, change list and doctor all exit 0. This branch's build reads the same archive with the same exit codes. - 8b35e3d89fae ^2026-11-20-657-older-binaries-read-coverage-json
- At c7e5daba (checked and committed), with this tree's release build first on PATH: fledge lanes run verify passed 10/10 in 7m40s through one-lane (unit 3111 passed, 2 ignored, provisional_coverage 11 of 11; integration 644; spec check 62/62, 168/168 files), the neutral git config as a prefix on the lane only (#1092); change audit --strict passes. change audit's exit status is report.errors.is_empty() with or without --strict, so the unit test's no-error-one-warning audit is also --strict's exit 0. - 5c5389a61109 ^2026-11-20-657-verify-lane-at-c7e5daba
- #657's rule 6 (a)+(c) wording fix: REQ-change-167's sentence and criterion and change criterion 2 name change finalize on workflow v2 beside change archive, as a_resumed_finalization_writes_coverage_json_like_change_archive tests; one send-back (standing OK), approval citing the two answers and rule 6 (a)+(c); checked at 579a5e50. fledge lanes run verify 10/10 in 7m26s through one-lane (unit 3111 passed, 2 ignored; integration 644; spec check 62/62, 168/168 files), the neutral git config as a prefix only (#1092); change audit --strict passes. - 3afde81e3f7e ^2026-11-20-657-finalize-wording-lane-at-579a5e50
- The tester's P-688-refusals-name-each-other through the binary, red first at 42a0210a: on a version-1 project, a later accepted change that edits the earlier change's src/a.rs without declaring it is not named by the earlier change's archive refusal (only the reopen is named); the later change's refusal names the earlier one. The guard test (a hand edit, no later change) passes. cargo test --test integration through one-lane, the neutral git config as a prefix only (#1092). - a8428920ee52 ^2026-11-20-688-red-through-the-binary-at-42a0210a
- Fixed at 449f73ee: the earlier change's refusal also names a later accepted change whose delivery changed the input (a commit its verification reaches, past its base and the earlier change's verified commit, touched the path), with 'shares'. Both binary tests pass (each refusal names the other and the reopen frees both; the guard), and provisional_coverage 11 of 11. Checked at 6ec5a3f5: fledge lanes run verify 10/10 in 7m11s through one-lane (unit 3111, 2 ignored; integration 646; spec check 62/62, 168/168 files); change audit --strict passes. - b7a57a4b88e3 ^2026-11-20-688-fix-lane-at-6ec5a3f5
- #688's rule 6 (a)+(c) wording fix: REQ-change-168's sentence and third criterion add 'or whose delivery changed it', as the binary test each_archive_refusal_over_one_stale_input_names_the_other_and_the_reopen_frees_both shows; one send-back (standing OK), approval citing Leif's two answers and rule 6 (a)+(c); checked at bdc30260. fledge lanes run verify 10/10 in 6m54s through one-lane (unit 3111, 2 ignored; integration 646; spec check 62/62, 168/168 files), the neutral git config as a prefix only (#1092); change audit --strict passes. - 4ad9d9802c9a ^2026-11-20-688-delivery-wording-lane-at-bdc30260

## Bugs

None.

## Open threads

## Timeline

- 2026-11-20T05:29:40Z · start · intent → intent · An in-flight change that declares a shared input covers an accepted change for now, and its archive records which one (#657); each of the two archive refusals over one stale input names the other change and says it is blocked too (#688) ^t-f2828f
  - revision: a28e30420c12627a384a685cd5d808fc3585b70a
  - by: claude-code (hc t59)
- 2026-11-20T06:45:11Z · gate-opened · intent → intent · Leif's definition approval of #657 with #688 and its one cmd_change word (relayed by hc t4c through ss-lead t58) ^t-b5c6b1
  - revision: a28e30420c12627a384a685cd5d808fc3585b70a
  - holds: intent
  - drives: approve
  - by: claude-code (hc t59)
- 2026-11-20T06:45:48Z · gate-closed · intent → intent · Leif's definition approval of #657 with #688 and its one cmd_change word (relayed by hc t4c through ss-lead t58) ^t-99c34d
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: a28e30420c12627a384a685cd5d808fc3585b70a
  - relayed_by:
    - decided_by: 0xLeif
    - words: "\"Approve as written\" for the definition; \"Yes, add it (Recommended)\" for REQ-cmd-change-001's one word"
    - where: The definition: a Claude Code chat answer to his planning session (hc t4c), 2026-11-19 about 14:17Z, item 8 of items 8 to 10, each shown with its intent sentences marked as the builder's draft, on exactly the frozen ss-lead/gates/657-688-definition.md (SHIP-13 and .a to .d, REQ-change-167, REQ-change-168, four choices). The one word: a question dialog in his planning session (hc t4c), 2026-11-20 about 06:11Z, answering 'OK to add "provisionally-covered" to that list?' for REQ-cmd-change-001's criterion 'exact, successor-covered, or stale'. Both relayed by hc t4c through ss-lead (hc t58)
    - recorded_by: claude-code-t59
    - native: specsync change approve an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
    - actor: 0xLeif
  - by: claude-code (hc t59)
- 2026-11-20T07:11:59Z · advance · intent → design ·  ^t-671826
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: aa368793c0e9aca4a56736852491dde37bdf53ed
  - by: claude-code (hc t59)
- 2026-11-20T07:44:22Z · gate-opened · design → design · Leif's relayed approval of #657 with #688, its one cmd_change word and change finalize named on workflow v2 (relayed by hc t4c through ss-lead t58) ^t-2845d1
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: 45ce5f59b77da2ac929b45a89612784d3612d41e
  - holds: design
  - drives: approve
  - by: claude-code (hc t59)
- 2026-11-20T07:44:22Z · direct-native-write · design → design · an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one's lifecycle records changed outside Chough: state.json changed; state implementing → approved ^t-f416c2
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: 45ce5f59b77da2ac929b45a89612784d3612d41e
  - direct_write:
    - change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
    - files:
      - state.json: changed
    - before_state: implementing
    - after_state: approved
  - by: claude-code (hc t59)
- 2026-11-20T07:44:22Z · direct-native-write · design → design · an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-75574d
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: 45ce5f59b77da2ac929b45a89612784d3612d41e
  - direct_write:
    - change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: claude-code (hc t59)
- 2026-11-20T07:44:22Z · gate-closed · design → design · Leif's relayed approval of #657 with #688, its one cmd_change word and change finalize named on workflow v2 (relayed by hc t4c through ss-lead t58) ^t-c36066
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: 45ce5f59b77da2ac929b45a89612784d3612d41e
  - relayed_by:
    - decided_by: 0xLeif
    - words: "\"Approve as written\" for the definition; \"Yes, add it (Recommended)\" for REQ-cmd-change-001's one word; Leif's six rules, rule 6 (a) and (c), for naming change finalize on workflow v2"
    - where: The definition: a Claude Code chat answer to his planning session (hc t4c), 2026-11-19 about 14:17Z, item 8 of items 8 to 10, on exactly the frozen ss-lead/gates/657-688-definition.md. The one word: a question dialog in his planning session (hc t4c), 2026-11-20 about 06:11Z. Naming change finalize: a standing OK in Leif's six rules, relayed by hc t4c on 2026-11-19 at about 14:35Z through ss-lead (hc t58): (a) a wording fix that only makes an approved sentence match tested code, and (c) the send-back it needs; applied by ss-lead on 2026-11-20 to REQ-change-167's sentence and criterion and change criterion 2; these are not his words about this text. All relayed by hc t4c through ss-lead (hc t58)
    - recorded_by: claude-code-t59
    - native: specsync change approve an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
    - actor: 0xLeif
  - by: claude-code (hc t59)
- 2026-11-20T08:41:08Z · gate-opened · design → design · Leif's relayed approval of #657 with #688, its one cmd_change word, change finalize named on workflow v2, and a later change whose delivery changed the input named in REQ-change-168 (relayed by hc t4c through ss-lead t58) ^t-65ab44
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: a67b350feafe542b465c27b7902561f411daf9c1
  - holds: design
  - drives: approve
  - by: claude-code (hc t59)
- 2026-11-20T08:41:08Z · direct-native-write · design → design · an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-ee2db3
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: a67b350feafe542b465c27b7902561f411daf9c1
  - direct_write:
    - change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: claude-code (hc t59)
- 2026-11-20T08:41:08Z · gate-closed · design → design · Leif's relayed approval of #657 with #688, its one cmd_change word, change finalize named on workflow v2, and a later change whose delivery changed the input named in REQ-change-168 (relayed by hc t4c through ss-lead t58) ^t-f324a0
  - native_change: an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
  - revision: a67b350feafe542b465c27b7902561f411daf9c1
  - relayed_by:
    - decided_by: 0xLeif
    - words: "\"Approve as written\" for the definition; \"Yes, add it (Recommended)\" for REQ-cmd-change-001's one word; Leif's six rules, rule 6 (a) and (c), for naming change finalize on workflow v2 and for naming in REQ-change-168 a later change whose delivery changed the input"
    - where: The definition: a Claude Code chat answer to his planning session (hc t4c), 2026-11-19 about 14:17Z, item 8 of items 8 to 10, on exactly the frozen ss-lead/gates/657-688-definition.md. The one word: a question dialog in his planning session (hc t4c), 2026-11-20 about 06:11Z. The two wording fixes: a standing OK in Leif's six rules, relayed by hc t4c on 2026-11-19 at about 14:35Z through ss-lead (hc t58): (a) a wording fix that only makes an approved sentence match tested code, and (c) the send-back it needs. ss-lead applied it on 2026-11-20 to change finalize on workflow v2 (REQ-change-167 and change criterion 2), and again to REQ-change-168's sentence and third criterion, which now also name a later change whose delivery changed the input, as his approved SHIP-13.d asks. These are not his words about either text. All relayed by hc t4c through ss-lead (hc t58)
    - recorded_by: claude-code-t59
    - native: specsync change approve an-in-flight-change-that-declares-a-shared-input-covers-an-accepted-change-for-now-and-its-archive-records-which-one
    - actor: 0xLeif
  - by: claude-code (hc t59)

Closed 2026-12-14: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-20-657-older-binaries-read-coverage-json
    claim: "The change's fifth criterion: released 6.3.0 (Homebrew) and main a28e3042's 6.4.0 build, on a real archive given a committed coverage.json: change status, --json change status (archived, authenticated-history), change audit --strict, change audit --strict --archives, check --strict, change list and doctor all exit 0. This branch's build reads the same archive with the same exit codes."
    result: passed
    revision: c7e5daba2b794e31975863df7ed90d1f2c152e01
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: d94588e6d0f6595361b1100b1fa6c55ef793d3486e3a31e0f12e5c5ddc8c9173
    fingerprint: sha256:8b35e3d89fae10da89a08590e45c7401f21add17bd52199d3e15bca1de4a7419
    criteria: SHIP-13.b
    observed: 2026-11-20T07:30:03Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-657-red-without-the-code-at-e48d22fe
    claim: "Red first at e48d22fe, the tests alone (the code set aside): 11 compile errors, in_flight_coverer, TerminalEvidenceValidity::ProvisionallyCovered and ChangeSummary.provisional_coverage do not exist. The ported test also failed at runtime on main a28e3042: the accepted change read stale, not provisionally-covered. cargo test --bin specsync through one-lane, the neutral git config as a prefix only (#1092)."
    result: failed
    revision: c7e5daba2b794e31975863df7ed90d1f2c152e01
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: d94588e6d0f6595361b1100b1fa6c55ef793d3486e3a31e0f12e5c5ddc8c9173
    fingerprint: sha256:ed8a3f1c5d043719806a3c143e626ff4b521219f3e668a60ac47882101ce8722
    criteria: SHIP-13, SHIP-13.a, SHIP-13.b, SHIP-13.c, SHIP-13.d
    observed: 2026-11-20T07:30:03Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-657-verify-lane-at-c7e5daba
    claim: "At c7e5daba (checked and committed), with this tree's release build first on PATH: fledge lanes run verify passed 10/10 in 7m40s through one-lane (unit 3111 passed, 2 ignored, provisional_coverage 11 of 11; integration 644; spec check 62/62, 168/168 files), the neutral git config as a prefix on the lane only (#1092); change audit --strict passes. change audit's exit status is report.errors.is_empty() with or without --strict, so the unit test's no-error-one-warning audit is also --strict's exit 0."
    result: passed
    revision: c7e5daba2b794e31975863df7ed90d1f2c152e01
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: d94588e6d0f6595361b1100b1fa6c55ef793d3486e3a31e0f12e5c5ddc8c9173
    fingerprint: sha256:5c5389a611090f6685d218ea7d8ba10f4d55dd366efd2522f0c491b0174172cb
    criteria: SHIP-13, SHIP-13.a, SHIP-13.b, SHIP-13.c, SHIP-13.d
    observed: 2026-11-20T07:30:04Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-657-finalize-wording-lane-at-579a5e50
    claim: "#657's rule 6 (a)+(c) wording fix: REQ-change-167's sentence and criterion and change criterion 2 name change finalize on workflow v2 beside change archive, as a_resumed_finalization_writes_coverage_json_like_change_archive tests; one send-back (standing OK), approval citing the two answers and rule 6 (a)+(c); checked at 579a5e50. fledge lanes run verify 10/10 in 7m26s through one-lane (unit 3111 passed, 2 ignored; integration 644; spec check 62/62, 168/168 files), the neutral git config as a prefix only (#1092); change audit --strict passes."
    result: passed
    revision: 579a5e50ae2ef228b21430d8270e34018183330a
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 2615eab5a1258124f190be4e3ca36d804b31fe46f081e690e513345dda2abb80
    fingerprint: sha256:3afde81e3f7e01447f9b6c590de0346b1e4055075301b63bd5920b9051a4a1ad
    criteria: SHIP-13.b
    observed: 2026-11-20T07:54:48Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-688-fix-lane-at-6ec5a3f5
    claim: "Fixed at 449f73ee: the earlier change's refusal also names a later accepted change whose delivery changed the input (a commit its verification reaches, past its base and the earlier change's verified commit, touched the path), with 'shares'. Both binary tests pass (each refusal names the other and the reopen frees both; the guard), and provisional_coverage 11 of 11. Checked at 6ec5a3f5: fledge lanes run verify 10/10 in 7m11s through one-lane (unit 3111, 2 ignored; integration 646; spec check 62/62, 168/168 files); change audit --strict passes."
    result: passed
    revision: 6ec5a3f5f919a1a3fb20040bc38694e7ea655f6c
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 7646c1ab311716d7857eea7be05d547381f01cbd570b2bd3980c9dffc2c53a1d
    fingerprint: sha256:b7a57a4b88e3b620f3e18fd02308b0b57ef69e32f8bfc39f0b06b84fd3076fb9
    criteria: SHIP-13.d
    observed: 2026-11-20T08:40:17Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-688-red-through-the-binary-at-42a0210a
    claim: "The tester's P-688-refusals-name-each-other through the binary, red first at 42a0210a: on a version-1 project, a later accepted change that edits the earlier change's src/a.rs without declaring it is not named by the earlier change's archive refusal (only the reopen is named); the later change's refusal names the earlier one. The guard test (a hand edit, no later change) passes. cargo test --test integration through one-lane, the neutral git config as a prefix only (#1092)."
    result: failed
    revision: 6ec5a3f5f919a1a3fb20040bc38694e7ea655f6c
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 7646c1ab311716d7857eea7be05d547381f01cbd570b2bd3980c9dffc2c53a1d
    fingerprint: sha256:a8428920ee528b5f7a77cba46153fcb3c8e0536553596526dd18e155cb7e76a3
    criteria: SHIP-13.d
    observed: 2026-11-20T08:40:17Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-688-delivery-wording-lane-at-bdc30260
    claim: "#688's rule 6 (a)+(c) wording fix: REQ-change-168's sentence and third criterion add 'or whose delivery changed it', as the binary test each_archive_refusal_over_one_stale_input_names_the_other_and_the_reopen_frees_both shows; one send-back (standing OK), approval citing Leif's two answers and rule 6 (a)+(c); checked at bdc30260. fledge lanes run verify 10/10 in 6m54s through one-lane (unit 3111, 2 ignored; integration 646; spec check 62/62, 168/168 files), the neutral git config as a prefix only (#1092); change audit --strict passes."
    result: passed
    revision: bdc3026000c47ba1031259650bf584123989788b
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: 5177085ac2ed8251bb4bc8485d7c76f3024f822472aec854f759d41cb97521a6
    fingerprint: sha256:4ad9d9802c9a6e1a4dd315ef1d668ff280dcb4ccb62529d4a30daa1cf70775bb
    criteria: SHIP-13.d
    observed: 2026-11-20T08:48:36Z
    actor: claude-code (hc t59)
```
