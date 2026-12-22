---
kind: session
id: 2026-11-19-1081-vanished-requirements
aliases: [1081-vanished-requirements]
objective: check, verification and ship refuse a branch that lost canonical requirements no approved REMOVED delta names, naming every lost id (#1081, P1; Leif's 'Approve as written' of the definition, relayed by hc t4c through ss-lead t58)
modules: [change, cmd_change]
stage: accept
stage_status: archived
iteration: 1
native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
criteria: [CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c]
observations:
  - 2026-11-19-covers-req-change-169-and-req-cmd-change-042-the-latter-not
  - 2026-11-19-update-onto-main-2cc0897f-merge-5421ffb3-with-ss-lead-s-five
  - 2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees
  - 2026-11-20-update-onto-main-10d9bb3f-1100-by-merge-114166fe-six-conflicts
  - 2026-11-20-codex-round-1-on-1108-76b59636-seven-findings-three-p1-four-p2
  - 2026-11-20-corvid-agent-s-review-leif-s-a-and-codex-s-second-round-on
  - 2026-11-20-codex-s-third-round-on-1108-2-p1-3-p2-and-the-tester-s-excl2
  - 2026-11-20-codex-s-fourth-round-on-1108-3-p1-fixed-p2s-filed-as-1116-and
  - 2026-11-20-1108-update-onto-c14bdf69-lane-at-715c1068
  - 2026-11-20-1108-correction-the-update-was-onto-3d57fa13
closed: 2026-12-14
outcome: done
---
# check, verification and ship refuse a branch that lost canonical requirements no approved REMOVED delta names, naming every lost id (#1081, P1; Leif's 'Approve as written' of the definition, relayed by hc t4c through ss-lead t58)

## Goal

check, verification and ship refuse a branch that lost canonical requirements no approved REMOVED delta names, naming every lost id (#1081, P1; Leif's 'Approve as written' of the definition, relayed by hc t4c through ss-lead t58)

## Where it stands

## Decisions and why

- 0xLeif decided "Scope approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names": "Approve as written" (Claude Code chat with his planning session hc t4c, 2026-11-19 about 14:17Z, on ss-lead's frozen gates/1081-definition.md (CHANGE-17 and .a to .c marked as the agent's draft, REQ-change-169, REQ-cmd-change-042, five choices, no CI-side guard); relayed through ss-lead t58); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names as 0xLeif
- 0xLeif decided "Send-back of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names, run by the builder on Leif's word (origin/HEAD, option A)": "A" (a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 02:15Z, relayed through ss-lead t58; the question as t4c put it: "A (recommended): only trust origin/HEAD when it actually exists and isn't the branch you're on. Otherwise use origin/main, then origin/master. If none of those works, fall back to the change's starting commit, as your approved wording already says for 'no default branch'. This adds a few words to one approved sentence, through a send-back t4t runs. Side effect: if you work directly on main, the check compares from the change's starting commit instead of origin/main."); recorded by claude-code-t4t; a relayed claim, not authenticated
- 0xLeif decided "Re-approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names (REQ-change-169: origin/HEAD, origin/main or origin/master only when it resolves and is not HEAD's branch)": "A" (a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 02:15Z, relayed through ss-lead t58; the question as t4c put it: "A (recommended): only trust origin/HEAD when it actually exists and isn't the branch you're on. Otherwise use origin/main, then origin/master. If none of those works, fall back to the change's starting commit, as your approved wording already says for 'no default branch'. This adds a few words to one approved sentence, through a send-back t4t runs. Side effect: if you work directly on main, the check compares from the change's starting commit instead of origin/main." The two insertions are ss-lead's exact texts); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names as 0xLeif
- 0xLeif decided "Send-back of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names, run by the builder on Leif's word (only tracked files count, Codex round 4)": "continue with 95% confidence" (a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 04:09Z, answering t4c's five-item list, each item with a recommendation; relayed through ss-lead t58. t4c's reading: go ahead with the recommendations where t4c is at least 95% sure, which it is for this item. Item 1 as t4c put it: "(a) For the accident case: A (recommended): only files Git tracks count. A requirement that survives only in an untracked file is reported as lost, with the hint 'git add the file, then check again'. One word goes into the sentence ('in none of the tracked ones'), through a send-back t4t runs." and "(b) Where to stop: fix all three in this push. From the next round on, file any P1 that needs deliberate tampering, and fix only P1s an ordinary mistake can cause."); recorded by claude-code-t4t; a relayed claim, not authenticated
- 0xLeif decided "Re-approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names (REQ-change-169: only tracked files count)": "continue with 95% confidence" (a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 04:09Z, answering t4c's five-item list, each item with a recommendation; relayed through ss-lead t58. t4c's reading: go ahead with the recommendations where t4c is at least 95% sure, which it is for this item. Item 1 as t4c put it: "(a) For the accident case: A (recommended): only files Git tracks count. A requirement that survives only in an untracked file is reported as lost, with the hint 'git add the file, then check again'. One word goes into the sentence ('in none of the tracked ones'), through a send-back t4t runs." and "(b) Where to stop: fix all three in this push. From the next round on, file any P1 that needs deliberate tampering, and fix only P1s an ordinary mistake can cause." The replacement is ss-lead's exact text); recorded by claude-code-t4t; a relayed claim, not authenticated; ran specsync change approve check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names as 0xLeif
- 0xLeif decided "Leif's review of #1081": ""Pass (Recommended)" for the review at head ed258f58; and after the update onto 6.4.0, "Pass (Recommended)" to: 'SpecSync #1108 (#1081, the lost-requirements refusal), quick look. You passed its review this morning. Updating it onto the 6.4.0 main changed two of its own spots: (1) its file reads ... now go through 6.4.0's safe read and write helpers, with error handling unchanged; (2) one test accepts either of two outside-the-project messages ... Does your review still pass?'" (The review: a question dialog in his planning session (hc t4c), 2026-11-20 about 05:01Z, from ss-lead/gates/1081-review-request.md at head ed258f58. The quick look: a Claude Code question dialog in his planning session (hc t4c), 2026-11-20 about 21:17Z, from ss-builder/gates/1108-update-note.md at head b1618923. Relayed by hc t4c); recorded by claude-code-t59; a relayed claim, not authenticated; ran specsync change review check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names as 0xLeif with verdict pass

## What was verified

- Covers REQ-change-169 and REQ-cmd-change-042 (the latter not linked: chough 0.6.0 looks it up under specs/cmd-change). Red first: a_branch_that_lost_requirements_no_removed_delta_names_is_refused (the starling shape) failed on main 3bebe8b0, committed at 5a7b6d68 before the fix. Now 9 unit tests (starling truncation with refused attempt and audit; accounted removals: same change, another active change, an archived change; merged-in vs cherry-picked main removal; move vs renumber with the permanence hint; deleted file and legacy .req.md; base_commit fallback, skip note, unreadable merge-base) and an integration test (ship-status blocker, ship --dry-run, finalize, re-check) pass. Real repos: on CorvidLabs/starling at PR #43's last open commit 3b1dca0 (origin/main at b68d547), released 6.3.0's change check passes (exit 0) and this build refuses (exit 1) naming all 26 lost REQ-StarlingCore ids, the file and the way out; starling main db97480 and Chough main 9d260310 audit clean (exit 0) under both builds; spec-sync's own check on this branch passed. fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3085 unit and 628 integration tests (including the git-spawn ceiling test), strict specs 62/62, 100% file and LOC coverage; fledge trust verify passed. ^2026-11-19-covers-req-change-169-and-req-cmd-change-042-the-latter-not
- Update onto main 2cc0897f (merge 5421ffb3) with ss-lead's five review points and the tester's run (t4p passed b8018cc0). Red first: 4347e4aa's tests failed five, each for its point; the depth-1 clone with no origin ref already skipped with the note and is now pinned. Fix b2600d14: the walk and the changed-path list skip .git, .specsync and exclude_dirs (specs_dir '.' plus a change workspace and a vendored copy no longer mask a loss, and the artifact's own id is not read at the reference); an unreadable change accounts for no removal and the lost ids are still named; ids sort naturally; every Git read failure names repair or 'git fetch origin', and 'git fetch --unshallow origin' in a shallow clone missing the merge-base; ship-status exits 1 while the blocker holds (asserted directly, #654 on main). Real repos: starling PR #43's last open commit refused in 1.05 s naming all 26 ids in natural order (6.3.0 passes); Chough #311 and #310 and the mains of Chough 4c764c09, starling db97480 and spec-sync ee76ef1b give the same results as 6.3.0. Timing on spec-sync, the largest: change audit 4.9 s against 6.3.0's 5.0 s; a root-specs walk there would cover 1,901 directories outside .git and .specsync (find: 0.15 s). fledge lanes run verify passed at 967e6bdb (3107 unit, 630 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-19-update-onto-main-2cc0897f-merge-5421ffb3-with-ss-lead-s-five
- History rewritten onto the corrected main (M2' 7d8370f4); trees unchanged. It also folds in the two follow-ups made while commits were held: the tester's L2b shape pinned (cherry-pick -x, change created after it), and the merge named as the way out when the default branch removed a lost id too (failing first, then the fix). change check --commit re-recorded verification on the new history (65638bbe, 2d41147d). fledge lanes run verify passed at 2d41147d through one-lane (3108 unit, 630 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees
- Update onto main 10d9bb3f (#1100) by merge 114166fe. Six conflicts, each two additions at one place, resolved by keeping both sides whole in id order: hi/change.md (CHANGE-15, then CHANGE-17), change.3md (z=55, then z=56), REQ-change-163 then 169, REQ-cmd-change-040 then 042, tests/integration.rs, and INTENT.md's count (59). ss-lead's check_review_carry.py found the branch's 30 reviewed files word for word the same; the INTENT count line is the only difference. change check --commit re-recorded verification (706be086, 24cd747c). Real repos (rule 3) on the merged build: starling PR #43's last open commit 3b1dca0 is refused (exit 1, 0.4 s), naming all 26 lost REQ-StarlingCore ids in natural order (6.3.0 passes). change audit --strict gives the same exit codes and errors as 6.3.0 on spec-sync main 10d9bb3f, Chough main 4c764c09, Chough #311 (75b6bf6e) and #310 (af794540), starling c2863c8 and two other projects with open changes. fledge lanes run verify passed at 24cd747c through one-lane (3114 unit, 645 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-20-update-onto-main-10d9bb3f-1100-by-merge-114166fe-six-conflicts
- Codex round 1 on #1108 (76b59636): seven findings (three P1, four P2), all fixed within REQ-change-169's approved text, as ss-lead confirmed. Red first: b8e4d9cd's six new tests failed on 76b59636, each for its finding; the archived-removal test now builds a real archived record. Fix 3d3492ef: (1) a spec registered at the project root brings in the root's own requirements.md and <module>.req.md, not a walk of the tree (a stray file elsewhere is still not read); (2) a finalization retried after acceptance with its workspace active asks the loss question again, and the audit asks it of such an accepted change; (3) the configuration and registry at the reference are read through Git and join the scope; (4, 5) one mechanism gives removal authority: an active change past its draft, or a real archived record that resolves to its package with a valid definition approval; a retired change or a bare archived delta gives none; (6) every Git listing is -z (non-ASCII module path tested with core.quotePath on); (7) the working tree is read to any depth. change check --commit re-recorded verification (903c34af, fbeb3f99). Real repos (rule 3): change audit --strict gives the same exit codes and errors as 6.3.0 and as the build before on spec-sync main 10d9bb3f, Chough main 4c764c09, Chough #311 and #310, starling c2863c8 and two other projects; starling PR #43's last open commit is still refused with all 26 ids. Fixes 1 and 3 changed no real result: none registers a spec at the root, and none moved specs_dir or its registry since the merge-base. fledge lanes run verify passed at fbeb3f99 through one-lane (3120 unit, 645 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-20-codex-round-1-on-1108-76b59636-seven-findings-three-p1-four-p2
- corvid-agent's review, Leif's 'A' and Codex's second round on #1108, then main a28e3042 (6.4.0) merged in. (1) A dangling origin/HEAD names no default branch (red 652133e2, fix b607951c); an archive record not yet committed accounts for its removals. (2) Leif's 'A' (2026-11-20 about 02:15Z): REQ-change-169 sent back and re-approved with ss-lead's two insertions (904aa694); origin/HEAD, origin/main or origin/master counts only when it resolves and is not the branch HEAD is on, so work directly on main compares from the base commit (red b41aa3fb, fix ac08f7b1). (3) Codex round 2: a file canonical at the reference is judged by the reference's exclusions (red 14d5c323, fix 9293ee73); registry paths outside the project add nothing, a registered spec's companions are its own directory, the restore command is quoted, and the audit asks it of a draft (red b41aa3fb, fix ac08f7b1). (4) The spawn-ceiling test failed on b6869d9a (check 157 over 121): the lookup's symbolic-ref shape dropped memoized repository facts; fixed in fd34edfd (check 116, finalize 294). Merge 14c9928b: no conflicts; the CHANGELOG entry moved under [Unreleased]. Tests are set with git symbolic-ref, so they do not depend on the Git version. Real repos (rule 3): same results as 6.3.0 on spec-sync main a28e3042, Chough main and PRs #311 and #310, starling, NFTMix and a full clone of peck; starling PR #43 still refused with 26 ids; in a blobless partial clone of peck on main, 11 changes now report cannot tell (their base commits' requirement blobs are not local; #1077's shape). fledge lanes run verify passed at 7df83230 through one-lane (3130 unit, 645 integration, 62/62, 100%); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-20-corvid-agent-s-review-leif-s-a-and-codex-s-second-round-on
- Codex's third round on #1108 (2 P1, 3 P2) and the tester's excl2 at 4cdc28dd. Red first f6c3854c, fix 419a9449: a directory that leads outside the project, or is itself a link, is not read (P1); a REMOVED item counts only when its change's approval binds the delta by digest (P1), and through the binary the approval the refusal prints, run as printed, clears the refusal and the check passes (rule 3); a directory is left out of the presence scan only when both the working tree and the reference exclude it (P2 4638136052); the default branch's ids are read under its own configuration, so a newly excluded directory's loss names a restore that runs as printed, in both spellings of the exclusion (the tester's excl2). P2s 4638136059 and 4638136068 filed as #1112 and #1113. Real repos (rule 3): same results as the build before on all of them; starling PR #43 still refused with 26 ids. fledge lanes run verify passed at 0e4df637 through one-lane (3134 unit, 646 integration, 62/62, 100%); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-20-codex-s-third-round-on-1108-2-p1-3-p2-and-the-tester-s-excl2
- Codex's fourth round on #1108 (3 P1 fixed; P2s filed as #1116 and #1117) and the tester's outside specs directory, on Leif's 'continue with 95% confidence' (2026-11-20 about 04:09Z). REQ-change-169 sent back and re-approved with one replacement, 'in none of the tracked ones in the working tree' (e36fc35e). Red first 86add4bc (four tests, one through the binary), fix b8538c70: only files Git tracks hold a requirement, and a lost id kept only in an untracked file is named with a git add that, run as printed, lets the check pass; the reference's registry is judged by its paths, not today's tree; an archived record counts only when the reference holds no package for that change; a specs directory or registry path outside the project is never sent to Git, and a specs_dir outside the project is refused in specsync check's words naming the setting, and passes once fixed. Real repos (rule 3): same results as the build before on all of them; starling PR #43 still refused with 26 ids. fledge lanes run verify passed at 7f1593b2 through one-lane (3137 unit, 647 integration, 62/62, 100%); change audit --strict exit 0; pre-push and fledge trust verify passed. ^2026-11-20-codex-s-fourth-round-on-1108-3-p1-fixed-p2s-filed-as-1116-and
- Updated onto main c14bdf69 (6.4.0 and its post-publication change) by ss-builder (t59): five additive conflicts resolved (CHANGELOG, INTENT.md by hi index, requirements in number order, the change spec's file list and invariant 66 after main's 62-65, a mod line); read_bounded_change_text takes the root; the requirements, archived state.json and registry-copy reads and writes go through util's confined project helpers (46d06a45); the outside-specs_dir test accepts 6.4.0's configuration refusal (715c1068). fledge lanes run verify 10/10 in 15m47s through one-lane (unit 3191, integration 730, spec check 62/62, 171/171 files); change audit --strict passes. - 33a76fb6184f ^2026-11-20-1108-update-onto-c14bdf69-lane-at-715c1068
- Correction to 2026-11-20-1108-update-onto-c14bdf69-lane-at-715c1068: that update merged main 3d57fa13 (the 6.4.0 release commit), not c14bdf69, and its lane ran there. After the archive (77887bea), main c14bdf69 (#1136: release docs, the Action default) was merged at 10cc4e32 with one CHANGELOG [Unreleased] conflict, both entries kept. It changes none of #1108's own lines. change audit --strict passes with no active change; CI runs on 10cc4e32. - 554283c1d3d4 ^2026-11-20-1108-correction-the-update-was-onto-3d57fa13
- 2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees

## Bugs

None.

## Open threads

## Timeline

- 2026-11-19T14:23:36Z · start · intent → intent · check, verification and ship refuse a branch that lost canonical requirements no approved REMOVED delta names, naming every lost id (#1081, P1; Leif's 'Approve as written' of the definition, relayed by hc t4c through ss-lead t58) ^t-7d3cb6
  - revision: 3bebe8b03094b2079630801584b56f94a1e460c5
  - by: claude-code (hc t4t)
- 2026-11-19T14:23:42Z · advance · intent → design ·  ^t-7a0beb
  - revision: 3bebe8b03094b2079630801584b56f94a1e460c5
  - by: claude-code (hc t4t)
- 2026-11-19T14:25:51Z · skip · design → plan · Record and CLI behaviour only: no visuals or interactions ^t-08d095
  - revision: 3bebe8b03094b2079630801584b56f94a1e460c5
  - by: claude-code (hc t4t)
- 2026-11-19T14:27:20Z · gate-opened · plan → plan · Scope approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names ^t-2be65a
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 3bebe8b03094b2079630801584b56f94a1e460c5
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-19T14:27:20Z · gate-closed · plan → plan · Scope approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names ^t-e7e7c5
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 3bebe8b03094b2079630801584b56f94a1e460c5
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve as written
    - where: Claude Code chat with his planning session hc t4c, 2026-11-19 about 14:17Z, on ss-lead's frozen gates/1081-definition.md (CHANGE-17 and .a to .c marked as the agent's draft, REQ-change-169, REQ-cmd-change-042, five choices, no CI-side guard); relayed through ss-lead t58
    - recorded_by: claude-code-t4t
    - native: specsync change approve check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-19T15:09:43Z · direct-native-write · plan → plan · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, verification.json added, verification-attempts.json added; state approved → verifying ^t-6017c5
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: d8612448bca01f14e9fb6f4c9b58b0aad8428de7
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - verification.json: added
      - verification-attempts.json: added
    - before_state: approved
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-19T15:09:43Z · advance · plan → build · native:verifying ^t-e79c5f
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: d8612448bca01f14e9fb6f4c9b58b0aad8428de7
  - by: claude-code (hc t4t)
- 2026-11-19T15:09:47Z · advance · build → test · native:verifying ^t-f87d4c
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: d8612448bca01f14e9fb6f4c9b58b0aad8428de7
  - by: claude-code (hc t4t)
- 2026-11-19T15:09:52Z · advance · test → accept · native:verifying ^t-aba92d
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: d8612448bca01f14e9fb6f4c9b58b0aad8428de7
  - by: claude-code (hc t4t)
- 2026-11-19T15:09:52Z · gate-opened · accept → accept · Leif's review of #1081 ^t-db1014
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: d8612448bca01f14e9fb6f4c9b58b0aad8428de7
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:19Z · gate-closed · accept → accept · Leif's review of #1081 ^t-1e18cb
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:19Z · gate-opened · accept → accept · Send-back of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names, run by the builder on Leif's word (origin/HEAD, option A) ^t-5cba7a
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - holds: accept
  - drives: none
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:31Z · direct-native-write · accept → accept · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-34a6ec
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:31Z · gate-closed · accept → accept · Send-back of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names, run by the builder on Leif's word (origin/HEAD, option A) ^t-1006e1
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - relayed_by:
    - decided_by: 0xLeif
    - words: A
    - where: a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 02:15Z, relayed through ss-lead t58; the question as t4c put it: "A (recommended): only trust origin/HEAD when it actually exists and isn't the branch you're on. Otherwise use origin/main, then origin/master. If none of those works, fall back to the change's starting commit, as your approved wording already says for 'no default branch'. This adds a few words to one approved sentence, through a send-back t4t runs. Side effect: if you work directly on main, the check compares from the change's starting commit instead of origin/main."
    - recorded_by: claude-code-t4t
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:47Z · direct-native-write · accept → accept · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-837851
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:47Z · back · accept → plan · REQ-change-169 gains two insertions on Leif's 'A' (2026-11-20 about 02:15Z): origin/HEAD, origin/main or origin/master counts as the default branch only when it resolves and is not the branch HEAD is on; re-approval follows at plan ^t-bfc5c8
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - refresh: plan: native definition; scope or contract changes need native reapproval, build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 5 observation(s) to re-check with `chough status`
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:56Z · gate-opened · plan → plan · Re-approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names (REQ-change-169: origin/HEAD, origin/main or origin/master only when it resolves and is not HEAD's branch) ^t-f508c6
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-20T02:18:56Z · gate-closed · plan → plan · Re-approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names (REQ-change-169: origin/HEAD, origin/main or origin/master only when it resolves and is not HEAD's branch) ^t-7f2d17
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 9293ee73d08cbf3c76f5233e67d329faded519c4
  - relayed_by:
    - decided_by: 0xLeif
    - words: A
    - where: a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 02:15Z, relayed through ss-lead t58; the question as t4c put it: "A (recommended): only trust origin/HEAD when it actually exists and isn't the branch you're on. Otherwise use origin/main, then origin/master. If none of those works, fall back to the change's starting commit, as your approved wording already says for 'no default branch'. This adds a few words to one approved sentence, through a send-back t4t runs. Side effect: if you work directly on main, the check compares from the change's starting commit instead of origin/main." The two insertions are ss-lead's exact texts
    - recorded_by: claude-code-t4t
    - native: specsync change approve check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-20T02:33:48Z · direct-native-write · plan → plan · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state approved → verifying ^t-1f0cbc
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: b6869d9a6a2360949c3400d113d298d84f7386ee
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: approved
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-20T02:33:48Z · advance · plan → build · native:verifying ^t-531b57
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: b6869d9a6a2360949c3400d113d298d84f7386ee
  - by: claude-code (hc t4t)
- 2026-11-20T02:33:51Z · advance · build → test · native:verifying ^t-174325
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: b6869d9a6a2360949c3400d113d298d84f7386ee
  - by: claude-code (hc t4t)
- 2026-11-20T02:33:55Z · advance · test → accept · native:verifying ^t-bc0233
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: b6869d9a6a2360949c3400d113d298d84f7386ee
  - by: claude-code (hc t4t)
- 2026-11-20T02:34:09Z · gate-opened · accept → accept · Leif's review of #1081 ^t-6f9913
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: b6869d9a6a2360949c3400d113d298d84f7386ee
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:38Z · gate-closed · accept → accept · Leif's review of #1081 ^t-3acfab
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:38Z · gate-opened · accept → accept · Send-back of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names, run by the builder on Leif's word (only tracked files count, Codex round 4) ^t-036332
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - holds: accept
  - drives: none
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:38Z · direct-native-write · accept → accept · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-0c5ca8
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:38Z · gate-closed · accept → accept · Send-back of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names, run by the builder on Leif's word (only tracked files count, Codex round 4) ^t-e4a1de
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - relayed_by:
    - decided_by: 0xLeif
    - words: continue with 95% confidence
    - where: a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 04:09Z, answering t4c's five-item list, each item with a recommendation; relayed through ss-lead t58. t4c's reading: go ahead with the recommendations where t4c is at least 95% sure, which it is for this item. Item 1 as t4c put it: "(a) For the accident case: A (recommended): only files Git tracks count. A requirement that survives only in an untracked file is reported as lost, with the hint 'git add the file, then check again'. One word goes into the sentence ('in none of the tracked ones'), through a send-back t4t runs." and "(b) Where to stop: fix all three in this push. From the next round on, file any P1 that needs deliberate tampering, and fix only P1s an ordinary mistake can cause."
    - recorded_by: claude-code-t4t
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:39Z · direct-native-write · accept → accept · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-e824ae
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:39Z · back · accept → plan · REQ-change-169: one replacement on Leif's 'continue with 95% confidence' (only tracked files count); re-approval follows at plan ^t-4b997b
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - refresh: plan: native definition; scope or contract changes need native reapproval, build: implementation against the current definition, test: rerun affected cases; earlier observations may be stale, accept: native verification and the human implementation review, checkpoint references: 0 case(s) and 7 observation(s) to re-check with `chough status`
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:53Z · gate-opened · plan → plan · Re-approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names (REQ-change-169: only tracked files count) ^t-d505f9
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - holds: plan
  - drives: approve
  - by: claude-code (hc t4t)
- 2026-11-20T04:15:53Z · gate-closed · plan → plan · Re-approval of check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names (REQ-change-169: only tracked files count) ^t-23aa57
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 86add4bc59ffccd023e8c395b714f553e529cf7c
  - relayed_by:
    - decided_by: 0xLeif
    - words: continue with 95% confidence
    - where: a Claude Code chat message to his planning session hc t4c, 2026-11-20 at about 04:09Z, answering t4c's five-item list, each item with a recommendation; relayed through ss-lead t58. t4c's reading: go ahead with the recommendations where t4c is at least 95% sure, which it is for this item. Item 1 as t4c put it: "(a) For the accident case: A (recommended): only files Git tracks count. A requirement that survives only in an untracked file is reported as lost, with the hint 'git add the file, then check again'. One word goes into the sentence ('in none of the tracked ones'), through a send-back t4t runs." and "(b) Where to stop: fix all three in this push. From the next round on, file any P1 that needs deliberate tampering, and fix only P1s an ordinary mistake can cause." The replacement is ss-lead's exact text
    - recorded_by: claude-code-t4t
    - native: specsync change approve check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - actor: 0xLeif
  - by: claude-code (hc t4t)
- 2026-11-20T04:28:03Z · direct-native-write · plan → plan · check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state approved → verifying ^t-30a6fd
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 6a3be5ebbf9be62fc6705a39b15e1c7d5c6c0a81
  - direct_write:
    - change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: approved
    - after_state: verifying
  - by: claude-code (hc t4t)
- 2026-11-20T04:28:03Z · advance · plan → build · native:verifying ^t-736d4c
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: 6a3be5ebbf9be62fc6705a39b15e1c7d5c6c0a81
  - by: claude-code (hc t4t)
- 2026-11-20T04:28:06Z · advance · build → test · native:verifying ^t-63f341
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: 6a3be5ebbf9be62fc6705a39b15e1c7d5c6c0a81
  - by: claude-code (hc t4t)
- 2026-11-20T04:28:08Z · advance · test → accept · native:verifying ^t-0da4d1
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - gate: native:verifying
  - revision: 6a3be5ebbf9be62fc6705a39b15e1c7d5c6c0a81
  - by: claude-code (hc t4t)
- 2026-11-20T04:28:08Z · gate-opened · accept → accept · Leif's review of #1081 ^t-db914a
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: 6a3be5ebbf9be62fc6705a39b15e1c7d5c6c0a81
  - holds: accept
  - drives: review
  - by: claude-code (hc t4t)
- 2026-11-20T21:18:12Z · gate-closed · accept → accept · Leif's review of #1081 ^t-43ba7d
  - native_change: check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
  - revision: b1618923ed5b1181e556c6e06cd14793d1517236
  - relayed_by:
    - decided_by: 0xLeif
    - words: "\"Pass (Recommended)\" for the review at head ed258f58; and after the update onto 6.4.0, \"Pass (Recommended)\" to: 'SpecSync #1108 (#1081, the lost-requirements refusal), quick look. You passed its review this morning. Updating it onto the 6.4.0 main changed two of its own spots: (1) its file reads ... now go through 6.4.0's safe read and write helpers, with error handling unchanged; (2) one test accepts either of two outside-the-project messages ... Does your review still pass?'"
    - where: The review: a question dialog in his planning session (hc t4c), 2026-11-20 about 05:01Z, from ss-lead/gates/1081-review-request.md at head ed258f58. The quick look: a Claude Code question dialog in his planning session (hc t4c), 2026-11-20 about 21:17Z, from ss-builder/gates/1108-update-note.md at head b1618923. Relayed by hc t4c
    - recorded_by: claude-code-t59
    - native: specsync change review check-verification-and-ship-refuse-a-branch-that-lost-canonical-requirements-no-approved-removed-delta-names
    - actor: 0xLeif
  - by: claude-code (hc t59)

Closed 2026-12-14: done.

## Receipts

```yaml
receipts:
  - id: 2026-11-19-covers-req-change-169-and-req-cmd-change-042-the-latter-not
    claim: "Covers REQ-change-169 and REQ-cmd-change-042 (the latter not linked: chough 0.6.0 looks it up under specs/cmd-change). Red first: a_branch_that_lost_requirements_no_removed_delta_names_is_refused (the starling shape) failed on main 3bebe8b0, committed at 5a7b6d68 before the fix. Now 9 unit tests (starling truncation with refused attempt and audit; accounted removals: same change, another active change, an archived change; merged-in vs cherry-picked main removal; move vs renumber with the permanence hint; deleted file and legacy .req.md; base_commit fallback, skip note, unreadable merge-base) and an integration test (ship-status blocker, ship --dry-run, finalize, re-check) pass. Real repos: on CorvidLabs/starling at PR #43's last open commit 3b1dca0 (origin/main at b68d547), released 6.3.0's change check passes (exit 0) and this build refuses (exit 1) naming all 26 lost REQ-StarlingCore ids, the file and the way out; starling main db97480 and Chough main 9d260310 audit clean (exit 0) under both builds; spec-sync's own check on this branch passed. fledge lanes run verify passed with GIT_CONFIG_GLOBAL=/dev/null: 3085 unit and 628 integration tests (including the git-spawn ceiling test), strict specs 62/62, 100% file and LOC coverage; fledge trust verify passed."
    result: passed
    revision: d8612448bca01f14e9fb6f4c9b58b0aad8428de7
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at d8612448
    content: 84255a8de476f145e555f54ce7f8c6c60e44a5f3cdca87bb0de36ee03527721f
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-19T15:09:37Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-update-onto-main-2cc0897f-merge-5421ffb3-with-ss-lead-s-five
    claim: "Update onto main 2cc0897f (merge 5421ffb3) with ss-lead's five review points and the tester's run (t4p passed b8018cc0). Red first: 4347e4aa's tests failed five, each for its point; the depth-1 clone with no origin ref already skipped with the note and is now pinned. Fix b2600d14: the walk and the changed-path list skip .git, .specsync and exclude_dirs (specs_dir '.' plus a change workspace and a vendored copy no longer mask a loss, and the artifact's own id is not read at the reference); an unreadable change accounts for no removal and the lost ids are still named; ids sort naturally; every Git read failure names repair or 'git fetch origin', and 'git fetch --unshallow origin' in a shallow clone missing the merge-base; ship-status exits 1 while the blocker holds (asserted directly, #654 on main). Real repos: starling PR #43's last open commit refused in 1.05 s naming all 26 ids in natural order (6.3.0 passes); Chough #311 and #310 and the mains of Chough 4c764c09, starling db97480 and spec-sync ee76ef1b give the same results as 6.3.0. Timing on spec-sync, the largest: change audit 4.9 s against 6.3.0's 5.0 s; a root-specs walk there would cover 1,901 directories outside .git and .specsync (find: 0.15 s). fledge lanes run verify passed at 967e6bdb (3107 unit, 630 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: 967e6bdb34dd1d152d50a42b88f9a2390ed1e114
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at 967e6bdb
    content: 044d76bbcc4d594f73aa28741f819d70a8676a00bd9b1f8ed4c751af663b76a3
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-19T16:16:02Z
    actor: claude-code (hc t4t)
  - id: 2026-11-19-history-rewritten-onto-the-corrected-main-m2-7d8370f4-trees
    claim: "History rewritten onto the corrected main (M2' 7d8370f4); trees unchanged. It also folds in the two follow-ups made while commits were held: the tester's L2b shape pinned (cherry-pick -x, change created after it), and the merge named as the way out when the default branch removed a lost id too (failing first, then the fix). change check --commit re-recorded verification on the new history (65638bbe, 2d41147d). fledge lanes run verify passed at 2d41147d through one-lane (3108 unit, 630 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: 2d41147d2863e8c1a6a808343cd87a17ef4502a9
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at 2d41147d
    content: 09cfe30c386d4ee096b3004fbf019bfafe28258322c94c6e7c057f666c0ed38a
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-19T20:05:56Z
    actor: claude-code (hc t4t)
  - id: 2026-11-20-update-onto-main-10d9bb3f-1100-by-merge-114166fe-six-conflicts
    claim: "Update onto main 10d9bb3f (#1100) by merge 114166fe. Six conflicts, each two additions at one place, resolved by keeping both sides whole in id order: hi/change.md (CHANGE-15, then CHANGE-17), change.3md (z=55, then z=56), REQ-change-163 then 169, REQ-cmd-change-040 then 042, tests/integration.rs, and INTENT.md's count (59). ss-lead's check_review_carry.py found the branch's 30 reviewed files word for word the same; the INTENT count line is the only difference. change check --commit re-recorded verification (706be086, 24cd747c). Real repos (rule 3) on the merged build: starling PR #43's last open commit 3b1dca0 is refused (exit 1, 0.4 s), naming all 26 lost REQ-StarlingCore ids in natural order (6.3.0 passes). change audit --strict gives the same exit codes and errors as 6.3.0 on spec-sync main 10d9bb3f, Chough main 4c764c09, Chough #311 (75b6bf6e) and #310 (af794540), starling c2863c8 and two other projects with open changes. fledge lanes run verify passed at 24cd747c through one-lane (3114 unit, 645 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: 24cd747c2038b6aa53c6bf28455d15210d77ef56
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at 24cd747c
    content: a8d869c57b748f9757425f4b7257b28ae72ef3f130ddc8800cf49a2c72f600dc
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-20T01:07:11Z
    actor: claude-code (hc t4t)
  - id: 2026-11-20-codex-round-1-on-1108-76b59636-seven-findings-three-p1-four-p2
    claim: "Codex round 1 on #1108 (76b59636): seven findings (three P1, four P2), all fixed within REQ-change-169's approved text, as ss-lead confirmed. Red first: b8e4d9cd's six new tests failed on 76b59636, each for its finding; the archived-removal test now builds a real archived record. Fix 3d3492ef: (1) a spec registered at the project root brings in the root's own requirements.md and <module>.req.md, not a walk of the tree (a stray file elsewhere is still not read); (2) a finalization retried after acceptance with its workspace active asks the loss question again, and the audit asks it of such an accepted change; (3) the configuration and registry at the reference are read through Git and join the scope; (4, 5) one mechanism gives removal authority: an active change past its draft, or a real archived record that resolves to its package with a valid definition approval; a retired change or a bare archived delta gives none; (6) every Git listing is -z (non-ASCII module path tested with core.quotePath on); (7) the working tree is read to any depth. change check --commit re-recorded verification (903c34af, fbeb3f99). Real repos (rule 3): change audit --strict gives the same exit codes and errors as 6.3.0 and as the build before on spec-sync main 10d9bb3f, Chough main 4c764c09, Chough #311 and #310, starling c2863c8 and two other projects; starling PR #43's last open commit is still refused with all 26 ids. Fixes 1 and 3 changed no real result: none registers a spec at the root, and none moved specs_dir or its registry since the merge-base. fledge lanes run verify passed at fbeb3f99 through one-lane (3120 unit, 645 integration, 62/62 specs, 100% coverage); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: fbeb3f99f5d24205a95687c235e1a4f68bdc4dde
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at fbeb3f99
    content: 8d3b06a8516a072ae5057c1d5a8ef749ed6ef652b325d75c61ce6d95507e3188
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-20T02:03:56Z
    actor: claude-code (hc t4t)
  - id: 2026-11-20-corvid-agent-s-review-leif-s-a-and-codex-s-second-round-on
    claim: "corvid-agent's review, Leif's 'A' and Codex's second round on #1108, then main a28e3042 (6.4.0) merged in. (1) A dangling origin/HEAD names no default branch (red 652133e2, fix b607951c); an archive record not yet committed accounts for its removals. (2) Leif's 'A' (2026-11-20 about 02:15Z): REQ-change-169 sent back and re-approved with ss-lead's two insertions (904aa694); origin/HEAD, origin/main or origin/master counts only when it resolves and is not the branch HEAD is on, so work directly on main compares from the base commit (red b41aa3fb, fix ac08f7b1). (3) Codex round 2: a file canonical at the reference is judged by the reference's exclusions (red 14d5c323, fix 9293ee73); registry paths outside the project add nothing, a registered spec's companions are its own directory, the restore command is quoted, and the audit asks it of a draft (red b41aa3fb, fix ac08f7b1). (4) The spawn-ceiling test failed on b6869d9a (check 157 over 121): the lookup's symbolic-ref shape dropped memoized repository facts; fixed in fd34edfd (check 116, finalize 294). Merge 14c9928b: no conflicts; the CHANGELOG entry moved under [Unreleased]. Tests are set with git symbolic-ref, so they do not depend on the Git version. Real repos (rule 3): same results as 6.3.0 on spec-sync main a28e3042, Chough main and PRs #311 and #310, starling, NFTMix and a full clone of peck; starling PR #43 still refused with 26 ids; in a blobless partial clone of peck on main, 11 changes now report cannot tell (their base commits' requirement blobs are not local; #1077's shape). fledge lanes run verify passed at 7df83230 through one-lane (3130 unit, 645 integration, 62/62, 100%); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: 7df83230e86b7fadf378695261cac7e9a03d99aa
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at 7df83230
    content: 792b639ef86cf17209d51385b436f7577e81bb33d62aab870e6442827f493dfd
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-20T03:19:38Z
    actor: claude-code (hc t4t)
  - id: 2026-11-20-codex-s-third-round-on-1108-2-p1-3-p2-and-the-tester-s-excl2
    claim: "Codex's third round on #1108 (2 P1, 3 P2) and the tester's excl2 at 4cdc28dd. Red first f6c3854c, fix 419a9449: a directory that leads outside the project, or is itself a link, is not read (P1); a REMOVED item counts only when its change's approval binds the delta by digest (P1), and through the binary the approval the refusal prints, run as printed, clears the refusal and the check passes (rule 3); a directory is left out of the presence scan only when both the working tree and the reference exclude it (P2 4638136052); the default branch's ids are read under its own configuration, so a newly excluded directory's loss names a restore that runs as printed, in both spellings of the exclusion (the tester's excl2). P2s 4638136059 and 4638136068 filed as #1112 and #1113. Real repos (rule 3): same results as the build before on all of them; starling PR #43 still refused with 26 ids. fledge lanes run verify passed at 0e4df637 through one-lane (3134 unit, 646 integration, 62/62, 100%); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: 0e4df63710561e413fe02fafcc9687cf6452281d
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at 0e4df637
    content: 9da7a6ced8648a5c64b02d17698b38dd18619c69efcb8641a980ba8d52457008
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-20T03:57:20Z
    actor: claude-code (hc t4t)
  - id: 2026-11-20-codex-s-fourth-round-on-1108-3-p1-fixed-p2s-filed-as-1116-and
    claim: "Codex's fourth round on #1108 (3 P1 fixed; P2s filed as #1116 and #1117) and the tester's outside specs directory, on Leif's 'continue with 95% confidence' (2026-11-20 about 04:09Z). REQ-change-169 sent back and re-approved with one replacement, 'in none of the tracked ones in the working tree' (e36fc35e). Red first 86add4bc (four tests, one through the binary), fix b8538c70: only files Git tracks hold a requirement, and a lost id kept only in an untracked file is named with a git add that, run as printed, lets the check pass; the reference's registry is judged by its paths, not today's tree; an archived record counts only when the reference holds no package for that change; a specs directory or registry path outside the project is never sent to Git, and a specs_dir outside the project is refused in specsync check's words naming the setting, and passes once fixed. Real repos (rule 3): same results as the build before on all of them; starling PR #43 still refused with 26 ids. fledge lanes run verify passed at 7f1593b2 through one-lane (3137 unit, 647 integration, 62/62, 100%); change audit --strict exit 0; pre-push and fledge trust verify passed."
    result: passed
    revision: 7f1593b27a9c6d68387f99be8889b66c2c482dc1
    environment: local macOS 26, rust 1.89.0, branch 1081-vanished-requirements at 7f1593b2
    content: 80005ce4d7a374de59524b2cb9e8bfcb0ee2c3f17a3480d0d402a9eff4e7bcf6
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    requirements: REQ-change-169
    observed: 2026-11-20T04:40:49Z
    actor: claude-code (hc t4t)
  - id: 2026-11-20-1108-update-onto-c14bdf69-lane-at-715c1068
    claim: "Updated onto main c14bdf69 (6.4.0 and its post-publication change) by ss-builder (t59): five additive conflicts resolved (CHANGELOG, INTENT.md by hi index, requirements in number order, the change spec's file list and invariant 66 after main's 62-65, a mod line); read_bounded_change_text takes the root; the requirements, archived state.json and registry-copy reads and writes go through util's confined project helpers (46d06a45); the outside-specs_dir test accepts 6.4.0's configuration refusal (715c1068). fledge lanes run verify 10/10 in 15m47s through one-lane (unit 3191, integration 730, spec check 62/62, 171/171 files); change audit --strict passes."
    result: passed
    revision: 38504339f6f34d593632dae4218f973240c9b389
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: ea8d9c18a23b4d6bb81e546475981537ef977236faf38d76b21578814f13f69f
    fingerprint: sha256:33a76fb6184f9ba5e1b2858d355c476a36175c50db4fc82a4541d0617b65beaf
    criteria: CHANGE-17, CHANGE-17.a, CHANGE-17.b, CHANGE-17.c
    observed: 2026-11-20T21:03:19Z
    actor: claude-code (hc t59)
  - id: 2026-11-20-1108-correction-the-update-was-onto-3d57fa13
    claim: "Correction to 2026-11-20-1108-update-onto-c14bdf69-lane-at-715c1068: that update merged main 3d57fa13 (the 6.4.0 release commit), not c14bdf69, and its lane ran there. After the archive (77887bea), main c14bdf69 (#1136: release docs, the Action default) was merged at 10cc4e32 with one CHANGELOG [Unreleased] conflict, both entries kept. It changes none of #1108's own lines. change audit --strict passes with no active change; CI runs on 10cc4e32."
    result: passed
    revision: 10cc4e32d73233d940b7a045c010dc04aafe4836
    environment: macOS 27.2 (Darwin 27.2.0), Apple M5 Ultra, local clone
    content: b926bb61fb08a78a963ea02e0ce5dd37238f8710d842d6185162565a1653668a
    fingerprint: sha256:554283c1d3d4d2e76f785f714f11499237199f827099b65033e86f040bdcc74f
    criteria: CHANGE-17
    observed: 2026-11-20T21:31:47Z
    actor: claude-code (hc t59)
```
