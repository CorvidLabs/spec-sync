---
id: keep-each-item-under-a-shall-lead-in-as-its-own-obligation
state: verifying
type: bug_fix
base_commit: 28a6705449d4e89362de9939b788f2e21e7b05e6
---

# Keep each item under a SHALL lead-in as its own obligation

## Intent

Keep each item under a SHALL lead-in as its own obligation

## Affected Canonical Specs

- `change`
- `cmd_change`

## Acceptance Criteria

- Dropping a list item under a SHALL lead-in is refused, and the refusal quotes the lead-in with that item.
- The nine existing loss-guard refusals and permissions behave as before, and every existing test passes.
- REQ-cmd-change-047 keeps its meaning from main, and the --allow-loss command requirement is REQ-cmd-change-052.

## No-spec Rationale

Not applicable
