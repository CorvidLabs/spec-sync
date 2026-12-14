---
change: read-memo-aggregate-byte-budget-1174
artifact: testing
---

# Testing

- Unit pins in src/util.rs tests module (red first): budget stop, live fallback equality, published-slot persistence, accounting exactness.
- Full suite: cargo test --release all targets including tests/integration.rs, --skip fsmonitor, git-signing workaround env, the pinned 1.89.0 toolchain binary (Homebrew cargo breaks dep-info guard tests).
- Environments: local-macos-arm64; CI linux lane on push.
