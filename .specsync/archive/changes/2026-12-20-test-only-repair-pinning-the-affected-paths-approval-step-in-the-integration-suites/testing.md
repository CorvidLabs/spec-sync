---
change: test-only-repair-pinning-the-affected-paths-approval-step-in-the-integration-suites
artifact: testing
---

# Testing

The change IS the tests; verification is the suite itself:

- `cargo test --locked --test integration` — 830 passed / 0 failed (pinned 1.89.0
  toolchain, `GIT_CONFIG_COUNT` gpgsign override; run twice by the worker, once by the
  orchestrator).
- `cargo test --locked --bin specsync` — 3383 passed / 0 failed / 2 ignored.
- `cargo fmt --check` — clean.
- The 21 formerly failing tests all pass; red-first evidence was the CI run on 63137f29
  (21 FAILED, e.g. tests/integration/approve_dry_run.rs:571).
