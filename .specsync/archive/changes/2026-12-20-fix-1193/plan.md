---
change: fix-1193
artifact: plan
---

# Plan

## Approach

One-line-family change: find the verification staleness ignore-set
(`.chough/archive/`, `.chough/bugs/`, `.chough/sessions/`) and make the
review staleness check use the same set (shared constant or function, not a
copy).

## Steps

1. Locate the verification ignore-set and the review staleness comparison.
2. Route the review comparison through the same ignore-set.
3. Red-first tests: review + sessions-only commit → ship proceeds; review +
   product-file commit → still stale (AC1–AC3); status shows equal sets (AC4).

## Out of scope

- `.specsync/sdd.json` warning noise; any other staleness semantics.

## Risks

- Low: the ignore-set is already proven for verification; the only risk is
  accidentally narrowing review staleness — covered by AC3's test.

## Constraints consulted

- REQ-cmd-change-045/046 ship/status conventions; the verification
  ignore-set is the stated contract surface ("Verification ignores: …").