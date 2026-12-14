---
change: prepare-specsync-6-4-3-package-metadata-and-release-handoff
artifact: testing
---

# Testing

On `ba87fbfa`, before this draft existed:

- `python3 .github/scripts/validate-release-version.py` printed `Validated release version 6.4.3`.
- `PublishedActionDefaultTests` ran 14 tests and passed.
- `python3 .github/scripts/validate-workflow-runtime-pins.py` passed.
- GitHub Actions job `Lifecycle gate` failed: the changed paths were not covered by an active change. `test`, `audit`, `coverage`, and `spec-check` were skipped behind that failure.

After this change is approved, those three local commands are the check to record again, and `specsync change audit --strict` has to pass on the archived tip.
