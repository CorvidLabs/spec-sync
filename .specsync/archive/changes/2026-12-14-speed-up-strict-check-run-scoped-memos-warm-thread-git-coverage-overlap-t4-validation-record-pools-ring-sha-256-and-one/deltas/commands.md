---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: delta
module: commands
---

## MODIFIED

### SPEC SECTION Purpose

Shared command infrastructure used by all CLI subcommands. It centralizes config loading, spec
discovery, filtering, one checked schema snapshot per validation invocation, visible ignore
suppression, exit handling, and GitHub drift diagnostics.
