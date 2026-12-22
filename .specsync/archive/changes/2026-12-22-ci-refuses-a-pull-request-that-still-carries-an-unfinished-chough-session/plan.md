---
change: ci-refuses-a-pull-request-that-still-carries-an-unfinished-chough-session
artifact: plan
---

# Plan

## Approach

A small shell script lists tracked folders under `.chough/sessions/` and fails when there is one. The `Archive` job in `ci.yml` runs it after the change gate, whatever that gate said, so one run reports both.

## Out of scope

- The packaged Action: other projects may not use Chough.
- The `Archive` job in `trust.yml`. The required CI gate already depends on the one in `ci.yml`.

## Steps

1. Add the script and its test.
2. Wire both into CI and fledge.
3. Update AGENTS.md and docs/ci-confidence.md.

## Risks

This pull request fails its own check until #1209 merges.

## Constraints consulted

CI-12.
