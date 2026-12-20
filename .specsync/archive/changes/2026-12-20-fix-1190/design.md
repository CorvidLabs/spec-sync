---
change: fix-1190
artifact: design
---

# Design

## Path-shape validation (REQ-change-178 / REQ-cmd-change-048)

- Resolution rules, in order: exact existing repo-relative file → pass;
  existing directory prefix (entry ends with `/` and the directory exists) →
  pass; otherwise → refuse at `change new`, finding at `change ready`,
  quoting the entry.
- Prose heuristic (warning only, never a refusal): entry contains a space
  followed by a lowercase word, a semicolon, or a parenthesis → warn at
  approve/check as `affected_paths entry looks like prose, not a path: '<entry>'`.
- No persistence changes; validation reads the repo tree and the change's own
  state.json.

## Ship-status coverage (REQ-cmd-change-049)

- `change ship-status` calls the same internal comparison `change audit
  --strict` uses (meaningful changed paths vs affected_paths). On failure it
  appends audit's sentence as a blocker, sets `ready_to_finalize: false`, and
  exits 1. On success nothing changes in ship-status output.
- Single implementation: audit keeps its behavior; ship-status reuses the
  function, so the two can never disagree.

## Data flow

`change new` → validate entries → refuse/record. `change ready` → same
validation as findings. `approve`/`check` → prose warning. `ship-status` →
coverage comparison → blockers + exit code.