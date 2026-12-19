---
spec: change
---

# Delta: change

## Added

### REQUIREMENT REQ-change-178

Affected-paths are paths. An open change's `affected_paths` SHALL hold only
repo-relative file paths that exist, or directory prefixes that exist and are
explicitly allowed; the change definition SHALL refuse to record an entry
that is neither, quoting the entry, so prose descriptions can no longer
 masquerade as scope. Existing changes are unaffected until their definition
is edited or re-validated at ready.

#### Acceptance Criteria

- Recording an affected_paths entry that is not an existing repo-relative path or allowed existing directory prefix is refused with the entry quoted.
- Existing entries that are real paths or allowed directory prefixes keep validating as today.
- An archived (immutable) change is never re-validated or rewritten by this rule.

## Modified

None.