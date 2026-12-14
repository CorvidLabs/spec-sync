## Added

### REQUIREMENT REQ-parser-005

The `parse_frontmatter` content memo SHALL be bounded by a summed byte budget over the
documents it holds, not by entry count alone: inserting a document whose bytes would push
the summed size past the budget SHALL first evict (oldest first) until it fits, and a
single document above the budget SHALL not be memoised at all. A long-lived process that
parses changing snapshots SHALL therefore hold a bounded number of bytes however large
the individual documents are.

#### Acceptance Criteria

- The memo's summed document bytes never exceed the budget across repeated inserts of large documents.
- A document larger than the whole budget is parsed correctly every time but never memoised.
- CLI check-run behavior is unchanged: the 181-spec workload still memo-hits as before.
