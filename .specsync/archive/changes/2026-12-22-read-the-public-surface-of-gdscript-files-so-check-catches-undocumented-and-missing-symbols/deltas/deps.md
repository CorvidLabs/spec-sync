---
change: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
artifact: delta
module: deps
---

## ADDED

### REQUIREMENT REQ-deps-006

`deps` SHALL disclose that imports in GDScript files were not analysed.

Acceptance Criteria
- A spec that lists a `.gd` file makes the report name GDScript among the languages not analysed.
