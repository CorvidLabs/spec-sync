---
id: 2026-12-15-the-run-scoped-read-memo
title: The run-scoped read memo
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-15
time: 2026-12-15T15:48:08Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-14-2026-12-14-1174-read-memo-byte-budget.md
  - .specsync/archive/changes/2026-12-15-read-memo-aggregate-byte-budget-1174/
record: .chough/archive/sessions/2026-12-14-2026-12-14-1174-read-memo-byte-budget.md
actor:
  - terminal: t1t7
---
# The run-scoped read memo

The run-scoped read memo (src/util.rs begin_consistent_reads/end_consistent_reads) gains an aggregate byte budget so a run over a very large tree or a long-lived embedder that never ends its span cannot retain unbounded memory (#1174, issue sketch: stop memoising past the budget or LRU-evict by bytes)

Why: leif decided "Scope approval for read-memo-aggregate-byte-budget-1174 (#1174: run-scoped read memo aggregate byte budget, REQ-util-012)": "Yes" (pi chat (this session), message 'Yes', 2026-12-14); recorded by GLM-5.3-Flash orchestrator (pi, omlx); a relayed claim, not authenticated; ran specsync change approve read-memo-aggregate-byte-budget-1174 as 0xLeif

Read more: [the story](../../.chough/archive/sessions/2026-12-14-2026-12-14-1174-read-memo-byte-budget.md) · [the archived change](../../.specsync/archive/changes/2026-12-15-read-memo-aggregate-byte-budget-1174/)
