---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: requirements
---

# Requirements

- R1: `specsync check --strict --force` output (text and JSON) is byte-identical to the pre-change binary on this repository; exit codes unchanged.
- R2: The on-disk hash cache format is unchanged (`sha256:<hex>` keys, same JSON layout); existing caches keep replaying ("Skipped N unchanged") and never cause a changed file to be skipped.
- R3: Confinement semantics are unchanged: every confined read is still enforced by cap-std handles rooted at the canonical project root; caching may only serve repeat reads of files already read inside the same run.
- R4: The record phase still binds each recorded snapshot to the exact bytes validation saw; a file changed mid-run re-validates on the next run (stale direction is always re-check, never skip).
- R5: `--fix` behavior is unchanged: it never enables the run-scoped read memo (it rewrites specs mid-run), and inline coverage keeps its order.
- R6: Median wall time of `check --strict --force` on the reference host (macOS arm64, shared, this repository) is at or below 110ms, down from 744ms, measured as median of 5+ runs in a quiet window and corroborated by position-controlled paired A/Bs.
