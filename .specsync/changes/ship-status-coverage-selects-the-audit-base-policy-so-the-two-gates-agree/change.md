---
id: ship-status-coverage-selects-the-audit-base-policy-so-the-two-gates-agree
state: verifying
type: bug_fix
base_commit: 5cb1f65c0b41d0b2d0c0d5a810200d2e72c78723
---

# Ship-status coverage selects the audit base policy so the two gates agree

## Intent

ship-status coverage selects the audit base policy so the two gates agree

## Affected Canonical Specs

- `cmd_change`
- `change`

## Acceptance Criteria

- When a delivery disables SDD or turns off require_change_for_meaningful_files after the comparison-base policy required coverage, change ship-status reports the same meaningful-paths coverage blocker as change audit --strict instead of ready_to_finalize; when base and delivery policies match, readiness behavior is unchanged.

## No-spec Rationale

Internal policy selection inside the ship-status meaningful-paths coverage comparison: it must read the policy the same way change audit --strict does (base policy when the delivery disables SDD or turns off require_change_for_meaningful_files after the base required it). Only private helpers change; no public API export and no spec text changes.
