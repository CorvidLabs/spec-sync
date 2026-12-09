---
change: refresh-serde-json-lockfile-for-rustsec-2026-0649-rustsec-2026-0650-and-rustsec-2026-0659
artifact: testing
---

# Testing

Resolve `serde_json` 1.0.157 with Cargo on the pinned 1.89.0 toolchain. Inspect the lockfile diff: `serde_json` moves from 1.0.149 to 1.0.157, `foldhash` 0.2.0 is added, and the existing `hashbrown` dependency line names `foldhash` 0.1.5. No other package version changes.

Run `cargo audit` with cargo-audit 0.22.2 against the current RustSec database and confirm RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659 are gone. The two existing allowed warnings may remain.
