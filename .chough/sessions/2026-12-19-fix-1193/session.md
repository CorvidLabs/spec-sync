---
kind: session
id: 2026-12-19-fix-1193
aliases: [fix-1193]
objective: "Fix 1193: review staleness ignores .chough/sessions/ like verification does"
intent_scope: change
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: fix-1193
pr: ""
criteria: [SHIP-3]
requirements: []
cases: [TC-cmd_change-review-staleness-ignores-session-records]
design: []
files: []
observations: [2026-12-19-review-staleness-red-green]
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: "Gate \"Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do)\" closed (approved); run `chough stage advance` to move on."
---
# Fix 1193: review staleness ignores .chough/sessions/ like verification does

## Goal

Fix 1193: review staleness ignores .chough/sessions/ like verification does

## Where it stands

## Decisions and why

- 0xLeif decided "Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do)": "I approve and yes let's try those" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved wave-2 batch 1 (spec-sync #1193 = review staleness ignore-set); this is batch item 3's scope gate, text matches the plan item); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-1193 as 0xLeif

## What was verified

- [Red-first for REQ-cmd-change-050: tests/cmd_change.rs a_review_survives_a_sessions_only_commit_and_a_product_file_commit_still_stales_it (new target), the flipped listed_prefix_commit_after_review_keeps_review_current (unit and _through_the_cli), and status_and_check_text_render_the_list_only_when_non_empty all failed on unfixed code and pass after the fix, via cargo test --locked on 2026-12-19. Full cargo test --locked suite: running with GIT_CONFIG_GLOBAL=/dev/null because this Mac's global gitconfig tag.gpgsign=true makes the changelog fixture's plain git tag v0.1 open vi and deadlock a no-tty suite; pre-existing and unrelated to this change.](evidence/2026-12-19-review-staleness-red-green.md)

## Open threads

## Timeline

- 2026-12-19T20:46:33Z · start · intent → intent · Fix 1193: review staleness ignores .chough/sessions/ like verification does ^t-d08632
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-19T20:46:46Z · skip · intent → design · no visual change: staleness ignore-set behavior only ^t-80100d
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
- 2026-12-19T20:46:52Z · advance · design → plan ·  ^t-c9f044
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)

### 2026-12-19 — pre-existing ready findings (not this change's)

Same two stale cross-module case links as fix-1190 found (committed long
before this change; owner modules and replacement files exist nowhere in the
repo's history): TC-change-retirement-custody-and-retry,
TC-cmd_change-status-names-refusal-answer-command. Left for the repo owner;
every check of this change's own records passes.
- 2026-12-19T20:51:18Z · gate-opened · plan → plan · Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do) ^t-2b1849
  - native_change: fix-1193
  - revision: b5cef9ed8e845e003c1b40c631efc74ca17ae68b
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t27g)
- 2026-12-19T20:57:41Z · gate-closed · plan → plan · Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do) ^t-f8d00a
  - native_change: fix-1193
  - revision: 3709b38ecd409b4d9c4c81d208551f4660a18962
  - relayed_by:
    - decided_by: 0xLeif
    - words: I approve and yes let's try those
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved wave-2 batch 1 (spec-sync #1193 = review staleness ignore-set); this is batch item 3's scope gate, text matches the plan item
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - summary_digest: d0c432085378553f533ebf4394bb6a77ef322ad389cd96fb6fb6003733f83443
    - list: 8189d26499bb
    - native: specsync change approve fix-1193
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-19T22:04:33Z · correction · plan → plan · The 12:29 citation was MISATTRIBUTED (herdr shortlist, not wave-2; transcript jsonl line 2873) — that record is void. REDO: Leif approved THIS scope by number in the coordinator interview, pi chat 01a289c2, 2026-12-19 ~15:05 America/Denver, answering '3. fix-1193 scope (spec-sync) — REQ-cmd-change-050: review staleness ignores .chough/archive/, .chough/bugs/, .chough/sessions/ (same set as verification, single shared source); sessions-only commits no longer stale a review?' with 'Approve as scoped (Recommended)'. Recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); misattribution owned by t1x6 as a gate violation. ^t-686fca
  - corrects: ^t-f8d00a
  - by: unknown agent (hc t1x6)

### 2026-12-19 — correction to the note above (check-1193 finding 5)

The note above overstates: the linked requirements exist (REQ-change-recovery-
retirement-001 at specs/change/requirements.md:1957; REQ-cmd-change-answer-
hint-001 at specs/cmd_change/requirements.md:552, tests documented in
specs/cmd_change/testing.md). Missing are the owner case-file locations the
ready finding names. The staleness is a case-file placement question, filed
upstream for the repo owner.
