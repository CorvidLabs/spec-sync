---
kind: session
id: 2026-11-19-1085-rebase-stale-delta
aliases: [1085-rebase-stale-delta]
objective: When a MODIFIED delta is stale only because main edited the same requirement, change check merges base, main and the delta word by word; non-overlapping edits rebase the delta automatically, keep the approval and record the rebase; overlapping edits are refused as today (#1085, Leif's approval on the issue, relayed by hc t4c)
modules: [change]
stage: accept
stage_status: archived
iteration: 1
native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
criteria: [CHANGE-6.a, CHANGE-6.c]
observations:
  - 2026-11-19-covers-req-change-161-req-change-122-and-req-cmd-change-038
  - 2026-11-19-after-fable-lead-s-corvid-agent-s-and-codex-s-1089-findings
  - 2026-11-19-covers-req-change-161-req-change-122-and-req-cmd-change-038-a5d044
  - 2026-11-19-correction-to-the-round-3-entry-recorded-at-985de940-it-says
  - 2026-11-19-round-4-codex-s-third-review-of-0d6ca1cd-ss-lead-s-rules-the
  - 2026-11-19-option-2-propose-don-t-approve-as-leif-approved-it-approve
  - 2026-11-19-updated-onto-main-2cc0897f-1088-1093-at-6e3d7e60-changelog-and
  - 2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees
closed: 2026-12-22
outcome: done
---
# When a MODIFIED delta is stale only because main edited the same requirement, change check merges base, main and the delta word by word; non-overlapping edits rebase the delta automatically, keep the approval and record the rebase; overlapping edits are refused as today (#1085, Leif's approval on the issue, relayed by hc t4c)

## Goal

When a MODIFIED delta is stale only because main edited the same requirement, change check merges base, main and the delta word by word; non-overlapping edits rebase the delta automatically, keep the approval and record the rebase; overlapping edits are refused as today (#1085, Leif's approval on the issue, relayed by hc t4c)

## Where it stands

- Change opened with deltas for change and cmd_change and its artifacts; tests/integration/rebase_stale_delta.rs fails on 99f61b2b: change check refuses the non-overlapping stale delta (the overlapping control passes, as it should)
- Rebased onto main 3bebe8b0 (CHANGELOG conflict resolved keeping both entries); change check --commit, verify lane on rust 1.89.0, audit --strict and trust verify passed
- Fixed the review findings, re-approved under Leif's relayed wording approval, check --commit 2ce4e060/5b2dfce4, lane, audit and trust passed

## Decisions and why

- Authorization: Leif approved spec-sync #1085 on 2026-11-18, written on the issue as 'Leif's decision (2026-11-18): approved.', relayed to this agent by hc t4c as his scope approval; limits: no release, tag or publish, no merge without his relayed yes
- Stacked on the #1084 branch (PR #1086) so this change's own check writes history fragments; it is rebased onto main once #1086 merges
- 0xLeif decided "Scope approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval": "Leif's decision (2026-11-18): approved." (Written on spec-sync issue #1085 on 2026-11-18; relayed to this agent by hc t4c on 2026-11-18 as his scope approval of the issue); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval as 0xLeif
- 0xLeif decided "Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161, REQ-cmd-change-038 wording)": "Approve" (Leif in his planning session hc t4c, 2026-11-18, on the REQ-change-161 and REQ-cmd-change-038 wording in ss-lead's gates/1088-1089-wording.md; relayed through ss-lead hc t58); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval as 0xLeif
- 0xLeif decided "Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161 and REQ-cmd-change-038, round 3)": "Approve" (Claude Code chat with his planning session hc t4c, 2026-11-19 about 05:18Z, on ss-lead's frozen gates/1088-1089-wording-round3.md; relayed through ss-lead t58); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval as 0xLeif
- 0xLeif decided "Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161, round 4)": "Approve" (Claude Code chat with his planning session hc t4c, 2026-11-19 about 14:08Z, on ss-lead's frozen gates/1089-wording-round4.md; relayed through ss-lead t58); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval as 0xLeif
- 0xLeif decided "Send-back of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval, run by the builder on Leif's word": "yes to both" (Claude Code chat with his planning session hc t4c, 2026-11-19 about 15:02Z, answering whether the builder may run #1089's send-back on his word (for option 2, approved as 'approve 1089' at about 14:59Z on ss-lead/gates/1089-option2-definition.md); relayed through ss-lead t58); recorded by claude-code-t4t; a relayed claim, not authenticated
- Leif's relayed 'yes to both' (15:02Z) authorised the builder to run #1089's send-back; the send-back ran at the builder's hand before this gate was recorded, because the first gate attempt defaulted to driving review and was refused; the word is recorded here afterwards, unchanged
- 0xLeif decided "Approve the option-2 definition of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval": "approve 1089" (Claude Code chat with his planning session hc t4c, 2026-11-19 about 14:59Z, on the frozen ss-lead/gates/1089-option2-definition.md (REQ-change-161 replaced whole, REQ-cmd-change-038 dropped, REQ-change-122's second sentence and fourth criterion); relayed through ss-lead t58); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval as 0xLeif
- Finished without walking the remaining stages: native change rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval was archived with its terminal evidence before this session reached them

## What was verified

- Covers REQ-change-161, REQ-change-122 and REQ-cmd-change-038 (the last not linked: chough 0.6.0 looks up specs/cmd-change). Red first on 99f61b2b: tests/integration/rebase_stale_delta.rs's discriminator failed (change check refused the non-overlapping stale delta); the overlapping control passed. Now fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null (fmt, clippy -D warnings, 3084 unit and 630 integration tests, release build, strict specs 62/62, CI script tests): 3 integration and 7 unit tests cover the rebase, status text and JSON, a tampered record, re-approval and acceptance after a rebase, and the refusing controls (overlap, spec section, workflow v1, no history, CI). change audit --strict and fledge trust verify passed. ^2026-11-19-covers-req-change-161-req-change-122-and-req-cmd-change-038
- After fable-lead's, corvid-agent's and Codex's #1089 findings: main's block must be text the default branch held more recently than the approval-time base; rebases are staged and written only when no stale item is left; the merge anchors only on words unique in all three texts; status lists only rebases that recompute; rebases are keyed by approval index, time and digest; the stale refusal names git show origin/main:<file>. New tests (branch-side edit before the first check, after materialization and in a merge resolution; no origin; origin moved back; an older main text; the mixed two-item refusal byte-identical; repeated words; same-second re-approval; status of a non-recomputing record; an end-to-end branch-edit refusal) fail on 2c06cef4 and pass. fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3091 unit and 631 integration tests, strict specs 62/62. Re-approved under Leif's relayed 'Approve' of the new REQ-change-161 and REQ-cmd-change-038 wording; change audit --strict and fledge trust verify passed. ^2026-11-19-after-fable-lead-s-corvid-agent-s-and-codex-s-1089-findings
- Covers REQ-change-161, REQ-change-122 and REQ-cmd-change-038 (the last not linked: chough 0.6.0 looks up specs/cmd-change). After the tester's regression on 0d31218a, Codex's second #1089 review and ss-lead's F1/F2, order and #654 reviews: main's block is read at HEAD's merge-base with the default branch on its first-parent line; a rebase happens when the working tree holds main's block, the delta's body or their merge; a merge-base block equal to the delta's body is the change's own text; records name main's commit and readers check it; an applied requirement main edited that cannot be rebased is refused; text status names a refused record; a word one side deleted is never put back; 256 KiB and 64-record bounds; the hint names a module with a stale requirement. The #654 squash-merge test fails without its fix; F1, F2, (c), (d), (e) tests fail on the old code. Re-approved under Leif's relayed 'Approve' (round 3). fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3100 unit and 633 integration tests, strict specs 62/62; change audit --strict, fledge trust verify and pre-push passed. ^2026-11-19-covers-req-change-161-req-change-122-and-req-cmd-change-038-a5d044
- Correction to the round-3 entry recorded at 985de940: it says the (c), (d) and (e) tests fail on the old code. They were not run on 0d31218a, and they cannot compile there because they use main_commit and MAX_DELTA_REBASES. Their failing inputs are Codex's own reproductions on 0d31218a. Red-first was run for F1 and F2 (both fail on the code before them) and for the #654 squash-merge test (fails without its fix). The tester's regression is red by the tester's run on 0d31218a. ^2026-11-19-correction-to-the-round-3-entry-recorded-at-985de940-it-says
- Round 4 (Codex's third review of 0d6ca1cd, ss-lead's rules, the tester's measurements): moves refuse by one rule (a word both sides removed from one stretch the same way that one side alone adds elsewhere), which refuses Codex's two-sided move and a move against a deletion while a one-sided move and the tester's 'the' and punctuation cases merge; R1 was measured on the seven stale triples rebuilt from Chough's history and dropped (it refused #360 REQ-cli-012); with this rule 6 of 7 rebase and #336 is an overlap. With a default branch, an applied item whose main text Git cannot read is refused naming why; with none, and in CI, it reads as unedited. The unreadable-object, 256 KiB and 65th-record refusals name their cause and way on. Every new test fails on 0d6ca1cd. Re-approved under Leif's relayed 'Approve' of the round-4 wording. fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3103 unit and 634 integration tests, strict specs 62/62, 100% file and LOC coverage; change audit --strict and fledge trust verify passed. ^2026-11-19-round-4-codex-s-third-review-of-0d6ca1cd-ss-lead-s-rules-the
- Option 2 (propose, don't approve), as Leif approved it ('approve 1089', 14:59Z). Red first: fe86dd9e's reworked tests failed 10 of 24 on the record-based code; the fix is 1141ea78. Now 24 unit tests and 6 integration tests pass: the proposal is written into the delta and refused, naming the requirement and 'specsync change approve <id>'; the canonical file and approvals.json stay byte for byte; status shows the delta as changed after approval; after approval the check applies it; each working-tree text (main's, the change's, the merge) gets the same proposal; a second main edit is proposed again; overlap, main's deletion, a heading main edited, other working-tree text, the 4,000-word limit and an unreadable main text each refuse naming the cause and the way on; one item that cannot be proposed holds back all; no proposal in CI, with no default branch, or over the change's own text (#654). Real cases (rule 3): the tester's three English cases and Chough's seven real stale triples give 9 proposals and the #336 overlap refusal; after approval the applied text is byte-identical to round 4's rebase (88867715) in all 10. Chough's open PRs #311 and #310: the same check and strict-audit results under released 6.3.0 and this build (no new refusal). Chough main 4c764c09, starling main db97480 and spec-sync main ee76ef1b audit --strict clean under both. fledge lanes run verify passed at fbe085f3 (3101 unit, 633 integration, 62/62 specs, 100% coverage); change audit --strict exit 0, pre-push and fledge trust verify passed. ^2026-11-19-option-2-propose-don-t-approve-as-leif-approved-it-approve
- Updated onto main 2cc0897f (#1088, #1093) at 6e3d7e60: CHANGELOG and change.3md conflicts kept both sides; the lesson moved to plane z=57 and the invariant to 63 (ss-lead's numbering: #1081 keeps 62 and z=55, #1100 takes z=56). Main did not touch specs/change/requirements.md, so the approved bases still hold. change check --commit re-verified (f2b0a1f4, 514a61c0). fledge lanes run verify passed at 514a61c0 (3118 unit, 635 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. Released 6.3.0 refuses all ten triples as stale (checked for the PR table). ^2026-11-19-updated-onto-main-2cc0897f-1088-1093-at-6e3d7e60-changelog-and
- History rewritten onto the corrected main (M2' 7d8370f4); trees unchanged. change check --commit re-recorded verification on the new history (ebfdfecc, 1f34c955). fledge lanes run verify passed at 1f34c955 through one-lane (3118 unit, 635 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. The option-2 measurements from the earlier evidence stand (code unchanged). ^2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees

## Bugs

None.

## Open threads

## Timeline

- 2026-11-19T01:32:05Z · start · intent → intent · When a MODIFIED delta is stale only because main edited the same requirement, change check merges base, main and the delta word by word; non-overlapping edits rebase the delta automatically, keep the approval and record the rebase; overlapping edits are refused as today (#1085, Leif's approval on the issue, relayed by hc t4c) ^t-eec275
  - revision: 99f61b2b5667d60c3b0705902486f910c8e067c5
  - by: claude-code (hc t4t)
- 2026-11-19T01:32:14Z · advance · intent → design ·  ^t-67690d
  - revision: 99f61b2b5667d60c3b0705902486f910c8e067c5
  - by: claude-code (hc t4t)
- 2026-11-19T01:32:14Z · skip · design → plan · Record and CLI behaviour only: no visuals or interactions ^t-62eba3
  - revision: 99f61b2b5667d60c3b0705902486f910c8e067c5
  - by: claude-code (hc t4t)
- 2026-11-19T01:37:19Z · gate-opened · plan → plan · Scope approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval ^t-08ef0a
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 99f61b2b5667d60c3b0705902486f910c8e067c5
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-19T01:37:19Z · gate-closed · plan → plan · Scope approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval ^t-54901c
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 99f61b2b5667d60c3b0705902486f910c8e067c5
  - relayed_by:
    - decided_by: 0xLeif
    - words: Leif's decision (2026-11-18): approved.
    - where: Written on spec-sync issue #1085 on 2026-11-18; relayed to this agent by hc t4c on 2026-11-18 as his scope approval of the issue
    - recorded_by: claude-code-t4t
    - native: specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-19T01:37:27Z · advance · plan → build · native:approved ^t-50966e
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:approved
  - revision: 32cc5e0295db17d38f6164b683214e7a719e8bbd
  - by: claude-code (hc t4t)
- 2026-11-19T02:47:30Z · advance · build → test · native:verifying ^t-2e1836
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 101edcf006e0b8f366a031bf22d89452d6c89daa
  - by: claude-code (hc t4t)
- 2026-11-19T02:47:44Z · advance · test → accept · native:verifying ^t-31acae
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 101edcf006e0b8f366a031bf22d89452d6c89daa
  - by: claude-code (hc t4t)
- 2026-11-19T02:47:44Z · gate-opened · accept → accept · Leif's review of #1085 ^t-f3d76a
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 101edcf006e0b8f366a031bf22d89452d6c89daa
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-19T04:01:01Z · gate-closed · accept → accept · Leif's review of #1085 ^t-e10ae2
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 2c06cef49e88a660bdf145cabde79c705772e07d
  - by: claude-code (hc t4t)
- 2026-11-19T04:01:04Z · back · accept → plan · REQ-change-161 and REQ-cmd-change-038 wording changed for fable-lead's, corvid-agent's and Codex's #1089 findings; Leif approved the new wording ^t-589ce9
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 2c06cef49e88a660bdf145cabde79c705772e07d
  - refresh: plan: native definition; scope or contract changes need native reapproval, build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 1 observation(s) to re-check with `chough status`, native: the definition is verifying; changing intent, contract, acceptance criteria or scope needs native reapproval. Follow `specsync change status rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval`; Chough does not change native state.
  - by: claude-code (hc t4t)
- 2026-11-19T04:01:04Z · gate-opened · plan → plan · Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161, REQ-cmd-change-038 wording) ^t-b767c6
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 2c06cef49e88a660bdf145cabde79c705772e07d
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-19T04:01:54Z · gate-closed · plan → plan · Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161, REQ-cmd-change-038 wording) ^t-6827c7
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 2c06cef49e88a660bdf145cabde79c705772e07d
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve
    - where: Leif in his planning session hc t4c, 2026-11-18, on the REQ-change-161 and REQ-cmd-change-038 wording in ss-lead's gates/1088-1089-wording.md; relayed through ss-lead hc t58
    - recorded_by: claude-code-t4t
    - native: specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-19T04:02:20Z · advance · plan → build · native:verifying ^t-6be65d
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 2c06cef49e88a660bdf145cabde79c705772e07d
  - by: claude-code (hc t4t)
- 2026-11-19T04:03:31Z · advance · build → test · native:verifying ^t-117ac1
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 5b2dfce4e6edb1404a303d3e9167ee759c806382
  - by: claude-code (hc t4t)
- 2026-11-19T04:03:51Z · advance · test → accept · native:verifying ^t-3c54c4
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 5b2dfce4e6edb1404a303d3e9167ee759c806382
  - by: claude-code (hc t4t)
- 2026-11-19T04:03:51Z · gate-opened · accept → accept · Leif's review of #1085 (PR #1089) ^t-e08a9a
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 5b2dfce4e6edb1404a303d3e9167ee759c806382
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-19T05:24:23Z · gate-closed · accept → accept · Leif's review of #1085 (PR #1089) ^t-6f26b5
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d31218a63ec66cb30293a3f75c641eb873717a5
  - by: claude-code (hc t4t)
- 2026-11-19T05:24:36Z · back · accept → plan · REQ-change-161 and REQ-cmd-change-038 reworded for Codex's second #1089 review, the tester's regression on 0d31218a and ss-lead's reviews (main's block read at HEAD's merge-base with the default branch; status names a refused record); Leif approved the new wording ^t-97bdab
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d31218a63ec66cb30293a3f75c641eb873717a5
  - refresh: plan: native definition; scope or contract changes need native reapproval, build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 2 observation(s) to re-check with `chough status`, native: the definition is verifying; changing intent, contract, acceptance criteria or scope needs native reapproval. Follow `specsync change status rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval`; Chough does not change native state.
  - by: claude-code (hc t4t)
- 2026-11-19T05:24:36Z · gate-opened · plan → plan · Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161 and REQ-cmd-change-038, round 3) ^t-5d7e92
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d31218a63ec66cb30293a3f75c641eb873717a5
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-19T05:24:36Z · gate-closed · plan → plan · Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161 and REQ-cmd-change-038, round 3) ^t-14f36e
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d31218a63ec66cb30293a3f75c641eb873717a5
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve
    - where: Claude Code chat with his planning session hc t4c, 2026-11-19 about 05:18Z, on ss-lead's frozen gates/1088-1089-wording-round3.md; relayed through ss-lead t58
    - recorded_by: claude-code-t4t
    - native: specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-19T05:56:04Z · direct-native-write · plan → plan · rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-a40edc
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 985de94004f440d5bbfe5d40f3d24e8d3c2b5abe
  - direct_write:
    - change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-19T05:56:04Z · advance · plan → build · native:verifying ^t-082d62
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 985de94004f440d5bbfe5d40f3d24e8d3c2b5abe
  - by: claude-code (hc t4t)
- 2026-11-19T05:56:08Z · advance · build → test · native:verifying ^t-462058
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 985de94004f440d5bbfe5d40f3d24e8d3c2b5abe
  - by: claude-code (hc t4t)
- 2026-11-19T05:56:12Z · advance · test → accept · native:verifying ^t-a695de
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: 985de94004f440d5bbfe5d40f3d24e8d3c2b5abe
  - by: claude-code (hc t4t)
- 2026-11-19T05:56:27Z · gate-opened · accept → accept · Leif's review of #1085 (PR #1089) ^t-6d1230
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 985de94004f440d5bbfe5d40f3d24e8d3c2b5abe
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-19T14:09:46Z · gate-closed · accept → accept · Leif's review of #1085 (PR #1089) ^t-38b113
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d6ca1cd6ae3fff1e556db217e80bc2a42428314
  - by: claude-code (hc t4t)
- 2026-11-19T14:09:49Z · back · accept → plan · REQ-change-161's refusal passage, overlap criterion and two added criteria changed for Codex's third #1089 review, ss-lead's move rule (R2; R1 measured and dropped on #360) and the read-failure narrowing; Leif approved the round-4 wording ^t-cf0f2d
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d6ca1cd6ae3fff1e556db217e80bc2a42428314
  - refresh: plan: native definition; scope or contract changes need native reapproval, build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 4 observation(s) to re-check with `chough status`, native: the definition is verifying; changing intent, contract, acceptance criteria or scope needs native reapproval. Follow `specsync change status rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval`; Chough does not change native state.
  - by: claude-code (hc t4t)
- 2026-11-19T14:09:49Z · gate-opened · plan → plan · Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161, round 4) ^t-c1ec2c
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d6ca1cd6ae3fff1e556db217e80bc2a42428314
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-19T14:09:49Z · gate-closed · plan → plan · Re-approval of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval (REQ-change-161, round 4) ^t-ac9f2f
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 0d6ca1cd6ae3fff1e556db217e80bc2a42428314
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve
    - where: Claude Code chat with his planning session hc t4c, 2026-11-19 about 14:08Z, on ss-lead's frozen gates/1089-wording-round4.md; relayed through ss-lead t58
    - recorded_by: claude-code-t4t
    - native: specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-19T14:22:25Z · direct-native-write · plan → plan · rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-99bd25
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: d76519f5cb871c8a9d89b7c7167f214c1f6e5c14
  - direct_write:
    - change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-19T14:22:25Z · advance · plan → build · native:verifying ^t-6e57c1
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: d76519f5cb871c8a9d89b7c7167f214c1f6e5c14
  - by: claude-code (hc t4t)
- 2026-11-19T14:22:26Z · advance · build → test · native:verifying ^t-639489
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: d76519f5cb871c8a9d89b7c7167f214c1f6e5c14
  - by: claude-code (hc t4t)
- 2026-11-19T14:22:27Z · advance · test → accept · native:verifying ^t-89cd1b
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: d76519f5cb871c8a9d89b7c7167f214c1f6e5c14
  - by: claude-code (hc t4t)
- 2026-11-19T14:22:27Z · gate-opened · accept → accept · Leif's review of #1085 (PR #1089) ^t-17deff
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: d76519f5cb871c8a9d89b7c7167f214c1f6e5c14
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:05Z · gate-closed · accept → accept · Leif's review of #1085 (PR #1089) ^t-c90e9e
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:05Z · gate-opened · accept → accept · Send-back of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval, run by the builder on Leif's word ^t-20e465
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:26Z · gate-closed · accept → accept · Send-back of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval, run by the builder on Leif's word ^t-e19d43
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:26Z · gate-opened · accept → accept · Send-back of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval, run by the builder on Leif's word ^t-7c5dc1
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - holds: accept
  - drives: none
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:26Z · direct-native-write · accept → accept · rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-887316
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - direct_write:
    - change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:26Z · gate-closed · accept → accept · Send-back of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval, run by the builder on Leif's word ^t-86c44e
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - relayed_by:
    - decided_by: 0xLeif
    - words: yes to both
    - where: Claude Code chat with his planning session hc t4c, 2026-11-19 about 15:02Z, answering whether the builder may run #1089's send-back on his word (for option 2, approved as 'approve 1089' at about 14:59Z on ss-lead/gates/1089-option2-definition.md); relayed through ss-lead t58
    - recorded_by: claude-code-t4t
  - by: claude-code (hc t4t)
- 2026-11-19T15:11:28Z · back · accept → plan · The send-back returned the change to draft for option 2; REQ-change-161 takes the text Leif approved at 14:59Z, REQ-cmd-change-038 is dropped, REQ-change-122's second sentence changes ^t-ee7784
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - refresh: plan: native definition; scope or contract changes need native reapproval, build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 5 observation(s) to re-check with `chough status`
  - by: claude-code (hc t4t)
- 2026-11-19T15:13:53Z · gate-opened · plan → plan · Approve the option-2 definition of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval ^t-22380f
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-19T15:13:56Z · direct-native-write · plan → plan · rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval's lifecycle records changed outside Chough: state.json changed; state stays draft ^t-ca5069
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - direct_write:
    - change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - files:
      - state.json: changed
    - before_state: draft
    - after_state: draft
  - by: claude-code (hc t4t)
- 2026-11-19T15:13:56Z · gate-closed · plan → plan · Approve the option-2 definition of rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval ^t-11cc87
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - relayed_by:
    - decided_by: 0xLeif
    - words: approve 1089
    - where: Claude Code chat with his planning session hc t4c, 2026-11-19 about 14:59Z, on the frozen ss-lead/gates/1089-option2-definition.md (REQ-change-161 replaced whole, REQ-cmd-change-038 dropped, REQ-change-122's second sentence and fourth criterion); relayed through ss-lead t58
    - recorded_by: claude-code-t4t
    - native: specsync change approve rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-19T15:14:07Z · advance · plan → build · native:approved ^t-6fec9f
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:approved
  - revision: a5dd8d0255d51d38b48b40a898bc1217a491ad68
  - by: claude-code (hc t4t)
- 2026-11-19T15:37:11Z · direct-native-write · build → build · rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state approved → verifying ^t-dcd86f
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: fbe085f31a2051fb0f289503c7f605c2d712daaa
  - direct_write:
    - change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: approved
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-19T15:37:11Z · advance · build → test · native:verifying ^t-d633c8
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: fbe085f31a2051fb0f289503c7f605c2d712daaa
  - by: claude-code (hc t4t)
- 2026-11-19T15:37:13Z · advance · test → accept · native:verifying ^t-889e8e
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - gate: native:verifying
  - revision: fbe085f31a2051fb0f289503c7f605c2d712daaa
  - by: claude-code (hc t4t)
- 2026-11-19T15:37:16Z · gate-opened · accept → accept · Leif's review of #1085 (PR #1089), option 2 ^t-7cdb86
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: fbe085f31a2051fb0f289503c7f605c2d712daaa
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-12-22T20:51:51Z · gate-closed · accept → accept · Leif's review of #1085 (PR #1089), option 2 (withdrawn) ^t-fa544e
  - native_change: rebase-a-stale-modified-requirement-delta-automatically-when-main-s-edit-does-not-overlap-it-keeping-the-approval
  - revision: 4f5c4db32cca3717581761e5abaa2c291b396d6b
  - withdrawn: The change shipped, its SpecSync change is archived and its issue is closed. These gates were left open by mistake; closing them records no new approval.
  - by: claude-code (hc t2hr)

Closed 2026-12-22: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-19-covers-req-change-161-req-change-122-and-req-cmd-change-038
    claim: "Covers REQ-change-161, REQ-change-122 and REQ-cmd-change-038 (the last not linked: chough 0.6.0 looks up specs/cmd-change). Red first on 99f61b2b: tests/integration/rebase_stale_delta.rs's discriminator failed (change check refused the non-overlapping stale delta); the overlapping control passed. Now fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null (fmt, clippy -D warnings, 3084 unit and 630 integration tests, release build, strict specs 62/62, CI script tests): 3 integration and 7 unit tests cover the rebase, status text and JSON, a tampered record, re-approval and acceptance after a rebase, and the refusing controls (overlap, spec section, workflow v1, no history, CI). change audit --strict and fledge trust verify passed."
    result: passed
    revision: 101edcf006e0b8f366a031bf22d89452d6c89daa
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at 101edcf0 (rebased on main 3bebe8b0)
    content: 5ef2f7c8e080e5ca39ad61be55ae099357ed236900fad4f1b039fec5fd5b90fa
    criteria: CHANGE-6.a, CHANGE-6.c
    requirements: REQ-change-161, REQ-change-122
    observed: 2026-11-19T02:47:30Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-after-fable-lead-s-corvid-agent-s-and-codex-s-1089-findings
    claim: "After fable-lead's, corvid-agent's and Codex's #1089 findings: main's block must be text the default branch held more recently than the approval-time base; rebases are staged and written only when no stale item is left; the merge anchors only on words unique in all three texts; status lists only rebases that recompute; rebases are keyed by approval index, time and digest; the stale refusal names git show origin/main:<file>. New tests (branch-side edit before the first check, after materialization and in a merge resolution; no origin; origin moved back; an older main text; the mixed two-item refusal byte-identical; repeated words; same-second re-approval; status of a non-recomputing record; an end-to-end branch-edit refusal) fail on 2c06cef4 and pass. fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3091 unit and 631 integration tests, strict specs 62/62. Re-approved under Leif's relayed 'Approve' of the new REQ-change-161 and REQ-cmd-change-038 wording; change audit --strict and fledge trust verify passed."
    result: passed
    revision: 5b2dfce4e6edb1404a303d3e9167ee759c806382
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at 5b2dfce4
    content: 199810bc90ac24c1dd0e6bbc01b71dc8f325f4ac41666aaad95699b248ada632
    criteria: CHANGE-6.a
    requirements: REQ-change-161
    observed: 2026-11-19T04:03:31Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-covers-req-change-161-req-change-122-and-req-cmd-change-038-a5d044
    claim: "Covers REQ-change-161, REQ-change-122 and REQ-cmd-change-038 (the last not linked: chough 0.6.0 looks up specs/cmd-change). After the tester's regression on 0d31218a, Codex's second #1089 review and ss-lead's F1/F2, order and #654 reviews: main's block is read at HEAD's merge-base with the default branch on its first-parent line; a rebase happens when the working tree holds main's block, the delta's body or their merge; a merge-base block equal to the delta's body is the change's own text; records name main's commit and readers check it; an applied requirement main edited that cannot be rebased is refused; text status names a refused record; a word one side deleted is never put back; 256 KiB and 64-record bounds; the hint names a module with a stale requirement. The #654 squash-merge test fails without its fix; F1, F2, (c), (d), (e) tests fail on the old code. Re-approved under Leif's relayed 'Approve' (round 3). fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3100 unit and 633 integration tests, strict specs 62/62; change audit --strict, fledge trust verify and pre-push passed."
    result: passed
    revision: 985de94004f440d5bbfe5d40f3d24e8d3c2b5abe
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at 985de940
    content: 34671f2b2e667b79f12921b2e20a45a6f46aa96526e9487bd79b46e7473e593d
    criteria: CHANGE-6.a, CHANGE-6.c
    requirements: REQ-change-161, REQ-change-122
    observed: 2026-11-19T05:56:26Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-correction-to-the-round-3-entry-recorded-at-985de940-it-says
    claim: "Correction to the round-3 entry recorded at 985de940: it says the (c), (d) and (e) tests fail on the old code. They were not run on 0d31218a, and they cannot compile there because they use main_commit and MAX_DELTA_REBASES. Their failing inputs are Codex's own reproductions on 0d31218a. Red-first was run for F1 and F2 (both fail on the code before them) and for the #654 squash-merge test (fails without its fix). The tester's regression is red by the tester's run on 0d31218a."
    result: not-run
    revision: 44f37fb911805e7951b937ef9c74c8952ebf40dd
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at 44f37fb9
    content: 34671f2b2e667b79f12921b2e20a45a6f46aa96526e9487bd79b46e7473e593d
    criteria: CHANGE-6.a
    requirements: REQ-change-161
    observed: 2026-11-19T06:04:40Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-round-4-codex-s-third-review-of-0d6ca1cd-ss-lead-s-rules-the
    claim: "Round 4 (Codex's third review of 0d6ca1cd, ss-lead's rules, the tester's measurements): moves refuse by one rule (a word both sides removed from one stretch the same way that one side alone adds elsewhere), which refuses Codex's two-sided move and a move against a deletion while a one-sided move and the tester's 'the' and punctuation cases merge; R1 was measured on the seven stale triples rebuilt from Chough's history and dropped (it refused #360 REQ-cli-012); with this rule 6 of 7 rebase and #336 is an overlap. With a default branch, an applied item whose main text Git cannot read is refused naming why; with none, and in CI, it reads as unedited. The unreadable-object, 256 KiB and 65th-record refusals name their cause and way on. Every new test fails on 0d6ca1cd. Re-approved under Leif's relayed 'Approve' of the round-4 wording. fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3103 unit and 634 integration tests, strict specs 62/62, 100% file and LOC coverage; change audit --strict and fledge trust verify passed."
    result: passed
    revision: d76519f5cb871c8a9d89b7c7167f214c1f6e5c14
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at d76519f5
    content: 4b744a13c5bbe461c69ae543b7cb1dccac3c2ce753a47082ebdd5d5945c338cf
    criteria: CHANGE-6.a, CHANGE-6.c
    requirements: REQ-change-161, REQ-change-122
    observed: 2026-11-19T14:22:23Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-option-2-propose-don-t-approve-as-leif-approved-it-approve
    claim: "Option 2 (propose, don't approve), as Leif approved it ('approve 1089', 14:59Z). Red first: fe86dd9e's reworked tests failed 10 of 24 on the record-based code; the fix is 1141ea78. Now 24 unit tests and 6 integration tests pass: the proposal is written into the delta and refused, naming the requirement and 'specsync change approve <id>'; the canonical file and approvals.json stay byte for byte; status shows the delta as changed after approval; after approval the check applies it; each working-tree text (main's, the change's, the merge) gets the same proposal; a second main edit is proposed again; overlap, main's deletion, a heading main edited, other working-tree text, the 4,000-word limit and an unreadable main text each refuse naming the cause and the way on; one item that cannot be proposed holds back all; no proposal in CI, with no default branch, or over the change's own text (#654). Real cases (rule 3): the tester's three English cases and Chough's seven real stale triples give 9 proposals and the #336 overlap refusal; after approval the applied text is byte-identical to round 4's rebase (88867715) in all 10. Chough's open PRs #311 and #310: the same check and strict-audit results under released 6.3.0 and this build (no new refusal). Chough main 4c764c09, starling main db97480 and spec-sync main ee76ef1b audit --strict clean under both. fledge lanes run verify passed at fbe085f3 (3101 unit, 633 integration, 62/62 specs, 100% coverage); change audit --strict exit 0, pre-push and fledge trust verify passed."
    result: passed
    revision: fbe085f31a2051fb0f289503c7f605c2d712daaa
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at fbe085f3
    content: c9709671caa061169fc30d26d43c00bbb956e0d1d105d63093f30ff7e285a7ce
    criteria: CHANGE-6.a, CHANGE-6.c
    requirements: REQ-change-161, REQ-change-122
    observed: 2026-11-19T15:37:08Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-updated-onto-main-2cc0897f-1088-1093-at-6e3d7e60-changelog-and
    claim: "Updated onto main 2cc0897f (#1088, #1093) at 6e3d7e60: CHANGELOG and change.3md conflicts kept both sides; the lesson moved to plane z=57 and the invariant to 63 (ss-lead's numbering: #1081 keeps 62 and z=55, #1100 takes z=56). Main did not touch specs/change/requirements.md, so the approved bases still hold. change check --commit re-verified (f2b0a1f4, 514a61c0). fledge lanes run verify passed at 514a61c0 (3118 unit, 635 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. Released 6.3.0 refuses all ten triples as stale (checked for the PR table)."
    result: passed
    revision: 514a61c081f5022204396b63186bf25ab8222d14
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at 514a61c0
    content: a34c19095bf1a902a09c17879d6c94c868cd32621151d3b382b41f8592e08b6c
    criteria: CHANGE-6.a, CHANGE-6.c
    requirements: REQ-change-161, REQ-change-122
    observed: 2026-11-19T15:57:00Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees
    claim: History rewritten onto the corrected main (M2' 7d8370f4); trees unchanged. change check --commit re-recorded verification on the new history (ebfdfecc, 1f34c955). fledge lanes run verify passed at 1f34c955 through one-lane (3118 unit, 635 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. The option-2 measurements from the earlier evidence stand (code unchanged).
    result: passed
    revision: 1f34c9553da484fa63afd0591d8e6e2a821e28ed
    environment: local macOS 26, rust 1.89.0, branch 1085-rebase-stale-modified-delta at 1f34c955
    content: a34c19095bf1a902a09c17879d6c94c868cd32621151d3b382b41f8592e08b6c
    criteria: CHANGE-6.a, CHANGE-6.c
    requirements: REQ-change-161, REQ-change-122
    observed: 2026-11-19T20:28:55Z
    actor: claude-code (hc t4t)
```
