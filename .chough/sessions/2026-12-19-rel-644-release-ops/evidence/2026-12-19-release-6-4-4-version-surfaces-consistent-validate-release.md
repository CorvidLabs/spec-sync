---
kind: evidence
id: 2026-12-19-release-6-4-4-version-surfaces-consistent-validate-release
aliases: []
claim: "Release 6.4.4 version surfaces consistent: validate-release-version.py exit 0 (red exit 1 before pin moves), validate-workflow-runtime-pins.py exit 0, test-validate-release-candidate.py 67 tests OK, fledge pre-push PASS 18s (fmt, check, 62 specs, 100% coverage)"
result: passed
evidence_kind: product-test
method: Ran the release validators and candidate tests on the release branch before opening the lifecycle coverage; the lifecycle gate refusal was the red side
revision: 5cb2251ee4613e58202df6492e5e4d4a8bdca391
content: c757c99915370507a7dbd9547c0e88a31b01d6601eec3892dbdd45b8d693104c
environment: release/6.4.4 @ 150f9892, macOS arm64
criteria: [SHIP-1]
requirements: []
contracts: []
limitations: []
observed: 2026-12-19T01:34:23Z
actor:
  - terminal: t1x6
---
**Release 6.4.4 version surfaces consistent: validate-release-version.py exit 0 (red exit 1 before pin moves), validate-workflow-runtime-pins.py exit 0, test-validate-release-candidate.py 67 tests OK, fledge pre-push PASS 18s (fmt, check, 62 specs, 100% coverage).**

Recorded as passed in release/6.4.4 @ 150f9892, macOS arm64 at revision 5cb2251ee461, observed 2026-12-19T01:34:23Z.
