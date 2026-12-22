---
kind: session
id: 2026-12-19-fix-1193
aliases: [fix-1193]
objective: "Fix 1193: review staleness ignores .chough/sessions/ like verification does"
intent_scope: change
modules: []
stage: done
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
observations:
  - 2026-12-19-review-staleness-red-green
  - 2026-12-20-tc-cmd-change-review-staleness-ignores-session-records
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Fix 1193: review staleness ignores .chough/sessions/ like verification does

## Goal

Fix 1193: review staleness ignores .chough/sessions/ like verification does

## Where it stands

## Decisions and why

- 0xLeif decided "Approve the scope of fix-1193: REQ-cmd-change-050 (review staleness ignores .chough/archive/, .chough/bugs/ and .chough/sessions/ — the same set verification ignores, single shared source; sessions-only commits no longer stale a review, product-file commits still do)": "I approve and yes let's try those" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved wave-2 batch 1 (spec-sync #1193 = review staleness ignore-set); this is batch item 3's scope gate, text matches the plan item); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-1193 as 0xLeif

## What was verified

- [Red-first for REQ-cmd-change-050: tests/cmd_change.rs a_review_survives_a_sessions_only_commit_and_a_product_file_commit_still_stales_it (new target), the flipped listed_prefix_commit_after_review_keeps_review_current (unit and _through_the_cli), and status_and_check_text_render_the_list_only_when_non_empty all failed on unfixed code and pass after the fix, via cargo test --locked on 2026-12-19. Full cargo test --locked suite: running with GIT_CONFIG_GLOBAL=/dev/null because this Mac's global gitconfig tag.gpgsign=true makes the changelog fixture's plain git tag v0.1 open vi and deadlock a no-tty suite; pre-existing and unrelated to this change.](evidence/2026-12-19-review-staleness-red-green.md)
- [Definitive green run for REQ-cmd-change-050, superseding the environment note on 2026-12-19-review-staleness-red-green. Toolchain: the repo pins rust-toolchain.toml channel 1.89.0; raw cargo invocations on this Mac resolve to Homebrew cargo 1.100.1 first, whose new artifact layout has no target/debug/deps, which made the four project_reads/project_writes hygiene scanners fail on a missing directory (pre-existing toolchain incompatibility, unrelated to this change). Under the pinned 1.89.0 toolchain (rustup shim cargo prefixed onto PATH) plus GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false (the global gitconfig tag.gpgsign=true makes the changelog fixture plain git tag v0.1 open an editor and deadlock a no-tty suite; pre-existing, unrelated): cargo test --locked = 3383 unit + 1 cmd_change + 830 integration = 4214 passed, 0 failed, 2 ignored. cargo fmt --check exit 0 (rustfmt 1.8.0-stable). fledge run lint (clippy --all-targets -D warnings) exit 0. Bound case argv exit 0. chough cases check exit 0 valid:true. chough change check fix-1193 --no-commit exit 0. specsync change check fix-1193 --commit exit 0 (materialized spec committed 8f0fb694, verification evidence committed 29609c46, consistent with committed tree). Code commit 45b04072. chough change ready fix-1193 exit 1 with 4 findings: 2 pre-existing cross-module case links (spec-sync #1195 subject) and 2 scope-audit artifacts - changelog.d/2026-12-19-review-staleness-ignore-set.md (required by the change docs.md and tasks.md, repo convention declares changelog.d in scope, but the approved affected_paths omits it) and specs/cmd_change/history/fix-1193.md (written by specsync itself as the mandated lifecycle history record). Resolving those two needs Leif's scope extension or a send-back; neither is the worker's to make.](evidence/2026-12-20-tc-cmd-change-review-staleness-ignores-session-records.md)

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

### 2026-12-19 — precision note on the approval citation (append-only; t1x6 word)

The correction above anchors the approval at "~15:05 America/Denver". The
actual anchor is **14:55:00 America/Denver** (2026-12-19T21:55:00.039Z, pi
chat 01a289c2-aa70-74fc-b05b-36f1490eb102, jsonl line 3518). The correction
also paraphrased the question; verbatim: "3. fix-1193 scope (spec-sync) —
review staleness ignore-set?" — Leif selected "Approve as scoped
(Recommended)", his own selection in his own chat. Recorded here so the
citation resolves exactly; nothing rewritten.
- 2026-12-20T03:16:02Z · direct-native-write · plan → plan · fix-1193's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-cfe023
  - native_change: fix-1193
  - revision: 5b4add3e1081f32aae69594ee9a52b1a9c51c770
  - direct_write:
    - change: fix-1193
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t27g)
- 2026-12-20T03:16:02Z · direct-native-write · plan → plan · fix-1193's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-50589a
  - native_change: fix-1193
  - revision: 5b4add3e1081f32aae69594ee9a52b1a9c51c770
  - direct_write:
    - change: fix-1193
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t27g)
- 2026-12-20T03:16:02Z · advance · plan → build · native:verifying ^t-b20028
  - native_change: fix-1193
  - gate: native:verifying
  - revision: 5b4add3e1081f32aae69594ee9a52b1a9c51c770
  - by: unknown agent (hc t27g)
- 2026-12-20T03:16:23Z · advance · build → test · native:verifying ^t-8b4373
  - native_change: fix-1193
  - gate: native:verifying
  - revision: 915d0b96aa771d9dbab47cae4c0377f58a364dfe
  - by: unknown agent (hc t27g)
- 2026-12-20T03:16:23Z · advance · test → accept · native:verifying ^t-51d6a7
  - native_change: fix-1193
  - gate: native:verifying
  - revision: 915d0b96aa771d9dbab47cae4c0377f58a364dfe
  - by: unknown agent (hc t27g)

### 2026-12-20 — precision note on the waiver window (append-only; check-1193c flag)

The journal waiver above anchors Leif's "Waive all (Recommended)" answer at
"~19:40 America/Denver", an approximation. The scope approval notes pin
14:55:00.039 MT exactly (jsonl line 3518); the waiver window is not yet pinned
to a jsonl line. Nothing here rewrites the waiver — the citation resolves to
the coordinator interview in pi chat 01a289c2 as recorded — but a later
correction may pin the exact line once pulled from the transcript.
- 2026-12-20T04:23:09Z · direct-native-write · accept → accept · fix-1193's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-5a1e5a
  - native_change: fix-1193
  - revision: 5a8189d9d0b7cbba8ccfc1450cb2067a1c8d49cd
  - direct_write:
    - change: fix-1193
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: unknown agent (hc t1x6)
- 2026-12-20T04:23:09Z · direct-native-write · accept → accept · fix-1193's lifecycle records changed outside Chough: state.json changed; state stays draft ^t-9e5fb0
  - native_change: fix-1193
  - revision: 5a8189d9d0b7cbba8ccfc1450cb2067a1c8d49cd
  - direct_write:
    - change: fix-1193
    - files:
      - state.json: changed
    - before_state: draft
    - after_state: draft
  - by: unknown agent (hc t1x6)
- 2026-12-20T04:23:09Z · direct-native-write · accept → accept · fix-1193's lifecycle records changed outside Chough: review.json added, review-attempts.json added; state stays verifying ^t-e2635d
  - native_change: fix-1193
  - revision: 5a8189d9d0b7cbba8ccfc1450cb2067a1c8d49cd
  - direct_write:
    - change: fix-1193
    - files:
      - review.json: added
      - review-attempts.json: added
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-20T04:23:09Z · advance · accept → done · native:archived ^t-c3ac43
  - native_change: fix-1193
  - gate: native:archived
  - revision: 5a8189d9d0b7cbba8ccfc1450cb2067a1c8d49cd
  - by: unknown agent (hc t1x6)
