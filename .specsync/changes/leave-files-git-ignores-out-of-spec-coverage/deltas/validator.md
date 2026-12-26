---
change: leave-files-git-ignores-out-of-spec-coverage
artifact: delta
module: validator
---

## ADDED

### REQUIREMENT REQ-validator-ignored-sources-001

Coverage SHALL leave out an untracked source file that Git ignores, and an ignored folder SHALL NOT count as a module without a spec. An ignored file that a spec names in `files:`, and every file under a `source_dirs` entry the project wrote for an ignored folder, SHALL still be measured. Outside a Git repository, or when Git cannot answer, coverage SHALL measure every source file.

Acceptance Criteria

- An ignored addon under a source folder is in neither the uncovered files, the uncovered modules nor the total.
- An untracked file that is not ignored is counted, and so is a tracked file an ignore rule matches.
- An ignored file a spec names is counted as covered, while the other ignored files beside it stay out.
- An ignored folder written in `source_dirs` is measured; one found by scanning is not.
- The same tree without its Git data counts the addon.
