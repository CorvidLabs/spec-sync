# Lesson bundle: refresh-serde-json-lockfile-for-rustsec-2026-0649-rustsec-2026-0650-and-rustsec-2026-0659

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Refresh serde_json lockfile for RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659
- **Kind**: BugFix
- **Paths**: Cargo.lock
- **Acceptance**: Cargo.lock resolves serde_json 1.0.157 instead of 1.0.149 and adds foldhash 0.2.0, which 1.0.157 requires. The existing hashbrown entry names foldhash 0.1.5. No other package version changes.
- **Acceptance**: cargo audit clears RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.
- **Acceptance**: The resolved dependency graph matches the baseline apart from serde_json 1.0.157 and the foldhash 0.2.0 dependency it adds.

## Evidence

- Verification commit: `f780d3170da572b993efb654d9104893d681d9a0`
- Base commit: `d92bb9a32802cf34b16f3814fd3504529abb2063`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

The audit job on PR #1170 at `d92bb9a3` failed because `Cargo.lock` still resolves `serde_json` 1.0.149. RustSec advisories RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659 list 1.0.157 as a version that clears all three. Cargo 1.89 selects 1.0.157 as the latest release compatible with the pinned toolchain. That release adds `foldhash` 0.2.0, and the existing `hashbrown` entry then names `foldhash` 0.1.5 so the two versions stay distinct. No other package version changes.

The product scope is `Cargo.lock` only. The manifest already allows `serde_json` 1.x. This patch changes no SpecSync requirement or public API. The allowed audit warnings for `instant` and `rustix` stay as they are.

## From the change's testing.md

# Testing

Resolve `serde_json` 1.0.157 with Cargo on the pinned 1.89.0 toolchain. Inspect the lockfile diff: `serde_json` moves from 1.0.149 to 1.0.157, `foldhash` 0.2.0 is added, and the existing `hashbrown` dependency line names `foldhash` 0.1.5. No other package version changes.

Run `cargo audit` with cargo-audit 0.22.2 against the current RustSec database and confirm RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659 are gone. The two existing allowed warnings may remain.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
