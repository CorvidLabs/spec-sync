---
id: refresh-serde-json-lockfile-for-rustsec-2026-0649-rustsec-2026-0650-and-rustsec-2026-0659
state: verifying
type: bug_fix
base_commit: d92bb9a32802cf34b16f3814fd3504529abb2063
---

# Refresh serde_json lockfile for RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659

## Intent

Refresh serde_json lockfile for RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659

## Affected Canonical Specs

- None

## Acceptance Criteria

- Cargo.lock resolves serde_json 1.0.157 instead of 1.0.149 and adds foldhash 0.2.0, which 1.0.157 requires. The existing hashbrown entry names foldhash 0.1.5. No other package version changes.
- cargo audit clears RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.
- The resolved dependency graph matches the baseline apart from serde_json 1.0.157 and the foldhash 0.2.0 dependency it adds.

## No-spec Rationale

Resolve a compatible serde_json patch through Cargo.lock without changing the SpecSync contract.
