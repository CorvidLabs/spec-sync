---
change: keep-each-item-under-a-shall-lead-in-as-its-own-obligation
artifact: delta
module: cmd_change
---

## ADDED

### REQUIREMENT REQ-cmd-change-052

When `change check` is given `--allow-loss <digest>`, the command SHALL pass that digest to the change-check invocation, including a check that also has `--commit` or `--push`. A check without the flag SHALL pass no digest. A refusal that names the command to re-run SHALL include `--allow-loss` and the digest when the flag was given.

#### Acceptance Criteria

- A committing check with `--allow-loss` builds the invocation with that digest.
- A plain check builds the invocation with no digest.
