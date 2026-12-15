---
kind: session
id: 2026-12-14-2026-12-14-1174-read-memo-byte-budget
aliases: [2026-12-14-1174-read-memo-byte-budget]
objective: "The run-scoped read memo (src/util.rs begin_consistent_reads/end_consistent_reads) gains an aggregate byte budget so a run over a very large tree or a long-lived embedder that never ends its span cannot retain unbounded memory (#1174, issue sketch: stop memoising past the budget or LRU-evict by bytes)"
intent_scope: util
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: read-memo-aggregate-byte-budget-1174
pr: ""
criteria: [SETUP-7]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of read-memo-aggregate-byte-budget-1174 (REQ-util-012 read-memo budget)
    holds: accept
    drives: review
    opened: 2026-12-15T14:43:12Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# The run-scoped read memo (src/util.rs begin_consistent_reads/end_consistent_reads) gains an aggregate byte budget so a run over a very large tree or a long-lived embedder that never ends its span cannot retain unbounded memory (#1174, issue sketch: stop memoising past the budget or LRU-evict by bytes)

## Goal

The run-scoped read memo (src/util.rs begin_consistent_reads/end_consistent_reads) gains an aggregate byte budget so a run over a very large tree or a long-lived embedder that never ends its span cannot retain unbounded memory (#1174, issue sketch: stop memoising past the budget or LRU-evict by bytes)

## Where it stands

## Decisions and why

- leif decided "Scope approval for read-memo-aggregate-byte-budget-1174 (#1174: run-scoped read memo aggregate byte budget, REQ-util-012)": "Yes" (pi chat (this session), message 'Yes', 2026-12-14); recorded by GLM-5.3-Flash orchestrator (pi, omlx); a relayed claim, not authenticated; ran specsync change approve read-memo-aggregate-byte-budget-1174 as 0xLeif

## What was verified

## Open threads

## Timeline

- 2026-12-14T22:48:44Z · start · intent → intent · The run-scoped read memo (src/util.rs begin_consistent_reads/end_consistent_reads) gains an aggregate byte budget so a run over a very large tree or a long-lived embedder that never ends its span cannot retain unbounded memory (#1174, issue sketch: stop memoising past the budget or LRU-evict by bytes) ^t-de7fb9
  - revision: 1f1e5592c2aade6b1de1286723538c4f078c8d69
  - by: unknown agent (hc t1t7)
- 2026-12-14T22:48:44Z · advance · intent → design ·  ^t-bb29fd
  - revision: 1f1e5592c2aade6b1de1286723538c4f078c8d69
  - by: unknown agent (hc t1t7)
- 2026-12-14T22:51:55Z · gate-opened · design → design · Scope approval for read-memo-aggregate-byte-budget-1174 (#1174: run-scoped read memo aggregate byte budget, REQ-util-012) ^t-140d0e
  - revision: be03f01944b77e82f8fa1edc686f4d9e6b9f1cd1
  - holds: intent
  - drives: approve
  - by: unknown agent (hc t1t7)
- 2026-12-14T22:52:11Z · gate-closed · design → design · Scope approval for read-memo-aggregate-byte-budget-1174 (#1174: run-scoped read memo aggregate byte budget, REQ-util-012) ^t-aba288
  - native_change: read-memo-aggregate-byte-budget-1174
  - revision: be03f01944b77e82f8fa1edc686f4d9e6b9f1cd1
  - relayed_by:
    - decided_by: leif
    - words: Yes
    - where: pi chat (this session), message 'Yes', 2026-12-14
    - recorded_by: GLM-5.3-Flash orchestrator (pi, omlx)
    - summary_digest: 0a24573b77c1077263d1aa9862cdcc1c7728b78b0f615eeed8413178cfd1c8ed
    - list: 76ca1243d6de
    - native: specsync change approve read-memo-aggregate-byte-budget-1174
    - actor: 0xLeif
  - by: unknown agent (hc t1t7)
- 2026-12-15T14:42:50Z · direct-native-write · design → design · read-memo-aggregate-byte-budget-1174's lifecycle records changed outside Chough: state.json changed, approvals.json changed, verification.json added, verification-attempts.json added; state approved → verifying ^t-70ace8
  - native_change: read-memo-aggregate-byte-budget-1174
  - revision: 9d6fa342814493c031a0f1d01cd67dd35c89268d
  - direct_write:
    - change: read-memo-aggregate-byte-budget-1174
    - files:
      - state.json: changed
      - approvals.json: changed
      - verification.json: added
      - verification-attempts.json: added
    - before_state: approved
    - after_state: verifying
  - by: unknown agent (hc t1t7)
- 2026-12-15T14:42:50Z · advance · design → plan · Worker completed the implementation and records commits (90f5f50c/4d195d30/9d6fa342) with native verification passed 2026-12-15T02:02:03Z; the session stage lagged the native lifecycle — catching it up now, honestly, as the replay worker found ^t-c0931c
  - native_change: read-memo-aggregate-byte-budget-1174
  - revision: 9d6fa342814493c031a0f1d01cd67dd35c89268d
  - by: unknown agent (hc t1t7)
- 2026-12-15T14:42:50Z · advance · plan → build · Worker completed the implementation and records commits (90f5f50c/4d195d30/9d6fa342) with native verification passed 2026-12-15T02:02:03Z; the session stage lagged the native lifecycle — catching it up now, honestly, as the replay worker found ^t-e093a5
  - native_change: read-memo-aggregate-byte-budget-1174
  - gate: native:verifying
  - revision: 9d6fa342814493c031a0f1d01cd67dd35c89268d
  - by: unknown agent (hc t1t7)
- 2026-12-15T14:42:50Z · advance · build → test · Worker completed the implementation and records commits (90f5f50c/4d195d30/9d6fa342) with native verification passed 2026-12-15T02:02:03Z; the session stage lagged the native lifecycle — catching it up now, honestly, as the replay worker found ^t-ffa9a8
  - native_change: read-memo-aggregate-byte-budget-1174
  - gate: native:verifying
  - revision: 9d6fa342814493c031a0f1d01cd67dd35c89268d
  - by: unknown agent (hc t1t7)
- 2026-12-15T14:42:53Z · advance · test → accept · native:verifying ^t-0ffca2
  - native_change: read-memo-aggregate-byte-budget-1174
  - gate: native:verifying
  - revision: 9d6fa342814493c031a0f1d01cd67dd35c89268d
  - by: unknown agent (hc t1t7)
- 2026-12-15T14:43:12Z · gate-opened · accept → accept · Implementation review of read-memo-aggregate-byte-budget-1174 (REQ-util-012 read-memo budget) ^t-38a73d
  - native_change: read-memo-aggregate-byte-budget-1174
  - revision: 9d6fa342814493c031a0f1d01cd67dd35c89268d
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1t7)
