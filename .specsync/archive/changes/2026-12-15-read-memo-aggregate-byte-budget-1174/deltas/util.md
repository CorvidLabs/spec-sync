## Added

### REQUIREMENT REQ-util-012

The run-scoped read memo (REQ-util-002's confined reads) SHALL track the summed byte
length of the reads it has published and SHALL stop memoising further reads once that
aggregate passes a fixed budget: a read that arrives after the budget is reached reads
live, is not stored, and every caller's `max_bytes` bound still applies. Slots already
published keep serving their bytes for the rest of the span, so the span's one-view
guarantee holds for every path the memo has already published, and the memo's retained
bytes never exceed the budget plus the bytes of reads that were in flight when it was
reached.

#### Acceptance Criteria

- The memo's retained published bytes never exceed the budget (plus in-flight reads at the moment the budget is reached).
- A read refused by the budget returns live bytes identical to a non-memoised read and records nothing.
- Every current workload is unchanged: the budget sits far above any real spec-tree run.
