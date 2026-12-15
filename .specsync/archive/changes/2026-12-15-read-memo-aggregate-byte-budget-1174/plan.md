---
change: read-memo-aggregate-byte-budget-1174
artifact: plan
---

# Plan

## Approach

Track the summed byte length of published reads in the memo state; at claim time, when
the sum already meets a fixed budget (256 MiB, per the issue's few-hundred-MiB sketch),
do not create a slot: read live and return without recording. No eviction, no LRU —
already-published slots serve to span end, so one-published-view-per-path is preserved
(the budget only ever blocks paths not yet published).

## Steps

1. Red-first unit pins in src/util.rs tests: the budget stops further memoisation; refused reads return live bytes; published slots keep serving after the budget is reached; accounting counts each published slot once.
2. Implement in src/util.rs memo claim and publish paths only; no changes to read_confined's bound or decline logic.
3. fmt + clippy + full suite under the pinned 1.89.0 toolchain binary (all targets, --skip fsmonitor, git-signing workaround).
4. specsync change check --commit; review gate; ship on Leif's word.

## Out of scope

The parse_frontmatter memo budget (#1175, shipped) and the confinement-handle cache
(#1173). LRU eviction (rejected: breaks one-published-view-per-path). Any speed claim.

## Risks

- Accounting drift would silently over- or under-count; the invariant pins assert the sum equals the published slots' bytes.
- A budget-fallback read sees a newer file version than earlier reads of other paths — acceptable: one-view-per-path still holds because the budget only blocks NEW paths.

## Constraints consulted

.auto/ideas.md hard-won constraints; the fast path's invariants and their tests.
