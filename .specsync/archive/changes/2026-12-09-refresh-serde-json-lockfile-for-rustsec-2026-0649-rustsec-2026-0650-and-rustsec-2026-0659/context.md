---
change: refresh-serde-json-lockfile-for-rustsec-2026-0649-rustsec-2026-0650-and-rustsec-2026-0659
artifact: context
---

# Context

The audit job on PR #1170 at `d92bb9a3` failed because `Cargo.lock` still resolves `serde_json` 1.0.149. RustSec advisories RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659 list 1.0.157 as a version that clears all three. Cargo 1.89 selects 1.0.157 as the latest release compatible with the pinned toolchain. That release adds `foldhash` 0.2.0, and the existing `hashbrown` entry then names `foldhash` 0.1.5 so the two versions stay distinct. No other package version changes.

The product scope is `Cargo.lock` only. The manifest already allows `serde_json` 1.x. This patch changes no SpecSync requirement or public API. The allowed audit warnings for `instant` and `rustix` stay as they are.
