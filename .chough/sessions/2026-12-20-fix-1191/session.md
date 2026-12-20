---
kind: session
id: 2026-12-20-fix-1191
aliases: [fix-1191]
objective: "Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding."
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations:
  - 2026-12-20-tc-cmd-change-carried-archive-gets-its-own-sentence
  - 2026-12-20-tc-cmd-change-genuine-zero-change-keeps-advice
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding.

## Goal

Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding.

## Where it stands

## Decisions and why

- 0xLeif decided "Scope approval of fix-1191 (spec-sync #1191: zero-change warning distinguishes archive-carrying PRs from no-change PRs)": "Approve scope (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 3 (fix-1191), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat); recorded by GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated); a relayed claim, not authenticated; ran specsync change approve fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs as 0xLeif
- 0xLeif decided "Implementation review of fix-1191-zero-change-warning-distinguishes-archive-carrying-prs": "Pass + ship (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-20 ~08:50 America/Denver, t1x6 4-item batch interview relayed to session 2026-12-20-fix-1191; verified by t27g pre-offer); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change review fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs as 0xLeif with verdict pass

## What was verified

- [Ran cargo test --locked --test cmd_change -- --exact a_pull_request_that_carried_and_archived_a_change_gets_the_carried_archive_sentence for TC-cmd_change-carried-archive-gets-its-own-sentence: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cmd-change-carried-archive-gets-its-own-sentence.md)
- [Ran cargo test --locked --test cmd_change -- --exact a_genuine_zero_change_product_pull_request_keeps_the_existing_advice for TC-cmd_change-genuine-zero-change-keeps-advice: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cmd-change-genuine-zero-change-keeps-advice.md)

## Open threads

## Timeline

- 2026-12-20T05:26:52Z · start · intent → intent · Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding. ^t-8c4234
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-20T05:39:45Z · gate-opened · intent → intent · Scope approval of fix-1191 (spec-sync #1191: zero-change warning distinguishes archive-carrying PRs from no-change PRs) ^t-3474fe
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - revision: 55ca4b58c3b09916b9158d18879f2dff60940da6
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t27g)
- 2026-12-20T05:39:46Z · gate-closed · intent → intent · Scope approval of fix-1191 (spec-sync #1191: zero-change warning distinguishes archive-carrying PRs from no-change PRs) ^t-722be9
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - revision: 55ca4b58c3b09916b9158d18879f2dff60940da6
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve scope (Recommended)
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 3 (fix-1191), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated)
    - native: specsync change approve fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
    - actor: 0xLeif
  - by: unknown agent (hc t27g)
- 2026-12-20T08:02:37Z · advance · intent → design ·  ^t-8361ff
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - revision: 0310126ae59fbb2ccee468f8e09bb8aac3a8c184
  - by: unknown agent (hc t27g)
- 2026-12-20T08:02:37Z · advance · design → plan ·  ^t-db68fb
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - revision: 0310126ae59fbb2ccee468f8e09bb8aac3a8c184
  - by: unknown agent (hc t27g)
- 2026-12-20T08:02:37Z · advance · plan → build · native:verifying ^t-9f33e9
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - gate: native:verifying
  - revision: 0310126ae59fbb2ccee468f8e09bb8aac3a8c184
  - by: unknown agent (hc t27g)
- 2026-12-20T08:02:37Z · advance · build → test · native:verifying ^t-75200c
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - gate: native:verifying
  - revision: 0310126ae59fbb2ccee468f8e09bb8aac3a8c184
  - by: unknown agent (hc t27g)
- 2026-12-20T08:02:37Z · advance · test → accept · native:verifying ^t-726af7
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - gate: native:verifying
  - revision: 0310126ae59fbb2ccee468f8e09bb8aac3a8c184
  - by: unknown agent (hc t27g)
- 2026-12-20T15:47:01Z · gate-opened · accept → accept · Implementation review of fix-1191-zero-change-warning-distinguishes-archive-carrying-prs ^t-20e00c
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - revision: 0310126ae59fbb2ccee468f8e09bb8aac3a8c184
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1x6)
- 2026-12-20T15:50:42Z · gate-closed · accept → accept · Implementation review of fix-1191-zero-change-warning-distinguishes-archive-carrying-prs ^t-96c149
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - revision: 92042b6fa8914dfff24218e5e130dffa67df63d1
  - relayed_by:
    - decided_by: 0xLeif
    - words: Pass + ship (Recommended)
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-20 ~08:50 America/Denver, t1x6 4-item batch interview relayed to session 2026-12-20-fix-1191; verified by t27g pre-offer
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - native: specsync change review fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-20T15:50:44Z · advance · accept → done · native:archived ^t-18e051
  - native_change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
  - gate: native:archived
  - revision: 92042b6fa8914dfff24218e5e130dffa67df63d1
  - by: unknown agent (hc t1x6)
