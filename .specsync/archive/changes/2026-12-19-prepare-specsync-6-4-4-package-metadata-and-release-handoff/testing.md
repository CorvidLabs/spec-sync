---
change: prepare-specsync-6-4-4-package-metadata-and-release-handoff
artifact: testing
---

# Testing

- validate-release-version.py exit 0 (was exit 1 before the pin moves: red
  first).
- validate-workflow-runtime-pins.py exit 0.
- test-validate-release-candidate.py: 67 tests, OK.
- fledge lanes run pre-push: PASS (fmt, check, 62 specs, 100% coverage).
- The lifecycle gate itself is the acceptance run: it refused before this
  change, passes after.
