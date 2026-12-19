---
kind: evidence
id: 2026-12-19-red-first-on-both-sides-of-the-in-step-pair-then-green-github
aliases: []
claim: "Red-first on both sides of the in-step pair, then green: .github/scripts/test-archive-readiness.sh exit 1 before the fix, 0 after; cargo test --bin specsync zero_change_workspaces exit 101 before, 0 after; cargo test --bin specsync commands::change 70 passed exit 0; cargo build 0; cargo fmt --check 0; specsync check --strict 0 (100% coverage); fledge lanes run pre-push 0. cargo test --test integration: 826 passed, 4 failed; the same 4 fail identically on main (83187ad5) from a separate worktree (exit 101, target/debug/deps panic before any scanning), so they are environmental, not this change. All 4 documented_workflows gate tests pass (exit 0)."
result: passed
evidence_kind: product-test
revision: b1c748cd472ba9e95d975c81b0e4008b7b85ab76
content: 8488dc94a5b52be497f1b1665c295e77268f297c9e9a49fa2b3beaa30454db7d
environment: local-macos-arm64
criteria: [CHANGE-18]
requirements: [REQ-cmd-change-047]
contracts: []
limitations: []
observed: 2026-12-19T01:39:52Z
actor:
  - terminal: t262
---
**Red-first on both sides of the in-step pair, then green: .github/scripts/test-archive-readiness.sh exit 1 before the fix, 0 after; cargo test --bin specsync zero_change_workspaces exit 101 before, 0 after; cargo test --bin specsync commands::change 70 passed exit 0; cargo build 0; cargo fmt --check 0; specsync check --strict 0 (100% coverage); fledge lanes run pre-push 0. cargo test --test integration: 826 passed, 4 failed; the same 4 fail identically on main (83187ad5) from a separate worktree (exit 101, target/debug/deps panic before any scanning), so they are environmental, not this change. All 4 documented_workflows gate tests pass (exit 0).**

Recorded as passed in local-macos-arm64 at revision b1c748cd472b, observed 2026-12-19T01:39:52Z.
