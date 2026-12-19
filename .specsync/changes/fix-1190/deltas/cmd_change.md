---
spec: cmd_change
---

# Delta: cmd_change

## Added

### REQUIREMENT REQ-cmd-change-048

Affected-paths shape validation. `change new` and `change ready` SHALL validate
every `affected_paths` entry against the repository: an entry SHALL be an
existing repo-relative file path, or a directory prefix that exists and is
explicitly allowed (trailing slash), and an entry that is neither SHALL refuse
at `change new` and name a finding at `change ready` that quotes the offending
entry, for example `affected_paths entry is not a path: '<entry>'`. An entry
whose text contains characters that cannot appear in a repo-relative path
prose pattern (a space followed by a lowercase word, a semicolon, or a
parenthesis) SHALL draw a warning at `change approve` and `change check`
output naming the entry as prose-looking.

#### Acceptance Criteria

- `change new` with an affected_paths entry that is not an existing repo-relative path or allowed directory prefix refuses, quoting the entry.
- `change ready` on a draft whose affected_paths hold such an entry names a finding quoting the entry, before any approval.
- An entry that exists as a file or an allowed existing directory prefix passes unchanged.
- A prose-looking entry (spaces followed by words, semicolons, parentheses) draws a warning at approve and check naming the entry.

### REQUIREMENT REQ-cmd-change-049

Ship-status coverage truth. `change ship-status <id>` SHALL run the same
meaningful-changed-paths-versus-affected-paths coverage comparison that
`change audit --strict` runs, and SHALL report `ready_to_finalize: true` and
the ready sentence only when that coverage passes; when changed meaningful
paths are not covered by the change's affected_paths, ship-status SHALL name
the uncovered paths as a blocker and SHALL exit 1, with the same finding
sentence audit prints.

#### Acceptance Criteria

- A change whose affected_paths miss changed meaningful paths: `change ship-status` exits 1, `ready_to_finalize` is false, and the blocker quotes the uncovered paths, matching `change audit --strict`'s sentence.
- The same change with correct affected_paths: ship-status reports ready as before.
- A docs-only or fully-covered change shows no new blocker.

## Modified

None.