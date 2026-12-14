---
kind: session
id: 2026-12-14-2026-12-14-1174-read-memo-byte-budget
aliases: [2026-12-14-1174-read-memo-byte-budget]
objective: "The run-scoped read memo (src/util.rs begin_consistent_reads/end_consistent_reads) gains an aggregate byte budget so a run over a very large tree or a long-lived embedder that never ends its span cannot retain unbounded memory (#1174, issue sketch: stop memoising past the budget or LRU-evict by bytes)"
intent_scope: util
modules: []
stage: design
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
waiting_on_human: []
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
